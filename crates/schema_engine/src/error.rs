//! Schema engine errors.

use thiserror::Error;

/// Errors raised by the schema engine.
#[derive(Debug, Error)]
pub enum SchemaError {
    /// A field id does not exist in the schema.
    #[error("field not found: {0}")]
    FieldNotFound(uuid::Uuid),
    /// A source id does not exist in the mapping.
    #[error("source not found: {0}")]
    SourceNotFound(uuid::Uuid),
    /// A field is already bound.
    #[error("field already bound: {0}")]
    FieldAlreadyBound(uuid::Uuid),
    /// Two fields share a `user_name`.
    #[error("duplicate field name: {0}")]
    DuplicateFieldName(String),
    /// Two sources share an alias.
    #[error("duplicate source alias: {0}")]
    DuplicateSourceAlias(String),
    /// A table operation declares no `TableSchemaSpec`.
    #[error("missing table schema for function: {0}")]
    MissingTableSchema(String),
    /// A function id is not in the provided signature list.
    #[error("unknown function: {0}")]
    UnknownFunction(String),
    /// Validation produced at least one issue.
    #[error("validation failed with {0} issue(s)")]
    ValidationFailed(usize),
}
