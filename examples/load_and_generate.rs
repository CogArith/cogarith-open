//! Load one artifact and generate a few tokens.
//!
//! ```text
//! cargo run --example load_and_generate -- --format gguf model.gguf --tokenizer tokenizer.json
//! cargo run --example load_and_generate -- --format safetensors model.safetensors --tokenizer tokenizer.json
//! cargo run --example load_and_generate -- --format cogarith model.cogarith --adapter
//! ```
//!
//! `--adapter` is a placeholder: it installs a stub adapter so the dispatch path
//! can be exercised without the private parser. A real application injects its
//! own adapter here.

use std::{collections::HashMap, path::PathBuf, process::ExitCode, sync::Arc};

use candle_core::{Device, Tensor};
use cogarith_open::{
    CogarithAdapter, InferenceError, LoadError, LoadedModel, LoaderBuilder, ModelFormat, Tokenizer,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut format: Option<String> = None;
    let mut path: Option<PathBuf> = None;
    let mut tokenizer_path: Option<PathBuf> = None;
    let mut adapter = false;
    let mut max_tokens = 10usize;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--format" => format = args.next(),
            "--tokenizer" => tokenizer_path = args.next().map(PathBuf::from),
            "--max-tokens" => {
                max_tokens = args.next().ok_or("--max-tokens needs a value")?.parse()?
            }
            "--adapter" => adapter = true,
            "--help" | "-h" => {
                println!(
                    "usage: load_and_generate --format <cogarith|gguf|safetensors> <model> \
                     [--tokenizer <tokenizer.json>] [--max-tokens N] [--adapter]"
                );
                return Ok(());
            }
            other => path = Some(PathBuf::from(other)),
        }
    }

    let path = path.ok_or("missing model path")?;
    let format = format.ok_or("missing --format")?;
    let expected = ModelFormat::from_name(&format)
        .ok_or_else(|| format!("unknown --format {format:?}; use cogarith, gguf or safetensors"))?;

    let mut builder = LoaderBuilder::new();
    if let Some(tokenizer_path) = tokenizer_path {
        builder = builder.with_tokenizer(Arc::new(HuggingFace::from_file(tokenizer_path)?));
    }
    if adapter {
        builder = builder.with_cogarith_adapter(Box::new(StubAdapter));
    }
    let loader = builder.build();

    let device = Device::Cpu;
    let detected = loader.detect(&path)?;
    println!("detected format: {detected}");
    if detected != expected {
        return Err(format!("--format says {expected} but the file is {detected}").into());
    }

    let mut model = loader.load(&path, &device)?;
    println!("vocab size: {}", model.vocab_size());
    for key in ["hidden_size", "num_attention_heads", "num_hidden_layers"] {
        if let Some(value) = model.metadata().get(key) {
            println!("{key}: {value}");
        }
    }

    if model.tokenizer().is_some() {
        let text = model.generate("Hello", max_tokens)?;
        println!("generated: {text}");
    } else {
        let ids = model.generate_tokens(&[1], max_tokens)?;
        println!("generated token ids: {ids:?}");
        let logits = model.forward(&Tensor::from_vec(vec![1u32], (1, 1), &device)?)?;
        println!("logits shape: {:?}", logits.dims());
    }
    Ok(())
}

struct HuggingFace(tokenizers::Tokenizer);

impl HuggingFace {
    fn from_file(path: PathBuf) -> Result<Self, LoadError> {
        tokenizers::Tokenizer::from_file(&path)
            .map(Self)
            .map_err(|error| {
                LoadError::Backend(format!("failed to read {}: {error}", path.display()))
            })
    }
}

impl Tokenizer for HuggingFace {
    fn encode(&self, text: &str) -> Result<Vec<u32>, InferenceError> {
        self.0
            .encode(text, true)
            .map(|encoding| encoding.get_ids().to_vec())
            .map_err(|error| InferenceError::BackendError(error.to_string()))
    }

    fn decode(&self, ids: &[u32]) -> Result<String, InferenceError> {
        self.0
            .decode(ids, true)
            .map_err(|error| InferenceError::BackendError(error.to_string()))
    }
}

/// Demonstrates the dispatch path only; it never reads a real container.
struct StubAdapter;

impl CogarithAdapter for StubAdapter {
    fn load_model(
        &self,
        _path: &std::path::Path,
        _device: &Device,
    ) -> Result<Box<dyn LoadedModel>, LoadError> {
        Err(LoadError::AdapterError(
            "stub adapter: replace with the private container adapter".into(),
        ))
    }
}

/// Keeps the example honest about `LoadedModel` being object safe.
#[allow(dead_code)]
fn _assert_object_safe(model: &mut dyn LoadedModel) -> &HashMap<String, String> {
    model.metadata()
}
