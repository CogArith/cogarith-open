//! Error types shared by loaders and backends.

use std::path::PathBuf;

use crate::format::ModelFormat;

/// Failure while loading an artifact.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The file is not one of the recognised formats.
    #[error("unknown model format: {path}")]
    UnknownFormat {
        /// Path that was inspected.
        path: PathBuf,
    },

    /// The format was recognised but no loader can handle it.
    ///
    /// This is what a `.cogarith` load returns when the application did not
    /// inject an adapter.
    #[error("format {format} is not supported by this build or has no adapter registered")]
    FormatNotSupported {
        /// Format that was detected.
        format: ModelFormat,
    },

    /// The file claims a format but its contents do not match.
    #[error("malformed {format} file: {reason}")]
    MalformedFile {
        /// Format that was detected.
        format: ModelFormat,
        /// Human readable detail.
        reason: String,
    },

    /// Filesystem failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// The injected adapter rejected the artifact.
    ///
    /// Opaque by contract: the payload is a short category, **not** a dump of
    /// container internals. Build it with [`LoadError::adapter`] so the text
    /// never carries tensor names, layout indices, structural terms or any other
    /// detail from which the private format could be reconstructed.
    #[error("adapter error: {0}")]
    AdapterError(String),

    /// The inference backend rejected the artifact.
    ///
    /// Opaque by contract: a short technical category, never a dump of internal
    /// container or model structure.
    #[error("backend error: {0}")]
    Backend(String),
}

impl LoadError {
    /// Build a [`LoadError::MalformedFile`] without repeating the format name.
    pub fn malformed(format: ModelFormat, reason: impl Into<String>) -> Self {
        Self::MalformedFile {
            format,
            reason: reason.into(),
        }
    }

    /// Build an opaque [`LoadError::AdapterError`] from a short category code.
    ///
    /// This is the only sanctioned way for an adapter to report a failure: pass
    /// a generic category such as `"adapter load failed: missing component"` and
    /// **never** internal identifiers (tensor names, layout indices, structural
    /// terms). Keeping the payload category-level is what lets the public
    /// interface stay callable without exposing the private container.
    pub fn adapter(category: impl Into<String>) -> Self {
        Self::AdapterError(category.into())
    }

    /// Build an opaque [`LoadError::Backend`] from a short category code.
    ///
    /// The payload must stay a generic backend category. Never embed tensor
    /// names, layout indices or other container-structure terms in it.
    pub fn backend(category: impl Into<String>) -> Self {
        Self::Backend(category.into())
    }
}

impl From<candle_core::Error> for LoadError {
    fn from(error: candle_core::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

/// Failure during inference.
#[derive(Debug, thiserror::Error)]
pub enum InferenceError {
    /// A tensor did not have the shape the backend expected.
    #[error("shape mismatch: expected {expected:?}, got {actual:?}")]
    ShapeMismatch {
        /// Shape the backend expected.
        expected: Vec<usize>,
        /// Shape that was supplied.
        actual: Vec<usize>,
    },

    /// The backend failed for any other reason.
    #[error("backend error: {0}")]
    BackendError(String),

    /// The device ran out of memory.
    #[error("out of memory")]
    OutOfMemory,

    /// `generate` was called on a model that has no tokenizer attached.
    #[error(
        "no tokenizer attached; use generate_tokens or attach one with LoaderBuilder::with_tokenizer"
    )]
    TokenizerUnavailable,

    /// A token id was outside the vocabulary.
    #[error("token id {id} is outside the vocabulary (size {vocab})")]
    InvalidToken {
        /// Offending id.
        id: u32,
        /// Vocabulary size reported by the model.
        vocab: usize,
    },
}

impl From<candle_core::Error> for InferenceError {
    fn from(error: candle_core::Error) -> Self {
        let message = error.to_string();
        if message.to_ascii_lowercase().contains("out of memory") {
            return Self::OutOfMemory;
        }
        Self::BackendError(message)
    }
}

impl InferenceError {
    /// Build a [`InferenceError::ShapeMismatch`] from expected/actual shapes.
    pub fn shape(expected: impl Into<Vec<usize>>, actual: impl Into<Vec<usize>>) -> Self {
        Self::ShapeMismatch {
            expected: expected.into(),
            actual: actual.into(),
        }
    }
}
