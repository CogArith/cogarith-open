//! Traits, injection point and dispatch.
//!
//! # Injection, not compilation
//!
//! This crate never links against a container parser. The application supplies a
//! [`CogarithAdapter`] through [`LoaderBuilder`]; without one, `.cogarith` loads
//! return [`LoadError::FormatNotSupported`].

use std::{collections::HashMap, path::Path, sync::Arc};

use candle_core::{Device, Tensor};

use crate::{
    error::{InferenceError, LoadError},
    format::{detect_format, ModelFormat},
    tokenizer::Tokenizer,
};

/// Read-only tensor view over a foreign container.
///
/// Names are generic LLM tensor names (`token_embd.weight`,
/// `blk.0.attn_q.weight`, ...). The container's own bookkeeping stays inside the
/// adapter.
pub trait VarBuilderLike: Send + Sync {
    /// Fetch a tensor by name, validating its shape.
    fn get(&self, name: &str, shape: &[usize]) -> Result<Tensor, LoadError>;

    /// Free-form model metadata (`hidden_size`, `num_attention_heads`, ...).
    fn metadata(&self) -> &HashMap<String, String>;
}

/// Injection point for the private container format.
pub trait CogarithAdapter: Send + Sync {
    /// Build an executable model from `path`.
    ///
    /// This is the primary path used by [`Loader`].
    fn load_model(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError>;

    /// Optional tensor-level view, for tooling and inspection.
    ///
    /// The default implementation reports the format as unsupported, so an
    /// adapter only has to implement [`CogarithAdapter::load_model`].
    fn load_var_builder(
        &self,
        path: &Path,
        device: &Device,
    ) -> Result<Box<dyn VarBuilderLike>, LoadError> {
        let _ = (path, device);
        Err(LoadError::FormatNotSupported {
            format: ModelFormat::Cogarith,
        })
    }
}

/// A loaded model that can run forward passes.
pub trait LoadedModel: Send {
    /// Run a forward pass over `input_ids` shaped `[batch, seq]`.
    ///
    /// Returns logits shaped `[batch, vocab]` for the **last** position only.
    /// That is what candle's Llama implementations produce (they slice
    /// `(.., seq_len - 1, ..)` before the output head), so the contract keeps
    /// every backend consistent rather than pretending to return all positions.
    fn forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError>;

    /// Greedy-decode `max_tokens` tokens after `prompt_ids`.
    fn generate_tokens(
        &mut self,
        prompt_ids: &[u32],
        max_tokens: usize,
    ) -> Result<Vec<u32>, InferenceError>;

    /// Vocabulary size reported by the artifact.
    fn vocab_size(&self) -> usize;

    /// Model metadata, if the format carries any.
    fn metadata(&self) -> &HashMap<String, String>;

    /// Tokenizer attached at build time, if any.
    fn tokenizer(&self) -> Option<Arc<dyn Tokenizer>> {
        None
    }

    /// Encode `prompt`, greedy-decode, and decode the result.
    ///
    /// Requires a tokenizer; otherwise returns
    /// [`InferenceError::TokenizerUnavailable`].
    fn generate(&mut self, prompt: &str, max_tokens: usize) -> Result<String, InferenceError> {
        let tokenizer = self
            .tokenizer()
            .ok_or(InferenceError::TokenizerUnavailable)?;
        let ids = tokenizer.encode(prompt)?;
        if ids.is_empty() {
            return Err(InferenceError::BackendError(
                "prompt encoded to zero tokens".into(),
            ));
        }
        let mut all = ids.clone();
        all.extend(self.generate_tokens(&ids, max_tokens)?);
        tokenizer.decode(&all)
    }
}

/// A loader for exactly one [`ModelFormat`].
pub trait ModelLoader: Send + Sync {
    /// Format this loader handles.
    fn format(&self) -> ModelFormat;

    /// Load the artifact at `path` onto `device`.
    fn load(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError>;
}

/// Builder that wires the optional adapter and tokenizer into a [`Loader`].
#[derive(Default)]
pub struct LoaderBuilder {
    cogarith_adapter: Option<Box<dyn CogarithAdapter>>,
    tokenizer: Option<Arc<dyn Tokenizer>>,
}

impl LoaderBuilder {
    /// Create an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register the adapter used for `.cogarith` artifacts.
    pub fn with_cogarith_adapter(mut self, adapter: Box<dyn CogarithAdapter>) -> Self {
        self.cogarith_adapter = Some(adapter);
        self
    }

    /// Attach a tokenizer, enabling [`LoadedModel::generate`].
    pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self {
        self.tokenizer = Some(tokenizer);
        self
    }

    /// Finish the builder.
    pub fn build(self) -> Loader {
        Loader {
            cogarith_adapter: self.cogarith_adapter,
            tokenizer: self.tokenizer,
        }
    }
}

impl std::fmt::Debug for LoaderBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LoaderBuilder")
            .field("has_cogarith_adapter", &self.cogarith_adapter.is_some())
            .field("has_tokenizer", &self.tokenizer.is_some())
            .finish()
    }
}

/// Dispatches to the loader that matches the detected format.
pub struct Loader {
    cogarith_adapter: Option<Box<dyn CogarithAdapter>>,
    #[cfg_attr(not(any(feature = "gguf", feature = "safetensors")), allow(dead_code))]
    tokenizer: Option<Arc<dyn Tokenizer>>,
}

impl Loader {
    /// Detect the format of `path` without loading it.
    pub fn detect(&self, path: impl AsRef<Path>) -> Result<ModelFormat, LoadError> {
        detect_format(path)
    }

