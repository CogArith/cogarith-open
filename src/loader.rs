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
/// The adapter maps whatever internal layout it uses to a flat name→tensor
/// table. Callers only ever see tensors and free-form metadata; the container's
/// own bookkeeping (block layout, indices, roles) stays inside the adapter and
/// is never part of this surface.
///
/// Only available with the `inspection` feature.
#[cfg(feature = "inspection")]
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

    /// Report whether `path` is a container this adapter understands.
    ///
    /// # 为什么它存在
    ///
    /// 正常情况下容器看扩展名就够了。但用户会把文件改名（`model.bin`、
    /// `weights.dat`）。没有这个方法时，本 crate 只能因为“扩展名不对”而拒绝，
    /// 根本不给 adapter 看一眼——那就是漏判。
    ///
    /// # 实现要求（强制）
    ///
    /// - **只读文件头部的一小段前缀**，不读全文件；它会在每次加载未知扩展名
    ///   文件时被调用，O(n) 读会变成性能问题。
    /// - **由实现方自行完整校验**：是否属于本容器由 adapter 内部规则判定，
    ///   本 crate 不假定校验由几项、哪几项组成。只比文件开头几个字节等于把
    ///   误判从本 crate 转移到 adapter，没解决问题。
    /// - **返回 `bool` 而不报错**：`false` 是“不是我的格式”，不是“文件损坏”。
    /// - **不回填任何字节**：本 crate 只看到 `true`/`false`，拿不到魔数、header 或任何
    ///   内容；调用方也不得把 probe 读到的字节写进日志。
    ///
    /// # 默认实现的后果（必读）
    ///
    /// 默认返回 `false`。这是 fail-closed，但代价是**静默的**：
    ///
    /// ```text
    /// 不实现 probe
    ///   ⇒ 改名的容器文件认不出（只能靠 .cogarith 扩展名）
    ///   ⇒ 用户改名后得到 LoadError::UnknownFormat
    ///   ⇒ 用户以为“开源层不支持这个格式”，而实际是 adapter 没实现 probe
    /// ```
    ///
    /// 所以：**如果你的 adapter 应该能认出改名文件，就必须实现它**。
    /// 如果你只支持 `.cogarith` 扩展名，显式写 `fn probe(..) -> bool { false }`
    /// 比依靠默认实现更好——那是一个**有意识的选择**，而不是遗忘。
    ///
    /// 注意：Rust 没有反射，本 crate **无法检测** probe 是否被覆写，
    /// 因此无法在编译期或运行期强制。只能靠文档与接入日志。
    fn probe(&self, path: &Path) -> bool {
        let _ = path;
        false
    }

    /// Optional tensor-level view, for tooling and inspection.
    ///
    /// Only available with the `inspection` feature. The default implementation
    /// reports the format as unsupported, so an adapter only has to implement
    /// [`CogarithAdapter::load_model`].
    #[cfg(feature = "inspection")]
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
    /// Explicit `config.json` for the SafeTensors backend.
    safetensors_config: Option<std::path::PathBuf>,
}

impl LoaderBuilder {
    /// Create an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register the adapter used for `.cogarith` artifacts.
    ///
    /// 注册时会打一条 `debug` 提示，因为本 crate **无法检测** `probe` 是否被覆写（Rust 无反射）。
    /// 提示内容是接入契约的提醒，不是警告：它不判断对错，只把“默认行为是什么”放到可发现的地方。
    ///
    /// 为什么不做“条件性提示”：要判断“probe 是否被覆写”就得要求实现者额外声明一个
    /// 标记方法，而那个标记本身也会被忘记——多一层失效点，不如统一提醒。
    pub fn with_cogarith_adapter(mut self, adapter: Box<dyn CogarithAdapter>) -> Self {
        log::debug!(
            "cogarith-open: adapter registered. `CogarithAdapter::probe` defaults to \
             `false`, so renamed container files (e.g. `model.bin`) will NOT be recognised. \
             Implement `probe` if your adapter should accept them, or write \
             `fn probe(..) -> bool {{ false }}` explicitly to record the choice."
        );
        self.cogarith_adapter = Some(adapter);
        self
    }

