//! Tokenizer abstraction.
//!
//! `generate` needs to turn text into token ids and back. The trait is tiny on
//! purpose: an application can plug in any implementation, and the crate keeps
//! the optional HuggingFace implementation behind the `tokenizer` feature.

#[cfg(feature = "tokenizer")]
use std::path::Path;

use crate::error::InferenceError;

#[cfg(feature = "tokenizer")]
use crate::error::LoadError;

/// Text <-> token ids.
pub trait Tokenizer: Send + Sync {
    /// Encode `text`, including any special tokens the tokenizer adds.
    fn encode(&self, text: &str) -> Result<Vec<u32>, InferenceError>;

    /// Decode token ids back to text, skipping special tokens.
    fn decode(&self, ids: &[u32]) -> Result<String, InferenceError>;
}

/// HuggingFace `tokenizer.json` implementation.
#[cfg(feature = "tokenizer")]
pub struct HuggingFaceTokenizer {
    inner: tokenizers::Tokenizer,
}

#[cfg(feature = "tokenizer")]
impl HuggingFaceTokenizer {
    /// Load a `tokenizer.json` file.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let inner = tokenizers::Tokenizer::from_file(path.as_ref()).map_err(|error| {
            LoadError::Backend(format!(
                "failed to read tokenizer {}: {error}",
                path.as_ref().display()
            ))
        })?;
        Ok(Self { inner })
    }
}

#[cfg(feature = "tokenizer")]
impl Tokenizer for HuggingFaceTokenizer {
    fn encode(&self, text: &str) -> Result<Vec<u32>, InferenceError> {
        self.inner
            .encode(text, true)
            .map(|encoding| encoding.get_ids().to_vec())
            .map_err(|error| InferenceError::BackendError(error.to_string()))
    }

    fn decode(&self, ids: &[u32]) -> Result<String, InferenceError> {
        self.inner
            .decode(ids, true)
            .map_err(|error| InferenceError::BackendError(error.to_string()))
    }
}

#[cfg(feature = "tokenizer")]
impl std::fmt::Debug for HuggingFaceTokenizer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("HuggingFaceTokenizer").finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    struct UpperTokenizer;

    impl Tokenizer for UpperTokenizer {
        fn encode(&self, text: &str) -> Result<Vec<u32>, InferenceError> {
            Ok(text.bytes().map(u32::from).collect())
        }

        fn decode(&self, ids: &[u32]) -> Result<String, InferenceError> {
            Ok(ids.iter().map(|id| *id as u8 as char).collect())
        }
    }

    #[test]
    fn custom_tokenizer_round_trips_through_the_trait() {
        let tokenizer: Arc<dyn Tokenizer> = Arc::new(UpperTokenizer);
        let ids = tokenizer.encode("ab").unwrap();
        assert_eq!(ids, vec![97, 98]);
        assert_eq!(tokenizer.decode(&ids).unwrap(), "ab");
    }
}