    /// Whether a `.cogarith` adapter was injected.
    pub fn has_cogarith_adapter(&self) -> bool {
        self.cogarith_adapter.is_some()
    }

    /// Load `path` onto `device`, choosing the backend from the detected format.
    pub fn load(
        &self,
        path: impl AsRef<Path>,
        device: &Device,
    ) -> Result<Box<dyn LoadedModel>, LoadError> {
        let path = path.as_ref();
        let format = detect_format(path)?;
        match format {
            ModelFormat::Cogarith => match self.cogarith_adapter.as_ref() {
                Some(adapter) => adapter.load_model(path, device),
                None => Err(LoadError::FormatNotSupported { format }),
            },
            ModelFormat::Gguf => self.load_gguf(path, device),
            ModelFormat::SafeTensors => self.load_safetensors(path, device),
        }
    }

    #[cfg(feature = "gguf")]
    fn load_gguf(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError> {
        let loader = crate::backend::gguf::GgufLoader::new(self.tokenizer.clone());
        loader.load(path, device)
    }

    #[cfg(not(feature = "gguf"))]
    fn load_gguf(&self, _path: &Path, _device: &Device) -> Result<Box<dyn LoadedModel>, LoadError> {
        Err(LoadError::FormatNotSupported {
            format: ModelFormat::Gguf,
        })
    }

    #[cfg(feature = "safetensors")]
    fn load_safetensors(
        &self,
        path: &Path,
        device: &Device,
    ) -> Result<Box<dyn LoadedModel>, LoadError> {
        let loader = crate::backend::safetensors::SafeTensorsLoader::new(self.tokenizer.clone());
        loader.load(path, device)
    }

    #[cfg(not(feature = "safetensors"))]
    fn load_safetensors(
        &self,
        _path: &Path,
        _device: &Device,
    ) -> Result<Box<dyn LoadedModel>, LoadError> {
        Err(LoadError::FormatNotSupported {
            format: ModelFormat::SafeTensors,
        })
    }
}

impl std::fmt::Debug for Loader {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Loader")
            .field("has_cogarith_adapter", &self.has_cogarith_adapter())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    struct StubModel {
        vocab: usize,
        metadata: HashMap<String, String>,
    }

    impl LoadedModel for StubModel {
        fn forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError> {
            let (batch, _seq) = input_ids
                .dims2()
                .map_err(|_| InferenceError::shape(vec![1, 1], input_ids.dims().to_vec()))?;
            Tensor::zeros(
                (batch, self.vocab),
                candle_core::DType::F32,
                input_ids.device(),
            )
            .map_err(InferenceError::from)
        }

        fn generate_tokens(
            &mut self,
            prompt_ids: &[u32],
            max_tokens: usize,
        ) -> Result<Vec<u32>, InferenceError> {
            Ok(vec![prompt_ids[0]; max_tokens])
        }

        fn vocab_size(&self) -> usize {
            self.vocab
        }

        fn metadata(&self) -> &HashMap<String, String> {
            &self.metadata
        }
    }

    struct StubAdapter {
        called: std::sync::atomic::AtomicUsize,
    }

    impl CogarithAdapter for StubAdapter {
        fn load_model(
            &self,
            _path: &Path,
            _device: &Device,
        ) -> Result<Box<dyn LoadedModel>, LoadError> {
            self.called
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(Box::new(StubModel {
                vocab: 32,
                metadata: HashMap::new(),
            }))
        }
    }

    fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "cogarith-open-loader-{}-{}-{name}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(bytes).unwrap();
        path
    }

    #[test]
    fn cogarith_without_adapter_is_not_supported_and_does_not_panic() {
        let path = temp_file("no-adapter.cogarith", b"COGA\x02\x00\x00\x00");
        let loader = LoaderBuilder::new().build();
        assert!(!loader.has_cogarith_adapter());
        match loader.load(&path, &Device::Cpu) {
            Err(LoadError::FormatNotSupported { format }) => {
                assert_eq!(format, ModelFormat::Cogarith)
            }
            Ok(_) => panic!("expected FormatNotSupported, got a loaded model"),
            Err(other) => panic!("expected FormatNotSupported, got {other}"),
        }
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn cogarith_with_adapter_dispatches_to_it() {
        let path = temp_file("with-adapter.cogarith", b"COGA\x02\x00\x00\x00");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter {
                called: std::sync::atomic::AtomicUsize::new(0),
            }))
            .build();
        assert!(loader.has_cogarith_adapter());
        let mut model = loader.load(&path, &Device::Cpu).unwrap();
        assert_eq!(model.vocab_size(), 32);
        let logits = model
            .forward(&Tensor::zeros((1, 3), candle_core::DType::U32, &Device::Cpu).unwrap())
            .unwrap();
        assert_eq!(logits.dims(), &[1, 32]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn generate_without_tokenizer_is_an_error() {
        let path = temp_file("no-tokenizer.cogarith", b"COGA\x02\x00\x00\x00");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter {
                called: std::sync::atomic::AtomicUsize::new(0),
            }))
            .build();
        let mut model = loader.load(&path, &Device::Cpu).unwrap();
        assert!(matches!(
            model.generate("hi", 4),
            Err(InferenceError::TokenizerUnavailable)
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn unknown_format_is_reported_by_loader() {
        let path = temp_file("unknown.bin", b"nope");
        let loader = LoaderBuilder::new().build();
        assert!(matches!(
            loader.load(&path, &Device::Cpu),
            Err(LoadError::UnknownFormat { .. })
        ));
        let _ = std::fs::remove_file(path);
    }
}
