//! Row-wise operations.

use async_trait::async_trait;
use domain::{
    DataType, FunctionCategory, FunctionId, FunctionSignature, InputSpec, OutputShape, OutputSpec,
    Value,
};
use rust_decimal::Decimal;

use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult, TransformFunction};

fn row_signature(id: &str, description: &str, output_type: DataType) -> FunctionSignature {
    FunctionSignature {
        id: FunctionId(id.to_string()),
        category: FunctionCategory::Row,
        inputs: vec![
            InputSpec {
                name: "a".into(),
                data_type: output_type,
                required: true,
            },
            InputSpec {
                name: "b".into(),
                data_type: output_type,
                required: true,
            },
        ],
        output: OutputSpec {
            shape: OutputShape::Scalar,
            data_type: Some(output_type),
            table_schema: None,
        },
        description: description.to_string(),
    }
}

/// Adds two numeric values.
pub struct Add;
#[async_trait]
impl TransformFunction for Add {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| row_signature("builtin.add", "A + B", DataType::Decimal))
    }
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let (a, b) = two_numeric(ctx)?;
        Ok(FunctionResult::Scalar(Value::Decimal(a + b)))
    }
}

/// Subtracts two numeric values.
pub struct Subtract;
#[async_trait]
impl TransformFunction for Subtract {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| row_signature("builtin.subtract", "A - B", DataType::Decimal))
    }
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let (a, b) = two_numeric(ctx)?;
        Ok(FunctionResult::Scalar(Value::Decimal(a - b)))
    }
}

/// Multiplies two numeric values.
pub struct Multiply;
#[async_trait]
impl TransformFunction for Multiply {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| row_signature("builtin.multiply", "A * B", DataType::Decimal))
    }
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let (a, b) = two_numeric(ctx)?;
        Ok(FunctionResult::Scalar(Value::Decimal(a * b)))
    }
}

/// Divides two numeric values.
pub struct Divide;
#[async_trait]
impl TransformFunction for Divide {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| row_signature("builtin.divide", "A / B", DataType::Decimal))
    }
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let (a, b) = two_numeric(ctx)?;
        if b.is_zero() {
            return Err(TransformError::Ordinary("division by zero".into()));
        }
        Ok(FunctionResult::Scalar(Value::Decimal(a / b)))
    }
}

/// Concatenates two text values.
pub struct Concat;
#[async_trait]
impl TransformFunction for Concat {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| row_signature("builtin.concat", "A & B", DataType::Text))
    }
    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let a = ctx.inputs.first().map(to_text).unwrap_or_default();
        let b = ctx.inputs.get(1).map(to_text).unwrap_or_default();
        Ok(FunctionResult::Scalar(Value::Text(format!("{}{}", a, b))))
    }
}

fn to_decimal(v: &Value) -> Option<Decimal> {
    match v {
        Value::Integer(i) => Some(Decimal::from(*i)),
        Value::Decimal(d) => Some(*d),
        Value::Boolean(b) => Some(if *b { Decimal::ONE } else { Decimal::ZERO }),
        _ => None,
    }
}

fn to_text(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Text(s) | Value::Category(s) => s.clone(),
        Value::Integer(i) => i.to_string(),
        Value::Decimal(d) => d.to_string(),
        Value::Date(d) => d.to_string(),
        Value::Boolean(b) => b.to_string(),
    }
}

fn two_numeric(ctx: &FunctionContext<'_>) -> Result<(Decimal, Decimal), TransformError> {
    let a = ctx
        .inputs
        .first()
        .and_then(to_decimal)
        .ok_or_else(|| TransformError::Ordinary("missing numeric input a".into()))?;
    let b = ctx
        .inputs
        .get(1)
        .and_then(to_decimal)
        .ok_or_else(|| TransformError::Ordinary("missing numeric input b".into()))?;
    Ok((a, b))
}
