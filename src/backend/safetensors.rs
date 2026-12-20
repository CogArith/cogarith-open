//! SafeTensors backend, backed by candle's Llama implementation.

use std::{
    collections::HashMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::llama::{self, Llama, LlamaConfig};

use crate::{
    error::{InferenceError, LoadError},
    format::ModelFormat,
    loader::{LoadedModel, ModelLoader},
    tokenizer::Tokenizer,
};

/// Loads SafeTensors artifacts.
///
/// A SafeTensors file carries no architecture description, so the loader looks
/// for a HuggingFace `config.json` next to it: `<dir>/config.json` first, then
/// `<stem>.config.json`.
///
/// That discovery is a convenience, not a contract: when a caller knows which
/// config belongs to the checkpoint, it should pass it explicitly with
/// [`SafeTensorsLoader::with_config`]. An explicit path is authoritative — if it
/// is missing or unreadable the load fails instead of silently falling back to
/// a discovered file, because a wrong architecture that happens to parse is
/// worse than a clear error.
pub struct SafeTensorsLoader {
    tokenizer: Option<Arc<dyn Tokenizer>>,
    /// Explicit config path; overrides sibling discovery when set.
    config_path: Option<PathBuf>,
}

impl SafeTensorsLoader {
    /// Create a loader, optionally attaching a tokenizer for `generate`.
    pub fn new(tokenizer: Option<Arc<dyn Tokenizer>>) -> Self {
        Self {
            tokenizer,
            config_path: None,
        }
    }

    /// Use an explicit `config.json` instead of discovering a sibling file.
    ///
    /// The path is authoritative: no sibling discovery runs afterwards, so a
    /// checkpoint whose real config lives elsewhere cannot silently pick up an
    /// unrelated `config.json` that happens to sit next to it.
    pub fn with_config(mut self, config_path: impl Into<PathBuf>) -> Self {
        self.config_path = Some(config_path.into());
        self
    }
}

impl ModelLoader for SafeTensorsLoader {
    fn format(&self) -> ModelFormat {
        ModelFormat::SafeTensors
    }

    fn load(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError> {
        let config_path = match &self.config_path {
            Some(explicit) => {
                // Fail hard rather than fall back: an explicit path that does not
                // exist means the caller's assumption is wrong, and guessing a
                // different config could load the wrong architecture.
                if !explicit.is_file() {
                    return Err(LoadError::malformed(
                        ModelFormat::SafeTensors,
                        format!(
                            "explicit config path does not exist: {}",
                            explicit.display()
                        ),
                    ));
                }
                explicit.clone()
            }
            None => config_path_for(path).ok_or_else(|| {
                LoadError::malformed(
                    ModelFormat::SafeTensors,
                    "no config.json next to the checkpoint (looked for config.json and <stem>.config.json)",
                )
            })?,
        };

        let config_bytes = std::fs::read(&config_path)?;
        let config: LlamaConfig = serde_json::from_slice(&config_bytes).map_err(|error| {
            LoadError::malformed(
                ModelFormat::SafeTensors,
                format!("invalid {}: {error}", config_path.display()),
            )
        })?;
        let stored_dtype = detect_dtype(path)?;
        // CPU matmul does not support BF16 (and F16 only on some backends), so the
        // weights are upcast to F32 while loading. This keeps one code path working
        // on every device; a CUDA/Metal build can revisit this.
        let dtype = match (stored_dtype, device) {
            (DType::F32, _) => DType::F32,
            (DType::F64, _) => DType::F32,
            (DType::F16 | DType::BF16, Device::Cpu) => DType::F32,
            (other, _) => other,
        };
        let config = config.into_config(false);

        // SAFETY: the mapping is read-only and the file is not mutated while the
        // model is alive; `memmap2` inherits the usual caveat about concurrent
        // truncation, which the caller controls.
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[path], dtype, device).map_err(|error| {
                LoadError::malformed(ModelFormat::SafeTensors, error.to_string())
            })?
        };
        let model = Llama::load(vb, &config)
            .map_err(|error| LoadError::malformed(ModelFormat::SafeTensors, error.to_string()))?;
        let cache = llama::Cache::new(true, dtype, &config, device)
            .map_err(|error| LoadError::Backend(error.to_string()))?;
        let mut metadata = HashMap::new();
        metadata.insert("hidden_size".to_string(), config.hidden_size.to_string());
        metadata.insert(
            "num_attention_heads".to_string(),
            config.num_attention_heads.to_string(),
        );
        metadata.insert(
            "num_key_value_heads".to_string(),
            config.num_key_value_heads.to_string(),
        );
        metadata.insert(
            "num_hidden_layers".to_string(),
            config.num_hidden_layers.to_string(),
        );
        metadata.insert(
            "intermediate_size".to_string(),
            config.intermediate_size.to_string(),
        );
        metadata.insert("vocab_size".to_string(), config.vocab_size.to_string());
        metadata.insert("rms_norm_eps".to_string(), config.rms_norm_eps.to_string());
        metadata.insert("rope_theta".to_string(), config.rope_theta.to_string());

        let vocab = config.vocab_size;
        Ok(Box::new(SafeTensorsModel {
            model,
            cache,
            config,
            tokenizer: self.tokenizer.clone(),
            metadata,
            vocab,
            device: device.clone(),
            dtype,
            position: 0,
        }))
    }
}

