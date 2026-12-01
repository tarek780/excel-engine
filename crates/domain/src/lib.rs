//! Domain layer — contracts, types, errors.
//!
//! This crate contains **only** shared data contracts and traits.
//! No execution logic, no I/O, no external engine dependencies.
//!
//! Per ARCHITECTURE.md §4 and D032/D033.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod artifact;
pub mod error;
pub mod function;
pub mod pipeline;
pub mod pipeline_error;
pub mod repository;
pub mod run_state;
pub mod schema;
pub mod snapshot;
pub mod table;
pub mod value;

pub use artifact::{FieldSource, RetentionPolicy, RowLineage, SourceArtifact};
pub use error::DomainError;
pub use function::{
    FunctionCategory, FunctionId, FunctionSignature, InputSpec, OutputColumnSource,
    OutputColumnSpec, OutputShape, OutputSpec, TableSchemaSpec,
};
pub use pipeline::{ExecutionScope, PipelineDefinition, PipelineStep, StepInput, StepOutput};
pub use pipeline_error::PipelineError;
pub use repository::{Filter, FilterOp, Repository, RepositoryError, ResultTable};
pub use run_state::{
    CheckpointError, CheckpointSink, PipelineRunState, ResumeOptions, StepError, StepOutputValue,
    StepState, StepStatus, ValidationFailure,
};
pub use schema::{
    ColumnRef, DataRange, Field, FieldBinding, MergedCellPolicy, OutputColumn, OutputSchema,
    SourceMapping, SourceSpec, UserSchema,
};
pub use snapshot::{Blake3Hash, SnapshotError, SnapshotLoader, SnapshotRef, TableSnapshot};
pub use table::{Column, Row, Table};
pub use value::{CellData, CellReferenceProvider, DataType, Value, ValueResolution};
//
/// Convenience prelude.
pub mod prelude {
    pub use crate::artifact::*;
    pub use crate::error::*;
    pub use crate::function::*;
    pub use crate::pipeline::*;
    pub use crate::pipeline_error::*;
    pub use crate::repository::*;
    pub use crate::run_state::*;
    pub use crate::schema::*;
    pub use crate::snapshot::*;
    pub use crate::table::*;
    pub use crate::value::*;
}
