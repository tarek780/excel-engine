//! Integration tests for import_engine.

use std::collections::HashSet;

use domain::{Column, Row, Table, Value};
use import_engine::{DefaultAdapter, NormalizationPlanner, ProposalKind};

fn sample_table() -> Table {
    Table {
        columns: vec![Column {
            name: "x".into(),
            data_type: domain::DataType::Text,
        }],
        rows: vec![
            Row {
                values: vec![Value::Text("  hello  ".into())],
            },
            Row {
                values: vec![Value::Text("42".into())],
            },
            Row {
                values: vec![Value::Text("".into())],
            },
            Row {
                values: vec![Value::Integer(7)],
            },
        ],
    }
}

#[test]
fn planner_proposes_expected_kinds() {
    let t = sample_table();
    let props = NormalizationPlanner::plan(&t);
    let kinds: Vec<_> = props.iter().map(|p| p.kind).collect();
    assert!(kinds.contains(&ProposalKind::TrimWhitespace));
    assert!(kinds.contains(&ProposalKind::ParseInteger));
    assert!(kinds.contains(&ProposalKind::UnifyNull));
    // Integer cell should not produce a proposal.
    assert!(!props.iter().any(|p| p.row == 3));
}

#[test]
fn adapter_applies_only_approved() {
    let t = sample_table();
    let props = NormalizationPlanner::plan(&t);
    let approved: HashSet<_> = props
        .iter()
        .filter(|p| p.kind == ProposalKind::ParseInteger)
        .map(|p| p.id)
        .collect();
    let (out, applied) = DefaultAdapter::apply(&t, &props, &approved).unwrap();
    assert_eq!(applied.len(), 1);
    // Row 1, col 0 should now be Integer(42).
    assert_eq!(out.rows[1].values[0], Value::Integer(42));
    // Row 0 should still have the untrimmed string.
    assert_eq!(out.rows[0].values[0], Value::Text("  hello  ".into()));
    // Original table unchanged.
    assert_eq!(t.rows[0].values[0], Value::Text("  hello  ".into()));
}
