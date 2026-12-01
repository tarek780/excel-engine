
//! Schema validator.
//!
//! Validates a `(UserSchema, SourceMapping)` pair against a
//! `WorkbookReport` (from `excel_engine`) and an optional list of
//! `FunctionSignature` (from `domain`).
//!
//! Per R-S3, this module does **not** depend on `transform_engine`.

use std::collections::{HashMap, HashSet};

use domain::{DataType, FunctionSignature, SourceMapping, UserSchema};
use excel_engine::WorkbookReport;

/// A single validation issue.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationIssue {
    /// Issue category.
    pub kind: IssueKind,
    /// Human-readable message.
    pub message: String,
}

/// Category of validation issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    /// A field has no binding.
    UnboundField,
    /// Two bindings target the same field.
    DuplicateBinding,
    /// A binding references a missing source.
    MissingSource,
    /// A binding references a missing field.
    MissingField,
    /// The source column's inferred type does not match the field.
    TypeMismatch,
    /// A pipeline step references an unknown function.
    UnknownFunction,
    /// Two fields share a `user_name`.
    DuplicateFieldName,
    /// Two sources share an alias.
    DuplicateSourceAlias,
}

/// Validator.
pub struct SchemaValidator;

impl SchemaValidator {
    /// Validates `schema` + `mapping` against `report` and `signatures`.
    ///
    /// Returns `Ok(())` if no issues, or `Err(issues)` if any.
    pub fn validate(
        schema: &UserSchema,
        mapping: &SourceMapping,
        report: &WorkbookReport,
        signatures: &[FunctionSignature],
    ) -> Result<(), Vec<ValidationIssue>> {
        let mut issues: Vec<ValidationIssue> = Vec::new();

        // 1. Duplicate field names.
        let mut seen_names: HashSet<&str> = HashSet::new();
        for f in &schema.fields {
            if !seen_names.insert(f.user_name.as_str()) {
                issues.push(ValidationIssue {
                    kind: IssueKind::DuplicateFieldName,
                    message: format!("duplicate field name: {}", f.user_name),
                });
            }
        }

        // 2. Duplicate source aliases.
        let mut seen_aliases: HashSet<&str> = HashSet::new();
        for s in &mapping.sources {
            if !seen_aliases.insert(s.alias.as_str()) {
                issues.push(ValidationIssue {
                    kind: IssueKind::DuplicateSourceAlias,
                    message: format!("duplicate source alias: {}", s.alias),
                });
            }
        }

        // 3. Bindings: missing refs, duplicates, unbound, type checks.
        let field_ids: HashSet<uuid::Uuid> = schema.fields.iter().map(|f| f.id).collect();
        let source_ids: HashSet<uuid::Uuid> =
            mapping.sources.iter().map(|s| s.source_id).collect();
        let mut bound_fields: HashMap<uuid::Uuid, usize> = HashMap::new();
        for b in &mapping.field_bindings {
            if !field_ids.contains(&b.field_id) {
                issues.push(ValidationIssue {
                    kind: IssueKind::MissingField,
                    message: format!("binding references missing field {}", b.field_id),
                });
            }
            if !source_ids.contains(&b.source_id) {
                issues.push(ValidationIssue {
                    kind: IssueKind::MissingSource,
                    message: format!("binding references missing source {}", b.source_id),
                });
            }
            *bound_fields.entry(b.field_id).or_insert(0) += 1;
        }
        for (field_id, count) in &bound_fields {
            if *count > 1 {
                issues.push(ValidationIssue {
                    kind: IssueKind::DuplicateBinding,
                    message: format!("field {} is bound {} times", field_id, count),
                });
            }
        }
        for f in &schema.fields {
            if !bound_fields.contains_key(&f.id) {
                issues.push(ValidationIssue {
                    kind: IssueKind::UnboundField,
                    message: format!("field '{}' has no binding", f.user_name),
                });
            }
        }

        // 4. Type checks (best-effort, via SheetReport::columns).
        for b in &mapping.field_bindings {
            let field = match schema.fields.iter().find(|f| f.id == b.field_id) {
                Some(f) => f,
                None => continue,
            };
            let source = match mapping.sources.iter().find(|s| s.source_id == b.source_id) {
                Some(s) => s,
                None => continue,
            };
            let sheet = match report.sheets.iter().find(|s| s.name == source.sheet) {
                Some(s) => s,
                None => continue,
            };
            let col_idx = match &b.column {
                domain::ColumnRef::ByIndex(i) => Some(*i),
                domain::ColumnRef::ByLetter(l) => letter_to_index(l),
                domain::ColumnRef::ByHeaderName(_) => None, // resolved elsewhere
            };
            let Some(col_idx) = col_idx else { continue };
            let Some(candidate) = sheet.columns.iter().find(|c| c.col_index == col_idx) else {
                continue;
            };
            if candidate.inferred_type == DataType::Null {
                continue;
            }
            if !types_compatible(candidate.inferred_type, field.data_type) {
                issues.push(ValidationIssue {
                    kind: IssueKind::TypeMismatch,
                    message: format!(
                        "field '{}' expects {:?}, column {} inferred {:?}",
                        field.user_name, field.data_type, col_idx, candidate.inferred_type
                    ),
                });
            }
        }

        // 5. Function signatures (schema-level only; no pipeline yet).
        let _ = signatures;

        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues)
        }
    }
}

/// `"A"` → `Some(0)`, `"AA"` → `Some(26)`.
fn letter_to_index(s: &str) -> Option<usize> {
    if s.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for c in s.chars() {
        let c = c.to_ascii_uppercase();
        if !c.is_ascii_alphabetic() {
            return None;
        }
        col = col * 26 + (c as usize - 'A' as usize + 1);
    }
    Some(col - 1)
}

/// Whether a field of type `expected` can consume a column inferred as `actual`.
fn types_compatible(actual: DataType, expected: DataType) -> bool {
    use DataType::*;
    if actual == expected {
        return true;
    }
    // Integer/Decimal are interchangeable.
    if matches!(actual, Integer) && matches!(expected, Decimal) {
        return true;
    }
    if matches!(actual, Decimal) && matches!(expected, Integer) {
        return true;
    }
    // Text can hold anything (loose).
    if matches!(actual, Text) || matches!(expected, Text) {
        return true;
    }
    false
}