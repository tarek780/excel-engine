//! Schema and mapping builders.

use std::collections::{HashMap, HashSet};

use domain::{ColumnRef, DataRange, DataType, Field, FieldBinding, SourceMapping, SourceSpec, UserSchema};

use crate::error::SchemaError;

/// Builds a [`UserSchema`].
pub struct SchemaBuilder {
    version: u32,
    fields: Vec<Field>,
}

impl SchemaBuilder {
    /// Creates a builder for schema `version`.
    pub fn new(version: u32) -> Self {
        Self {
            version,
            fields: Vec::new(),
        }
    }

    /// Adds a field and returns its id.
    pub fn add_field(
        &mut self,
        user_name: impl Into<String>,
        data_type: DataType,
        nullable: bool,
    ) -> Result<uuid::Uuid, SchemaError> {
        let name = user_name.into();
        if self.fields.iter().any(|f| f.user_name == name) {
            return Err(SchemaError::DuplicateFieldName(name));
        }
        let id = uuid::Uuid::now_v7();
        self.fields.push(Field {
            id,
            user_name: name,
            data_type,
            nullable,
            version: self.version,
        });
        Ok(id)
    }

    /// Finalizes the schema.
    pub fn build(self) -> UserSchema {
        UserSchema {
            fields: self.fields,
            version: self.version,
        }
    }
}

/// Builds a [`SourceMapping`].
pub struct MappingBuilder<'a> {
    schema: &'a UserSchema,
    sources: Vec<SourceSpec>,
    bindings: Vec<FieldBinding>,
    bound: HashSet<uuid::Uuid>,
    by_alias: HashMap<String, uuid::Uuid>,
}

impl<'a> MappingBuilder<'a> {
    /// Creates a builder for `schema`.
    pub fn new(schema: &'a UserSchema) -> Self {
        Self {
            schema,
            sources: Vec::new(),
            bindings: Vec::new(),
            bound: HashSet::new(),
            by_alias: HashMap::new(),
        }
    }

    /// Adds a source and returns its id.
    #[allow(clippy::too_many_arguments)]
    pub fn add_source(
        &mut self,
        alias: impl Into<String>,
        sheet: impl Into<String>,
        header_row: Option<usize>,
        data_range: DataRange,
        skip_rows: usize,
        merged_cell_policy: domain::MergedCellPolicy,
    ) -> Result<uuid::Uuid, SchemaError> {
        let alias = alias.into();
        if self.by_alias.contains_key(&alias) {
            return Err(SchemaError::DuplicateSourceAlias(alias));
        }
        let id = uuid::Uuid::now_v7();
        self.by_alias.insert(alias.clone(), id);
        self.sources.push(SourceSpec {
            source_id: id,
            alias,
            sheet: sheet.into(),
            header_row,
            data_range,
            skip_rows,
            merged_cell_policy,
        });
        Ok(id)
    }

    /// Binds `field_id` to `(source_id, column)`.
    pub fn bind(
        &mut self,
        field_id: uuid::Uuid,
        source_id: uuid::Uuid,
        column: ColumnRef,
    ) -> Result<(), SchemaError> {
        if !self.schema.fields.iter().any(|f| f.id == field_id) {
            return Err(SchemaError::FieldNotFound(field_id));
        }
        if !self.sources.iter().any(|s| s.source_id == source_id) {
            return Err(SchemaError::SourceNotFound(source_id));
        }
        if self.bound.contains(&field_id) {
            return Err(SchemaError::FieldAlreadyBound(field_id));
        }
        self.bound.insert(field_id);
        self.bindings.push(FieldBinding {
            field_id,
            source_id,
            column,
        });
        Ok(())
    }

    /// Finalizes the mapping.
    pub fn build(self) -> SourceMapping {
        SourceMapping {
            sources: self.sources,
            field_bindings: self.bindings,
            data_range: None,
            merged_cell_policy: domain::MergedCellPolicy::TopLeftOnly,
            skip_rows: 0,
        }
    }
}