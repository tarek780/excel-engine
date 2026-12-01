//! `CellReferenceProvider` implementation backed by calamine.
//!
//! Design note (decision B in Phase 3):
//! The workbook is eagerly loaded into memory so that the provider is
//! `Send + Sync` (required by `domain::CellReferenceProvider`), and so
//! that `formula_engine` can query cells without I/O per cell.
//! Calamine already reads the whole file into memory, so the extra
//! cost is only the `CellData` conversion, not duplicate parsing.

use std::collections::HashMap;

use async_trait::async_trait;
use domain::{CellData, CellReferenceProvider, DataType, DomainError, Value, ValueResolution};
/// Loaded sheet data.
pub(crate) struct SheetData {
    pub(crate) dimensions: Option<(usize, usize)>,
    pub(crate) cells: HashMap<(usize, usize), CellData>,
}

/// A `CellReferenceProvider` populated from a workbook.
pub struct CalamineProvider {
    pub(crate) sheets: HashMap<String, SheetData>,
    pub(crate) sheet_names: Vec<String>,
}

impl CalamineProvider {
    /// Builds a provider from a pre-populated sheet map.
    ///
    /// Used by `WorkbookAnalyzer::analyze_to_provider`.
    pub(crate) fn new(sheets: HashMap<String, SheetData>, sheet_names: Vec<String>) -> Self {
        Self {
            sheets,
            sheet_names,
        }
    }
}

#[async_trait]
impl CellReferenceProvider for CalamineProvider {
    async fn get_cell(
        &self,
        sheet: &str,
        row: usize,
        col: usize,
    ) -> Result<Option<CellData>, DomainError> {
        let s = self
            .sheets
            .get(sheet)
            .ok_or_else(|| DomainError::CellNotFound {
                sheet: sheet.to_string(),
                row,
                col,
            })?;
        Ok(s.cells.get(&(row, col)).cloned())
    }

    fn sheet_names(&self) -> Vec<String> {
        self.sheet_names.clone()
    }

    fn dimensions(&self, sheet: &str) -> Option<(usize, usize)> {
        self.sheets.get(sheet).and_then(|s| s.dimensions)
    }
}

/// Converts a `calamine::Data` cell into `(Value, Option<Value>)` cached form.
///
/// Returns `(raw_or_null, cached_or_none)`:
/// - Non-formula cells: `(value, None)`.
/// - Formula cells: `(Null, Some(cached))` if cached exists, else `(Null, None)`.
pub(crate) fn convert_cell(value: calamine::Data) -> CellData {
    match value {
        calamine::Data::Empty => CellData {
            raw: Value::Null,
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },
        calamine::Data::Int(i) => CellData {
            raw: Value::Integer(i),
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },
        calamine::Data::Float(f) => CellData {
            raw: f64_to_value(f),
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },
        calamine::Data::String(s) => CellData {
            raw: Value::Text(s),
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },
        calamine::Data::Bool(b) => CellData {
            raw: Value::Boolean(b),
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },

        calamine::Data::DateTime(dt) => {
            // NOTE (Phase 3 fix): in calamine 0.26+, `Data::DateTime` carries
            // an `ExcelDateTime`, and `as_datetime()` returns
            // `Option<NaiveDateTime>`. When it cannot be represented as a
            // calendar datetime (e.g. duration-only), we fall back to text.
            match dt.as_datetime() {
                Some(naive) => {
                    let date = naive.date();
                    let time = naive.time();
                    let midnight = chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap();
                    if time == midnight {
                        CellData {
                            raw: Value::Date(date),
                            formula_text: None,
                            cached: None,
                            resolution: ValueResolution::Direct,
                        }
                    } else {
                        CellData {
                            raw: Value::Text(naive.to_string()),
                            formula_text: None,
                            cached: None,
                            resolution: ValueResolution::Direct,
                        }
                    }
                }
                None => CellData {
                    raw: Value::Text(dt.to_string()),
                    formula_text: None,
                    cached: None,
                    resolution: ValueResolution::Direct,
                },
            }
        }
        calamine::Data::DateTimeIso(s) | calamine::Data::DurationIso(s) => CellData {
            raw: Value::Text(s),
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Direct,
        },
        calamine::Data::Error(_) => CellData {
            raw: Value::Null,
            formula_text: None,
            cached: None,
            resolution: ValueResolution::Unsupported,
        },
    }
}

/// Converts `f64` to `Value`, using `Decimal` where possible.
pub(crate) fn f64_to_value(f: f64) -> Value {
    use rust_decimal::Decimal;
    if f.is_finite() {
        match Decimal::from_f64_retain(f) {
            Some(d) => Value::Decimal(d),
            None => Value::Text(f.to_string()),
        }
    } else {
        Value::Text(f.to_string())
    }
}

/// Convenience helper: infers a `DataType` from a slice of values.
pub(crate) fn infer_type(values: &[Value]) -> DataType {
    let mut seen: Option<DataType> = None;
    for v in values {
        let t = match v {
            Value::Null => continue,
            Value::Integer(_) => DataType::Integer,
            Value::Decimal(_) => DataType::Decimal,
            Value::Text(_) => DataType::Text,
            Value::Date(_) => DataType::Date,
            Value::Boolean(_) => DataType::Boolean,
            Value::Category(_) => DataType::Category,
        };
        match seen {
            None => seen = Some(t),
            Some(prev) if prev == t => {}
            Some(prev) => {
                // Mixed types → fall back to Text.
                return DataType::Text;
            }
        }
    }
    seen.unwrap_or(DataType::Null)
}