    /// Attach a tokenizer, enabling [`LoadedModel::generate`].
    pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self {
        self.tokenizer = Some(tokenizer);
        self
    }

    /// Point the SafeTensors backend at a specific `config.json`.
    ///
    /// Without this, the backend looks for `config.json` beside the checkpoint
    /// and then for `<stem>.config.json`. Discovery is a convenience; when the
    /// caller knows the right file, passing it here is authoritative. A path
    /// that does not exist fails the load — it never falls back to a discovered
    /// file, because silently loading the wrong architecture is worse than an
    /// error.
    pub fn with_safetensors_config(mut self, config_path: impl Into<std::path::PathBuf>) -> Self {
        self.safetensors_config = Some(config_path.into());
        self
    }

    /// Finish the builder.
    pub fn build(self) -> Loader {
        Loader {
            cogarith_adapter: self.cogarith_adapter,
            tokenizer: self.tokenizer,
            safetensors_config: self.safetensors_config,
        }
    }
}

impl std::fmt::Debug for LoaderBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LoaderBuilder")
            .field("has_cogarith_adapter", &self.cogarith_adapter.is_some())
            .field("has_tokenizer", &self.tokenizer.is_some())
            .field(
                "safetensors_config",
                &self
                    .safetensors_config
                    .as_ref()
                    .map(|p| p.display().to_string()),
            )
            .finish()
    }
}

/// Dispatches to the loader that matches the detected format.
pub struct Loader {
    cogarith_adapter: Option<Box<dyn CogarithAdapter>>,
    #[cfg_attr(not(any(feature = "gguf", feature = "safetensors")), allow(dead_code))]
    tokenizer: Option<Arc<dyn Tokenizer>>,
    #[cfg_attr(not(feature = "safetensors"), allow(dead_code))]
    safetensors_config: Option<std::path::PathBuf>,
}

impl Loader {
    /// Detect the format of `path` without loading it.
    ///
    /// 与自由函数 [`detect_format`] 的区别：这里**会用已注册的 adapter 做 probe**，
    /// 所以改名的私有容器也能被认出来。
    pub fn detect(&self, path: impl AsRef<Path>) -> Result<ModelFormat, LoadError> {
        self.resolve_format(path.as_ref())
    }

    /// 先按扩展名/魔数判定；判不出时才请 adapter 做 probe。
    ///
    /// # 三条边界
    ///
    /// 1. 只在 `UnknownFormat` 时才 probe——扩展名已经明确的文件不产生额外 IO。
    /// 2. 没有 adapter 就不 probe——没有私有层时“私有格式”本来就不该认。
    /// 3. probe 返回 `false` 时**保留原错误**（`UnknownFormat`，带路径），而不是换成
    ///    `FormatNotSupported`——后者会让用户以为“格式对但没装 adapter”。
    fn resolve_format(&self, path: &Path) -> Result<ModelFormat, LoadError> {
        match detect_format(path) {
            Ok(format) => Ok(format),
            Err(LoadError::UnknownFormat { path: original }) => {
                match self.cogarith_adapter.as_ref() {
                    Some(adapter) if adapter.probe(path) => Ok(ModelFormat::Cogarith),
                    _ => Err(LoadError::UnknownFormat { path: original }),
                }
            }
            Err(other) => Err(other),
        }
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
        let format = self.resolve_format(path)?;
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
        let mut loader =
            crate::backend::safetensors::SafeTensorsLoader::new(self.tokenizer.clone());
        if let Some(config) = &self.safetensors_config {
            loader = loader.with_config(config.clone());
        }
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
        probed: std::sync::atomic::AtomicUsize,
        /// probe 的返回值。
        probe_result: bool,
    }

    impl StubAdapter {
        fn new(probe_result: bool) -> Self {
            Self {
                called: std::sync::atomic::AtomicUsize::new(0),
                probed: std::sync::atomic::AtomicUsize::new(0),
                probe_result,
            }
        }

