//! Integration tests for 7A.

use domain::{FunctionId, Value};
use std::sync::Arc;
use transform_engine::{FunctionContext, FunctionRegistry, FunctionResult, TransformFunction};

#[tokio::test]
async fn mvp_registry_has_all_functions() {
    let r = FunctionRegistry::with_mvp_functions();
    assert_eq!(r.signatures().len(), 10);
    for id in [
        "builtin.sum",
        "builtin.count",
        "builtin.min",
        "builtin.max",
        "builtin.average",
        "builtin.add",
        "builtin.subtract",
        "builtin.multiply",
        "builtin.divide",
        "builtin.concat",
    ] {
        assert!(r.get(&FunctionId(id.into())).is_some(), "missing {}", id);
    }
}

#[tokio::test]
async fn sum_aggregates_decimals() {
    let r = FunctionRegistry::with_mvp_functions();
    let f: Arc<dyn TransformFunction> = r.get(&FunctionId("builtin.sum".into())).unwrap();
    let ctx = FunctionContext {
        inputs: &[
            Value::Integer(1),
            Value::Integer(2),
            Value::Decimal(rust_decimal::Decimal::new(35, 1)),
        ],
        table: None,
    };
    let out = f.execute(&ctx).await.unwrap();
    match out {
        FunctionResult::Scalar(Value::Decimal(d)) => {
            assert_eq!(d, rust_decimal::Decimal::new(65, 1));
        }
        other => panic!("unexpected: {:?}", other),
    }
}

#[tokio::test]
async fn average_handles_empty() {
    let r = FunctionRegistry::with_mvp_functions();
    let f = r.get(&FunctionId("builtin.average".into())).unwrap();
    let ctx = FunctionContext {
        inputs: &[],
        table: None,
    };
    let out = f.execute(&ctx).await.unwrap();
    assert!(matches!(out, FunctionResult::Scalar(Value::Null)));
}
