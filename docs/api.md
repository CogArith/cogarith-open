# API

Structured reference for the public surface of `cogarith-open`. All items are re-exported from the crate root (`lib.rs`). Signatures are copied from source.

Column meanings: **Feature** = the Cargo feature required for the item to exist (`always` = no feature gate); **Returns / Errors** = success value and error type.

## Functions

| Symbol | Signature | Feature | Returns / Errors |
|---|---|---|---|
| `detect_format` | `pub fn detect_format(path: impl AsRef<Path>) -> Result<ModelFormat, LoadError>` | always | `Ok(ModelFormat)`; `Err(LoadError)` — `Io`, `MalformedFile` (extension claims a format but magic missing), `UnknownFormat` |

## Types

| Symbol | Signature | Feature | Returns / Errors |
|---|---|---|---|
| `ModelFormat` | `pub enum ModelFormat { Cogarith, Gguf, SafeTensors }` (`#[non_exhaustive]`) | always | `name(self) -> &'static str`; `from_name(name: &str) -> Option<Self>`; implements `Display` |
| `LoadError` | `pub enum LoadError { UnknownFormat { path }, FormatNotSupported { format }, MalformedFile { format, reason }, Io(std::io::Error), AdapterError(String), Backend(String) }` | always | built via `LoadError::malformed`, `LoadError::adapter`, `LoadError::backend`; `From<candle_core::Error>` |
| `InferenceError` | `pub enum InferenceError { ShapeMismatch { expected, actual }, BackendError(String), OutOfMemory, TokenizerUnavailable, InvalidToken { id, vocab } }` | always | built via `InferenceError::shape`; `From<candle_core::Error>` |
| `Loader` | `pub struct Loader` (opaque) | always | see methods below |
| `LoaderBuilder` | `pub struct LoaderBuilder` (opaque) | always | see methods below |
| `HuggingFaceTokenizer` | `pub struct HuggingFaceTokenizer` | `tokenizer` | `from_file(path: impl AsRef<Path>) -> Result<Self, LoadError>`; implements `Tokenizer` |
| `PermissionRequest` | `pub struct PermissionRequest { tool_name: String, args: serde_json::Value, risk_level: RiskLevel }` | always | `new(tool_name, args, risk_level)`; args are pass-through only |
| `PermissionDecision` | `pub struct PermissionDecision { action: Action, reason_code: ReasonCode, message: String }` | always | `from_reason`, `with_message`, `allow`, `is_consistent` |
| `Action` | `pub enum Action { Allow, Confirm, Deny }` | always | `as_str(self) -> &'static str` |
| `ReasonCode` | `pub enum ReasonCode { Allowed, MissingScope, HighRiskRequiresConfirm, PolicyDenied, UnknownTool }` — **closed, v1 frozen** | always | `as_str`, `action`, `default_message`; adding a variant bumps `CONTRACT_VERSION` |
| `RiskLevel` | `pub enum RiskLevel { Low, Medium, High }` | always | `as_str(self) -> &'static str` |
| `CONTRACT_VERSION` | `pub const CONTRACT_VERSION: u32 = 1` | always | version of the closed reason-code contract |

## Traits

| Symbol | Signature | Feature | Returns / Errors |
|---|---|---|---|
| `ModelLoader` | `pub trait ModelLoader: Send + Sync` | always | `format(&self) -> ModelFormat`; `load(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError>` |
| `LoadedModel` | `pub trait LoadedModel: Send` | always | `forward(&mut self, input_ids: &Tensor) -> Result<Tensor, InferenceError>`; `generate_tokens(&mut self, prompt_ids: &[u32], max_tokens: usize) -> Result<Vec<u32>, InferenceError>`; `vocab_size(&self) -> usize`; `metadata(&self) -> &HashMap<String, String>`; `tokenizer(&self) -> Option<Arc<dyn Tokenizer>>` (default `None`); `generate(&mut self, prompt: &str, max_tokens: usize) -> Result<String, InferenceError>` (default; needs a tokenizer, else `TokenizerUnavailable`) |
| `CogarithAdapter` | `pub trait CogarithAdapter: Send + Sync` | always (`load_var_builder` → `inspection`) | `load_model(&self, path: &Path, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError>` (**required**); `probe(&self, path: &Path) -> bool` (default `false`, fail-closed); `load_var_builder(&self, path: &Path, device: &Device) -> Result<Box<dyn VarBuilderLike>, LoadError>` (`inspection` only; default `FormatNotSupported`) |
| `VarBuilderLike` | `pub trait VarBuilderLike: Send + Sync` | `inspection` | `get(&self, name: &str, shape: &[usize]) -> Result<Tensor, LoadError>`; `metadata(&self) -> &HashMap<String, String>` |
| `Tokenizer` | `pub trait Tokenizer: Send + Sync` | always | `encode(&self, text: &str) -> Result<Vec<u32>, InferenceError>`; `decode(&self, ids: &[u32]) -> Result<String, InferenceError>` |