        fn probes(&self) -> usize {
            self.probed.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl CogarithAdapter for StubAdapter {
        fn probe(&self, _path: &Path) -> bool {
            self.probed
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.probe_result
        }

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
        let path = temp_file("no-adapter.cogarith", b"synthetic container bytes");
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
        let path = temp_file("with-adapter.cogarith", b"synthetic container bytes");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter::new(false)))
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
        let path = temp_file("no-tokenizer.cogarith", b"synthetic container bytes");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter::new(false)))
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

    // ---- probe：改名文件也能被认出，且本 crate 不接触魔数 ----

    /// 改名的私有容器（无 `.cogarith` 扩展名）能通过 probe 被认出。
    #[test]
    fn renamed_container_is_recognised_through_probe() {
        let path = temp_file("model.bin", b"whatever the private layer wants");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter::new(true)))
            .build();

        assert_eq!(loader.detect(&path).unwrap(), ModelFormat::Cogarith);
        let model = loader.load(&path, &Device::Cpu).unwrap();
        assert_eq!(model.vocab_size(), 32);
        let _ = std::fs::remove_file(path);
    }

    /// probe 返回 false 时，保留 **UnknownFormat**（带路径），
    /// 而不是换成 FormatNotSupported——后者会让用户以为“格式对但没装 adapter”。
    #[test]
    fn unknown_file_keeps_unknown_format_error() {
        let path = temp_file("random.bin", b"not a container at all");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(StubAdapter::new(false)))
            .build();

        match loader.detect(&path) {
            Err(LoadError::UnknownFormat { path: reported }) => {
                assert_eq!(reported, path, "错误里必须带回原路径");
            }
            other => panic!("expected UnknownFormat, got {other:?}"),
        }
        let _ = std::fs::remove_file(path);
    }

    /// 没有 adapter 时不 probe——没有私有层，“私有格式”本来就不该认。
    #[test]
    fn no_adapter_means_unknown_extension_stays_unknown() {
        let path = temp_file("lonely.bin", b"contents irrelevant");
        let loader = LoaderBuilder::new().build();
        assert!(!loader.has_cogarith_adapter());
        assert!(matches!(
            loader.detect(&path),
            Err(LoadError::UnknownFormat { .. })
        ));
        let _ = std::fs::remove_file(path);
    }

    /// 扩展名已经明确时**不调 probe**——不产生额外 IO。
    #[test]
    fn known_extension_does_not_trigger_probe() {
        let path = temp_file("direct.cogarith", b"contents irrelevant");
        let adapter = std::sync::Arc::new(StubAdapter::new(true));

        // 用 Arc 持有一份以便事后读计数；这里用另一个轻量方式。
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(ProbeCounter(adapter.clone())))
            .build();

        assert_eq!(loader.detect(&path).unwrap(), ModelFormat::Cogarith);
        assert_eq!(adapter.probes(), 0, "扩展名明确时不应 probe");
        let _ = std::fs::remove_file(path);
    }

    /// 计数用的包装：转发到 Arc<StubAdapter>，便于测试读取计数。
    struct ProbeCounter(std::sync::Arc<StubAdapter>);

    impl CogarithAdapter for ProbeCounter {
        fn probe(&self, path: &Path) -> bool {
            self.0.probe(path)
        }

        fn load_model(
            &self,
            path: &Path,
            device: &Device,
        ) -> Result<Box<dyn LoadedModel>, LoadError> {
            self.0.load_model(path, device)
        }
    }

    /// 默认 `probe` 实现返回 false（fail-closed）：
    /// 不实现 probe 的 adapter 不会因为“不知道”而被当成命中。
    #[test]
    fn default_probe_is_fail_closed() {
        struct NoProbeAdapter;
        impl CogarithAdapter for NoProbeAdapter {
            fn load_model(
                &self,
                _path: &Path,
                _device: &Device,
            ) -> Result<Box<dyn LoadedModel>, LoadError> {
                Ok(Box::new(StubModel {
                    vocab: 8,
                    metadata: HashMap::new(),
                }))
            }
        }

        let path = temp_file("unknown-ext.dat", b"contents irrelevant");
        let loader = LoaderBuilder::new()
            .with_cogarith_adapter(Box::new(NoProbeAdapter))
            .build();

        assert!(
            matches!(loader.detect(&path), Err(LoadError::UnknownFormat { .. })),
            "默认 probe 必须返回 false，否则任意未知文件都会被当成容器"
        );
        let _ = std::fs::remove_file(path);
    }
}
