//! Transform engine errors.

use domain::FunctionId;
use thiserror::Error;

/// Errors raised by a [`crate::TransformFunction`].
#[derive(Debug, Error)]
pub enum TransformError {
    /// The function id is not registered.
    #[error("unknown function: {0}")]
    UnknownFunction(FunctionId),

    /// A function received an input it cannot handle.
    #[error("bad input for {function}: {message}")]
    BadInput {
        /// Function id.
        function: FunctionId,
        /// Message.
        message: String,
    },

    /// An ordinary step failure (D073).
    #[error("ordinary failure: {0}")]
    Ordinary(String),

    /// A catastrophic step failure (D071, D072, D073).
    #[error("catastrophic: {0}")]
    Catastrophic(String),
}
