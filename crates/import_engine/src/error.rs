//! Import engine errors.

use thiserror::Error;

/// Errors raised by the import engine.
#[derive(Debug, Error)]
pub enum ImportError {
    /// I/O failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// A proposal is malformed.
    #[error("invalid proposal: {0}")]
    InvalidProposal(String),

    /// An approved id is not among the proposals.
    #[error("proposal not found: {0}")]
    ProposalNotFound(uuid::Uuid),
}
