//! Integration tests for excel_engine.
//!
//! We generate xlsx files at test time with `rust_xlsxwriter` to avoid
//! relying on an external `2025.xlsx` fixture.

use domain::{CellReferenceProvider, DataType};
use excel_engine::{CalamineProvider, WorkbookAnalyzer};
use rust_xlsxwriter::Workbook;

fn write_fixture() -> tempfile::NamedTempFile {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Data").unwrap();
    ws.write_string(0, 0, "name").unwrap();
    ws.write_string(0, 1, "amount").unwrap();
    ws.write_string(0, 2, "date").unwrap();
    ws.write_string(1, 0, "alpha").unwrap();
    ws.write_number(1, 1, 10.5).unwrap();
    ws.write_string(1, 2, "2025-01-01").unwrap();
    ws.write_string(2, 0, "beta").unwrap();
    ws.write_number(2, 1, 20.0).unwrap();
    ws.write_string(2, 2, "2025-02-01").unwrap();
    let f = tempfile::NamedTempFile::new().unwrap();
    wb.save(f.path()).unwrap();
    f
}

#[test]
fn analyze_fixture_succeeds() {
    let f = write_fixture();
    let report = WorkbookAnalyzer::analyze(f.path()).unwrap();
    assert_eq!(report.sheets.len(), 1);
    let s = &report.sheets[0];
    assert_eq!(s.name, "Data");
    assert!(s.dimensions.is_some());
    assert!(!s.header_candidates.is_empty());
    assert!(!s.columns.is_empty());
}

#[tokio::test]
async fn provider_reads_cells() {
    let f = write_fixture();
    let (_report, provider): (_, CalamineProvider) =
        WorkbookAnalyzer::analyze_to_provider(f.path()).unwrap();
    assert_eq!(provider.sheet_names(), vec!["Data".to_string()]);
    let cell = provider.get_cell("Data", 1, 0).await.unwrap().unwrap();
    assert_eq!(cell.raw, domain::Value::Text("alpha".to_string()));
    let num = provider.get_cell("Data", 1, 1).await.unwrap().unwrap();
    assert!(matches!(num.raw, domain::Value::Decimal(_)));
}

#[test]
fn inferred_types_are_reasonable() {
    let f = write_fixture();
    let report = WorkbookAnalyzer::analyze(f.path()).unwrap();
    let s = &report.sheets[0];
    // Column 1 (amount) should be Decimal.
    let amount_col = s.columns.iter().find(|c| c.col_index == 1).unwrap();
    assert_eq!(amount_col.inferred_type, DataType::Decimal);
}