fn config_path_for(path: &Path) -> Option<PathBuf> {
    let sibling = path.with_file_name("config.json");
    if sibling.is_file() {
        return Some(sibling);
    }
    let stem = path.file_stem()?.to_str()?;
    let named = path.with_file_name(format!("{stem}.config.json"));
    if named.is_file() {
        return Some(named);
    }
    None
}

/// Read the dtype of the first tensor from the SafeTensors header.
fn detect_dtype(path: &Path) -> Result<DType, LoadError> {
    let mut file = File::open(path)?;
    let mut length = [0u8; 8];
    file.read_exact(&mut length)?;
    let length = u64::from_le_bytes(length);
    if length == 0 || length > 100 * 1024 * 1024 {
        return Err(LoadError::malformed(
            ModelFormat::SafeTensors,
            format!("implausible header length {length}"),
        ));
    }
    let mut header = vec![0u8; length as usize];
    file.read_exact(&mut header)?;
    let value: serde_json::Value = serde_json::from_slice(&header).map_err(|error| {
        LoadError::malformed(
            ModelFormat::SafeTensors,
            format!("header is not valid JSON: {error}"),
        )
    })?;
    let object = value.as_object().ok_or_else(|| {
        LoadError::malformed(ModelFormat::SafeTensors, "header is not a JSON object")
    })?;
    for (name, tensor) in object {
        if name == "__metadata__" {
            continue;
        }
        let Some(dtype) = tensor.get("dtype").and_then(|value| value.as_str()) else {
            continue;
        };
        return match dtype {
            "F32" => Ok(DType::F32),
            "F16" => Ok(DType::F16),
            "BF16" => Ok(DType::BF16),
            "F64" => Ok(DType::F64),
            other => Err(LoadError::malformed(
                ModelFormat::SafeTensors,
                format!("unsupported tensor dtype {other}"),
            )),
        };
    }
    Err(LoadError::malformed(
        ModelFormat::SafeTensors,
        "header contains no tensors",
    ))
}

struct SafeTensorsModel {
    model: Llama,
    cache: llama::Cache,
    config: llama::Config,
    tokenizer: Option<Arc<dyn Tokenizer>>,
    metadata: HashMap<String, String>,
    vocab: usize,
    device: Device,
    dtype: DType,
    position: usize,
}

impl SafeTensorsModel {
    fn argmax(logits: &Tensor) -> Result<u32, InferenceError> {
        // candle's Llama returns `[batch, vocab]` for the last position.
        Ok(logits.squeeze(0)?.argmax(0)?.to_scalar::<u32>()?)
    }
}

