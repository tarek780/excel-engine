//! Transform engine — function registry, pipeline executor, in-memory loader.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

mod checkpoint;
pub mod error;
pub mod executor;
pub mod function;
pub mod functions;
pub mod loader;
pub mod registry;
pub mod result;
mod resume;

pub use error::TransformError;
pub use executor::PipelineExecutor;
pub use function::{FunctionContext, FunctionResult, TransformFunction};
pub use loader::InMemorySnapshotLoader;
pub use registry::FunctionRegistry;
pub use result::{PipelineRunResult, RunCompletion, UnsupportedFunction};
