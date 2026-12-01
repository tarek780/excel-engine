//! Schema engine — builders, validator, and output-schema deriver.
//!
//! Phase 5.
//!
//! Per ARCHITECTURE §5, this crate depends on `domain` and `excel_engine`
//! only. It does **not** depend on `transform_engine` (R-S3).

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod builder;
pub mod deriver;
pub mod error;
pub mod validator;

pub use builder::{MappingBuilder, SchemaBuilder};
pub use deriver::OutputSchemaDeriver;
pub use error::SchemaError;
pub use validator::{IssueKind, SchemaValidator, ValidationIssue};