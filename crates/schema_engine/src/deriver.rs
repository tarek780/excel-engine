//! Output-schema deriver.

use domain::{
    FunctionCategory, FunctionSignature, OutputColumn, OutputColumnSource, OutputSchema,
    PipelineDefinition, UserSchema,
};

use crate::error::SchemaError;

/// Derives the expected [`OutputSchema`] for a pipeline.
pub struct OutputSchemaDeriver;

impl OutputSchemaDeriver {
    /// Derives the output schema.
    ///
    /// Starts from `schema` (every field becomes a `Derived` output column),
    /// then appends one or more columns per pipeline step.
    pub fn derive(
        schema: &UserSchema,
        pipeline: &PipelineDefinition,
        signatures: &[FunctionSignature],
    ) -> Result<OutputSchema, SchemaError> {
        let mut cols: Vec<OutputColumn> = schema
            .fields
            .iter()
            .map(|f| OutputColumn {
                name: f.user_name.clone(),
                data_type: f.data_type,
                source: OutputColumnSource::Derived,
            })
            .collect();

        for (i, step) in pipeline.steps.iter().enumerate() {
            let sig = signatures
                .iter()
                .find(|s| s.id == step.function_id)
                .ok_or_else(|| SchemaError::UnknownFunction(step.function_id.to_string()))?;

            match sig.category {
                FunctionCategory::TableOperation => {
                    let ts = sig.output.table_schema.as_ref().ok_or_else(|| {
                        SchemaError::MissingTableSchema(step.function_id.to_string())
                    })?;
                    for oc in &ts.columns {
                        cols.push(OutputColumn {
                            name: oc.name.clone(),
                            data_type: oc.data_type,
                            source: oc.source.clone(),
                        });
                    }
                }
                FunctionCategory::Scalar | FunctionCategory::Row | FunctionCategory::Aggregate => {
                    let name = format!("{}_{}", step.function_id.0, i);
                    let data_type = sig.output.data_type.unwrap_or(domain::DataType::Text);
                    cols.push(OutputColumn {
                        name,
                        data_type,
                        source: OutputColumnSource::Derived,
                    });
                }
            }
        }

        Ok(OutputSchema { columns: cols })
    }
}
