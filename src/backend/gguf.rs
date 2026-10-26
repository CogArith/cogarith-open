//! GGUF backend, backed by candle's quantized Llama implementation.

use std::{collections::HashMap, fs::File, path::Path, sync::Arc};

use candle_core::{
    quantized::gguf_file::{self, Value},
    Device, Tensor,
};
use candle_transformers::models::quantized_llama::ModelWeights;

use crate::{
    error::{InferenceError, LoadError},
    format::ModelFormat,
    loader::{LoadedModel, ModelLoader},
    tokenizer::Tokenizer,
};

/// Loads GGUF artifacts.
pub struct GgufLoader {
    tokenizer: Option<Arc<dyn Tokenizer>>,
}

impl GgufLoader {
    /// Create a loader, optionally attaching a tokenizer for `generate`.
    pub fn new(tokenizer: Option<Arc<dyn Tokenizer>>) -> Self {
        Self { tokenizer }
    }
}

impl ModelLoader for GgufLoader {
    fn format(&self) -> ModelFormat {
        ModelFormat::Gguf
    }

    fn load(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError> {
        let mut file = File::open(path)?;
        let content = gguf_file::Content::read(&mut file)
            .map_err(|error| LoadError::malformed(ModelFormat::Gguf, error.to_string()))?;

        let metadata = content
            .metadata
            .iter()
            .filter_map(|(key, value)| value_to_string(value).map(|value| (key.clone(), value)))
            .collect::<HashMap<_, _>>();

        let vocab = vocabulary_size(&content).ok_or_else(|| {
            LoadError::malformed(
                ModelFormat::Gguf,
                "neither llama.vocab_size nor tokenizer.ggml.tokens is present",
            )
        })?;

        let weights = ModelWeights::from_gguf(content, &mut file, device)
            .map_err(|error| LoadError::malformed(ModelFormat::Gguf, error.to_string()))?;

        Ok(Box::new(GgufModel {
            weights,
            tokenizer: self.tokenizer.clone(),
            metadata,
            vocab,
            device: device.clone(),
            position: 0,
        }))
    }
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::U8(value) => Some(value.to_string()),
        Value::I8(value) => Some(value.to_string()),
        Value::U16(value) => Some(value.to_string()),
        Value::I16(value) => Some(value.to_string()),
        Value::U32(value) => Some(value.to_string()),
        Value::I32(value) => Some(value.to_string()),
        Value::U64(value) => Some(value.to_string()),
        Value::I64(value) => Some(value.to_string()),
        Value::F32(value) => Some(value.to_string()),
        Value::F64(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        Value::String(value) => Some(value.clone()),
        Value::Array(_) => None,
    }
}

fn vocabulary_size(content: &gguf_file::Content) -> Option<usize> {
    if let Some(value) = content.metadata.get("llama.vocab_size") {
        if let Ok(size) = value.to_u32() {
            return Some(size as usize);
        }
    }
    match content.metadata.get("tokenizer.ggml.tokens") {
        Some(Value::Array(tokens)) => Some(tokens.len()),
        _ => None,
    }
}

struct GgufModel {
    weights: ModelWeights,
    tokenizer: Option<Arc<dyn Tokenizer>>,
    metadata: HashMap<String, String>,
    vocab: usize,
    device: Device,
    position: usize,
}

impl GgufModel {
    fn argmax(logits: &Tensor) -> Result<u32, InferenceError> {
        // candle's Llama returns `[batch, vocab]` for the last position.
        Ok(logits.squeeze(0)?.argmax(0)?.to_scalar::<u32>()?)
    }
}

impl LoadedModel for GgufModel {
    fn forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError> {
        let dims = input_ids.dims().to_vec();
        let (batch, seq) = input_ids
            .dims2()
            .map_err(|_| InferenceError::shape(vec![1, 0], dims.clone()))?;
        if batch != 1 {
            return Err(InferenceError::shape(vec![1, seq], dims));
        }
        let logits = self.weights.forward(input_ids, self.position)?;
        self.position += seq;
        Ok(logits)
    }

    fn generate_tokens(
        &mut self,
        prompt_ids: &[u32],
        max_tokens: usize,
    ) -> Result<Vec<u32>, InferenceError> {
        if prompt_ids.is_empty() {
            return Err(InferenceError::BackendError("empty prompt".into()));
        }
        if let Some(id) = prompt_ids.iter().find(|id| **id as usize >= self.vocab) {
            return Err(InferenceError::InvalidToken {
                id: *id,
                vocab: self.vocab,
            });
        }
        self.weights.clear_kv_cache();
        self.position = 0;

        let prompt = Tensor::from_vec(prompt_ids.to_vec(), (1, prompt_ids.len()), &self.device)?;
        let mut logits = self.weights.forward(&prompt, 0)?;
        self.position = prompt_ids.len();

        let mut generated = Vec::with_capacity(max_tokens);
        for _ in 0..max_tokens {
            let next = Self::argmax(&logits)?;
            generated.push(next);
            let input = Tensor::from_vec(vec![next], (1, 1), &self.device)?;
            logits = self.weights.forward(&input, self.position)?;
            self.position += 1;
        }
        Ok(generated)
    }

    fn vocab_size(&self) -> usize {
        self.vocab
    }

    fn metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }

    fn tokenizer(&self) -> Option<Arc<dyn Tokenizer>> {
        self.tokenizer.clone()
    }
}