impl LoadedModel for SafeTensorsModel {
    fn forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError> {
        let dims = input_ids.dims().to_vec();
        let (batch, seq) = input_ids
            .dims2()
            .map_err(|_| InferenceError::shape(vec![1, 0], dims.clone()))?;
        if batch != 1 {
            return Err(InferenceError::shape(vec![1, seq], dims));
        }
        let logits = self
            .model
            .forward(input_ids, self.position, &mut self.cache)?;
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
        let _ = self.dtype;
        // candle's `llama::Cache` has no reset method, so a fresh cache is built
        // for every generation to guarantee positions start at zero.
        self.cache = llama::Cache::new(true, self.dtype, &self.config, &self.device)?;
        self.position = 0;

        let prompt = Tensor::from_vec(prompt_ids.to_vec(), (1, prompt_ids.len()), &self.device)?;
        let mut logits = self.model.forward(&prompt, 0, &mut self.cache)?;
        self.position = prompt_ids.len();

        let mut generated = Vec::with_capacity(max_tokens);
        for _ in 0..max_tokens {
            let next = Self::argmax(&logits)?;
            generated.push(next);
            let input = Tensor::from_vec(vec![next], (1, 1), &self.device)?;
            logits = self.model.forward(&input, self.position, &mut self.cache)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use candle_core::Device;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("cogarith_st_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    /// A checkpoint file with a plausible SafeTensors header, enough for
    /// `detect_dtype` to run. The weights are never read because the config
    /// check fails first in the cases under test.
    fn fake_checkpoint(dir: &Path) -> PathBuf {
        let header = br#"{"w":{"dtype":"F32","shape":[1],"data_offsets":[0,4]}}"#;
        let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
        bytes.extend_from_slice(header);
        bytes.extend_from_slice(&[0u8; 4]);
        let path = dir.join("model.safetensors");
        fs::write(&path, &bytes).expect("write checkpoint");
        path
    }

    #[test]
    fn discovery_prefers_plain_config_json() {
        let dir = temp_dir("plain");
        let checkpoint = fake_checkpoint(&dir);
        fs::write(dir.join("config.json"), b"{}").unwrap();
        fs::write(dir.join("model.config.json"), b"{}").unwrap();

        let found = config_path_for(&checkpoint).expect("config discovered");
        assert_eq!(found, dir.join("config.json"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn discovery_falls_back_to_stem_named_config() {
        let dir = temp_dir("stem");
        let checkpoint = fake_checkpoint(&dir);
        fs::write(dir.join("model.config.json"), b"{}").unwrap();

        let found = config_path_for(&checkpoint).expect("stem config discovered");
        assert_eq!(found, dir.join("model.config.json"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn discovery_reports_nothing_when_no_config_is_present() {
        let dir = temp_dir("none");
        let checkpoint = fake_checkpoint(&dir);
        assert!(config_path_for(&checkpoint).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    /// The point of the explicit path: it is authoritative, so a missing file
    /// fails the load instead of silently using whatever sits next to the
    /// checkpoint.
    #[test]
    fn explicit_config_that_is_missing_fails_instead_of_falling_back() {
        let dir = temp_dir("explicit_missing");
        let checkpoint = fake_checkpoint(&dir);
        // A valid-looking sibling exists; it must NOT be used.
        fs::write(dir.join("config.json"), b"{}").unwrap();

        let loader = SafeTensorsLoader::new(None).with_config(dir.join("does-not-exist.json"));
        let error = loader
            .load(&checkpoint, &Device::Cpu)
            .err()
            .expect("load must fail");
        let text = error.to_string();
        assert!(
            text.contains("explicit config path does not exist"),
            "unexpected error: {text}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// An explicit path that exists is used even when a sibling config is also
    /// present, and its contents decide the architecture.
    #[test]
    fn explicit_config_wins_over_discovered_sibling() {
        let dir = temp_dir("explicit_wins");
        let checkpoint = fake_checkpoint(&dir);
        // Sibling is invalid JSON; the explicit file is valid JSON but not a
        // Llama config, so the error must mention the explicit path.
        fs::write(dir.join("config.json"), b"not json at all").unwrap();
        let explicit = dir.join("chosen.json");
        fs::write(&explicit, b"{\"hidden_size\": 8}").unwrap();

        let loader = SafeTensorsLoader::new(None).with_config(&explicit);
        let error = loader
            .load(&checkpoint, &Device::Cpu)
            .err()
            .expect("load must fail on incomplete config");
        let text = error.to_string();
        assert!(
            text.contains("chosen.json"),
            "error should name the explicit config, got: {text}"
        );
        assert!(
            !text.contains("not json at all"),
            "sibling config must not be read"
        );
        let _ = fs::remove_dir_all(dir);
    }
}