## Methods

| Symbol | Signature | Feature | Returns / Errors |
|---|---|---|---|
| `Loader::detect` | `pub fn detect(&self, path: impl AsRef<Path>) -> Result<ModelFormat, LoadError>` | always | `Ok(ModelFormat)`; may consult the adapter's `probe` for unknown extensions |
| `Loader::load` | `pub fn load(&self, path: impl AsRef<Path>, device: &Device) -> Result<Box<dyn LoadedModel>, LoadError>` | always | `Ok(Box<dyn LoadedModel>)`; dispatches by detected format |
| `Loader::has_cogarith_adapter` | `pub fn has_cogarith_adapter(&self) -> bool` | always | whether an adapter was injected |
| `LoaderBuilder::new` | `pub fn new() -> Self` | always | empty builder |
| `LoaderBuilder::with_cogarith_adapter` | `pub fn with_cogarith_adapter(self, adapter: Box<dyn CogarithAdapter>) -> Self` | always | registers the `.cogarith` adapter |
| `LoaderBuilder::with_tokenizer` | `pub fn with_tokenizer(self, tokenizer: Arc<dyn Tokenizer>) -> Self` | always | attaches a tokenizer, enabling `LoadedModel::generate` |
| `LoaderBuilder::with_safetensors_config` | `pub fn with_safetensors_config(self, config_path: impl Into<PathBuf>) -> Self` | always (effective with `safetensors`) | sets an authoritative `config.json` for the SafeTensors backend; discovery is skipped and a missing file fails the load |
| `LoaderBuilder::build` | `pub fn build(self) -> Loader` | always | finished `Loader` |

## Re-exports

| Symbol | Signature | Feature | Returns / Errors |
|---|---|---|---|
| `DType` | `pub use candle_core::DType` | always | candle scalar dtype enum |
| `Device` | `pub use candle_core::Device` | always | candle device (`Device::Cpu`, …) |
| `Tensor` | `pub use candle_core::Tensor` | always | candle tensor handle |

## Published contracts

- [Tool catalog (`TOOL_CATALOG.generated.json`)](TOOL_CATALOG.generated.json) — authoritative tool list generated from the `Tool` enum; 26 tools (24 primitives + 1 meta + 1 dynamic). Do not hand-write tool counts.
- [Permission contract v1](PERMISSION_CONTRACT.md) — public request/decision shapes and the closed reason-code vocabulary; the judgement algorithm stays private.

## Notes

- `forward` contract: input `[batch, seq]`, output `[batch, vocab]` for the last position only — matching candle's Llama implementations; `generate_tokens` assumes the same shape.
- SafeTensors config resolution: an explicit `with_safetensors_config` path is authoritative; without one the backend looks for `<dir>/config.json`, then `<stem>.config.json`. An explicit path that does not exist is a `MalformedFile` error — it never falls back to a discovered file.
- Adapter and backend error text is opaque by contract: short category codes built with `LoadError::adapter` / `LoadError::backend`, never tensor names, layout indices or structural terms.
- See [capabilities.md](capabilities.md) for what the crate intentionally does **not** do, and [faq.md](faq.md) for common questions.
- Permission contract: [PERMISSION_CONTRACT.md](PERMISSION_CONTRACT.md) — public input/output shapes and the closed, version-locked reason-code vocabulary. The judgement algorithm stays private.
