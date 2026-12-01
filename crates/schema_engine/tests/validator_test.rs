//! Integration tests for schema_engine.

use domain::{
    ColumnRef, DataRange, DataType, MergedCellPolicy, OutputSchema, PipelineDefinition,
    SourceMapping, UserSchema,
};
use excel_engine::WorkbookAnalyzer;
use schema_engine::{MappingBuilder, OutputSchemaDeriver, SchemaBuilder, SchemaValidator};
use rust_xlsxwriter::Workbook;

fn write_fixture() -> tempfile::NamedTempFile {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Data").unwrap();
    ws.write_string(0, 0, "name").unwrap();
    ws.write_string(0, 1, "amount").unwrap();
    ws.write_string(1, 0, "alpha").unwrap();
    ws.write_number(1, 1, 10.5).unwrap();
    ws.write_string(2, 0, "beta").unwrap();
    ws.write_number(2, 1, 20.0).unwrap();
    let f = tempfile::NamedTempFile::new().unwrap();
    wb.save(f.path()).unwrap();
    f
}

#[test]
fn builder_and_validator_happy_path() {
    let f = write_fixture();
    let report = WorkbookAnalyzer::analyze(f.path()).unwrap();

    let mut sb = SchemaBuilder::new(1);
    let id_name = sb.add_field("name", DataType::Text, false).unwrap();
    let id_amount = sb.add_field("amount", DataType::Decimal, false).unwrap();
    let schema: UserSchema = sb.build();

    let mut mb = MappingBuilder::new(&schema);
    let src = mb
        .add_source(
            "src1",
            "Data",
            Some(0),
            DataRange::FromHeader {
                header_row: 0,
                start_row_offset: 0,
            },
            0,
            MergedCellPolicy::TopLeftOnly,
        )
        .unwrap();
    mb.bind(id_name, src, ColumnRef::ByIndex(0)).unwrap();
    mb.bind(id_amount, src, ColumnRef::ByIndex(1)).unwrap();
    let mapping: SourceMapping = mb.build();

    assert!(SchemaValidator::validate(&schema, &mapping, &report, &[]).is_ok());
}

#[test]
fn validator_catches_unbound_field() {
    let f = write_fixture();
    let report = WorkbookAnalyzer::analyze(f.path()).unwrap();

    let mut sb = SchemaBuilder::new(1);
    let _id_name = sb.add_field("name", DataType::Text, false).unwrap();
    let id_extra = sb.add_field("extra", DataType::Text, false).unwrap();
    let schema = sb.build();

    let mut mb = MappingBuilder::new(&schema);
    let src = mb
        .add_source(
            "src1",
            "Data",
            Some(0),
            DataRange::FromHeader {
                header_row: 0,
                start_row_offset: 0,
            },
            0,
            MergedCellPolicy::TopLeftOnly,
        )
        .unwrap();
    mb.bind(_id_name, src, ColumnRef::ByIndex(0)).unwrap();
    // note: id_extra unbound
    let mapping = mb.build();

    let issues = SchemaValidator::validate(&schema, &mapping, &report, &[]).unwrap_err();
    assert!(issues.iter().any(|i| i.message.contains("extra")));
    let _ = id_extra;
}

#[test]
fn deriver_with_empty_pipeline_returns_schema_columns() {
    let schema = UserSchema {
        fields: vec![domain::Field {
            id: uuid::Uuid::now_v7(),
            user_name: "x".into(),
            data_type: DataType::Integer,
            nullable: false,
            version: 1,
        }],
        version: 1,
    };
    let pipeline = PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 1,
        steps: vec![],
    };
    let out: OutputSchema = OutputSchemaDeriver::derive(&schema, &pipeline, &[]).unwrap();
    assert_eq!(out.columns.len(), 1);
    assert_eq!(out.columns[0].name, "x");
}