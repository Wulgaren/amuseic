//! Error types for the kotone toolkit.

use thiserror::Error;

/// Unified error type returned by kotone operations.
#[derive(Debug, Error)]
pub enum KotoneError {
    #[error("{0}")]
    InvalidInput(String),

    #[error("{0}")]
    Crypto(String),

    #[error("{0}")]
    VerificationFailed(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KotoneError>;
