//! Import engine — normalization proposals, approved-only adapter, batch records.
//!
//! Phase 6.
//!
//! Per R-I1..R-I4:
//! - [`NormalizationPlanner`] *proposes* normalizations (no mutation).
//! - [`DefaultAdapter`] *applies* only approved proposals (no silent normalization).
//! - [`ImportBatch`] records file, hash, time, row count, approved set, warnings.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod adapter;
pub mod batch;
pub mod error;
pub mod planner;
pub mod proposal;

pub use adapter::DefaultAdapter;
pub use batch::ImportBatch;
pub use error::ImportError;
pub use planner::NormalizationPlanner;
pub use proposal::{NormalizationProposal, ProposalKind};
