//! Function implementations.

mod average;
mod count;
mod max;
mod min;
mod row_ops;
mod sum;

pub use average::Average;
pub use count::Count;
pub use max::Max;
pub use min::Min;
pub use row_ops::{Add, Concat, Divide, Multiply, Subtract};
pub use sum::Sum;

use domain::{
    DataType, FunctionCategory, FunctionId, FunctionSignature, InputSpec, OutputShape, OutputSpec,
};

pub(crate) fn aggregate_signature(id: &str, description: &str) -> FunctionSignature {
    FunctionSignature {
        id: FunctionId(id.to_string()),
        category: FunctionCategory::Aggregate,
        inputs: vec![InputSpec {
            name: "values".into(),
            data_type: DataType::Decimal,
            required: true,
        }],
        output: OutputSpec {
            shape: OutputShape::Scalar,
            data_type: Some(DataType::Decimal),
            table_schema: None,
        },
        description: description.to_string(),
    }
}
