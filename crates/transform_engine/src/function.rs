//! Function contracts.

use async_trait::async_trait;
use domain::{FunctionSignature, Row, Table, Value};

use crate::error::TransformError;

/// Context passed to a function during execution.
pub struct FunctionContext<'a> {
    /// Inputs, in the order declared by the signature.
    pub inputs: &'a [Value],
    /// The full table, when the function is a `TableOperation`.
    pub table: Option<&'a Table>,
}

/// A function's result.
#[derive(Debug, Clone)]
pub enum FunctionResult {
    /// Scalar value.
    Scalar(Value),
    /// Row.
    Row(Row),
    /// Column.
    Column(Vec<Value>),
    /// Table.
    Table(Table),
}

/// Trait implemented by every transform function.
#[async_trait]
pub trait TransformFunction: Send + Sync {
    /// The function's static signature.
    fn signature(&self) -> &FunctionSignature;

    /// Executes the function.
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError>;
}
