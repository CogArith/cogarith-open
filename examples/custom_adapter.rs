//! Inject a custom adapter, including one that serves tensors from memory.
//!
//! This example never touches a real container: it shows the two extension
//! points (`CogarithAdapter::load_model` and `load_var_builder`) and how an
//! application wires them into [`LoaderBuilder`].

use std::{collections::HashMap, path::Path};

use candle_core::{Device, Tensor};
use cogarith_open::{
    CogarithAdapter, InferenceError, LoadError, LoadedModel, LoaderBuilder, VarBuilderLike,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let loader = LoaderBuilder::new()
        .with_cogarith_adapter(Box::new(InMemoryAdapter::new(128)))
        .build();
    println!("adapter registered: {}", loader.has_cogarith_adapter());

    // `detect` still reads the real file header; the adapter is only consulted
    // once the format has been recognised.
    let path = Path::new("example.cogarith");
    if path.exists() {
        let mut model = loader.load(path, &Device::Cpu)?;
        let logits = model.forward(&Tensor::zeros(
            (1, 4),
            candle_core::DType::U32,
            &Device::Cpu,
        )?)?;
        println!("logits: {:?}", logits.dims());
    } else {
        println!(
            "{} does not exist; the adapter below is ready but unused",
            path.display()
        );
    }
    Ok(())
}

/// Serves a deterministic zero model, for wiring tests.
struct InMemoryAdapter {
    vocab: usize,
}

impl InMemoryAdapter {
    fn new(vocab: usize) -> Self {
        Self { vocab }
    }
}

impl CogarithAdapter for InMemoryAdapter {
    fn load_model(&self, _path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError> {
        Ok(Box::new(ZeroModel {
            vocab: self.vocab,
            device: device.clone(),
        }))
    }

    fn load_var_builder(
        &self,
        _path: &Path,
        device: &Device,
    ) -> Result<Box<dyn VarBuilderLike>, LoadError> {
        Ok(Box::new(ZeroTensors {
            device: device.clone(),
        }))
    }
}

struct ZeroModel {
    vocab: usize,
    device: Device,
}

impl LoadedModel for ZeroModel {
    fn forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError> {
        let (batch, _seq) = input_ids
            .dims2()
            .map_err(|_| InferenceError::shape(vec![1, 1], input_ids.dims().to_vec()))?;
        Tensor::zeros((batch, self.vocab), candle_core::DType::F32, &self.device)
            .map_err(InferenceError::from)
    }

    fn generate_tokens(
        &mut self,
        prompt_ids: &[u32],
        max_tokens: usize,
    ) -> Result<Vec<u32>, InferenceError> {
        Ok(vec![prompt_ids.first().copied().unwrap_or(0); max_tokens])
    }

    fn vocab_size(&self) -> usize {
        self.vocab
    }

    fn metadata(&self) -> &HashMap<String, String> {
        static EMPTY: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
        EMPTY.get_or_init(HashMap::new)
    }
}

struct ZeroTensors {
    device: Device,
}

impl VarBuilderLike for ZeroTensors {
    fn get(&self, _name: &str, shape: &[usize]) -> Result<Tensor, LoadError> {
        Tensor::zeros(shape, candle_core::DType::F32, &self.device).map_err(LoadError::from)
    }

    fn metadata(&self) -> &HashMap<String, String> {
        static EMPTY: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
        EMPTY.get_or_init(HashMap::new)
    }
}
