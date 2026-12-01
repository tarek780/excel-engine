//! Function registry.

use std::collections::HashMap;
use std::sync::Arc;

use domain::{FunctionId, FunctionSignature};

use crate::function::TransformFunction;

/// A registry of [`TransformFunction`]s.
#[derive(Clone, Default)]
pub struct FunctionRegistry {
    map: HashMap<FunctionId, Arc<dyn TransformFunction>>,
}

impl FunctionRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a function. Replaces any existing entry with the same id.
    pub fn register(&mut self, f: Arc<dyn TransformFunction>) {
        let id = f.signature().id.clone();
        self.map.insert(id, f);
    }

    /// Looks up a function by id.
    pub fn get(&self, id: &FunctionId) -> Option<Arc<dyn TransformFunction>> {
        self.map.get(id).cloned()
    }

    /// Returns all signatures (for GUI / validator).
    pub fn signatures(&self) -> Vec<FunctionSignature> {
        let mut v: Vec<_> = self.map.values().map(|f| f.signature().clone()).collect();
        v.sort_by(|a, b| a.id.0.cmp(&b.id.0));
        v
    }

    pub fn with_mvp_functions() -> Self {
        let mut r = Self::new();
        // Aggregates.
        r.register(Arc::new(crate::functions::Sum));
        r.register(Arc::new(crate::functions::Count));
        r.register(Arc::new(crate::functions::Min));
        r.register(Arc::new(crate::functions::Max));
        r.register(Arc::new(crate::functions::Average));
        // Row-wise.
        r.register(Arc::new(crate::functions::Add));
        r.register(Arc::new(crate::functions::Subtract));
        r.register(Arc::new(crate::functions::Multiply));
        r.register(Arc::new(crate::functions::Divide));
        r.register(Arc::new(crate::functions::Concat));
        r
    }
}
