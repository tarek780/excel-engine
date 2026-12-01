//! Sheet-writing helpers.

use domain::{Table, Value};
use rust_xlsxwriter::{Format, Workbook, Worksheet};

use crate::error::ExportError;

/// Writes `value` to `(row, col)` in `ws`.
pub(crate) fn write_value(
    ws: &mut Worksheet,
    row: u32,
    col: u16,
    value: &Value,
) -> Result<(), ExportError> {
    match value {
        Value::Null => {
            ws.write_blank(row, col, &Format::default())?;
        }
        Value::Integer(i) => {
            ws.write_number(row, col, *i as f64)?;
        }
        Value::Decimal(d) => {
            let f = f64::try_from(*d).map_err(|e| ExportError::Invalid(e.to_string()))?;
            ws.write_number(row, col, f)?;
        }
        Value::Text(s) | Value::Category(s) => {
            ws.write_string(row, col, s)?;
        }
        Value::Date(d) => {
            ws.write_string(row, col, d.to_string())?;
        }
        Value::Boolean(b) => {
            ws.write_boolean(row, col, *b)?;
        }
    }
    Ok(())
}

/// Writes a `Table` into `ws` starting at `(start_row, 0)`.
pub(crate) fn write_table(
    wb: &mut Workbook,
    sheet_name: &str,
    table: &Table,
) -> Result<(), ExportError> {
    let ws = wb.add_worksheet();
    ws.set_name(sheet_name)?;

    // Header.
    for (c, col) in table.columns.iter().enumerate() {
        ws.write_string(0, c as u16, &col.name)?;
    }
    // Rows.
    for (r, row) in table.rows.iter().enumerate() {
        let xr = (r + 1) as u32;
        for (c, v) in row.values.iter().enumerate() {
            write_value(ws, xr, c as u16, v)?;
        }
    }
    Ok(())
}