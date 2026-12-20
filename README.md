# cogarith-open

> **定位 / Positioning**：COGARITH 是**生态入口**——专家集群、技能市场、权重库都在这个接入层之后，而不只是一个模型加载器。开源层负责**极致接入**（格式识别、加载、工具 schema、权限契约、成本记账）；**核心计算与调度在 NDA SDK**（私有 `cogarith-core`）。这是有意设计的边界，不是缺失功能。
>
> **Positioning (EN)**: COGARITH is an **ecosystem entry point** — expert clusters, skill market and weight library sit behind this layer — not merely a model loader. The open-source layer owns **maximal integration** (format detection, loading, tool schema, permission contract, cost accounting); the **compute and scheduling core lives in the NDA SDK** (private `cogarith-core`). This is a deliberate boundary, not a missing feature.

> **公开契约 / Published contracts**（接入前请先读这两份）：
> - [Tool catalog · 26 tools (generated)](docs/TOOL_CATALOG.generated.json) — 工具权威清单，由 `Tool` 枚举自动生成；数字以该文件为准，禁止手写。
> - [Permission contract v1](docs/PERMISSION_CONTRACT.md) — 请求/判定形状 + 封闭原因码；判定算法留在私有侧。

> **安全与合规 / Security & Compliance**：
> - **免责摘要（中）**：COGARITH 是中立技术提供者，是"铁锹"不是"矿主"；不提供、不代理任何第三方 API Key，不组织蒸馏，用户行为与数据留在自己的私有空间，后果自负。
> - **Disclaimer (EN)**: COGARITH is a neutral technology provider — a "shovel", not a "mine owner"; it provides and proxies no third-party API key, orchestrates no distillation, and leaves user actions and data in the user's own private space, with consequences borne by the user.
> - [Security guardrail (bilingual)](docs/SECURITY_GUARDRAIL.md) — 工具中立性、四重免责与威胁模型。
> - [Application standard v2.0 (bilingual)](docs/APPLICATION_STANDARD.md) — 准入标准、运行时授权、审计、数据治理与红队要求。

> **TL;DR** — A public Apache-2.0 loading layer that gives one interface to detect and load GGUF, SafeTensors and `.cogarith` artifacts and dispatch them to backends. Use it when you need a small, auditable loading surface; it never sees the private container's bytes, because format detection for that container is delegated to an injected adapter whose `probe` returns only `bool`. It is not a sandbox, not a trust or signature layer, and not independently audited.

Unified loading interface for three local model containers:

| Format | Backend | Notes |
|---|---|---|
| GGUF | candle (`quantized_llama`) | native reader; Q4_K_M / Q8_0 supported |
| SafeTensors | candle (`llama`) | sibling `config.json`, or an explicit one via `with_safetensors_config` |
| `.cogarith` | injected adapter | parser is **not** part of this crate |

The crate is deliberately small: it defines traits, format detection and the two
native backends. The `.cogarith` container is handled by an application-supplied
[`CogarithAdapter`], so this crate never depends on the private parser.

## 开源边界声明

`cogarith-open` 是 COGARITH 的公开加载层，只负责"识别容器格式、调用后端、返回可执行模型"这三件事。边界如下：

1. **`.cogarith` 解析器不在本仓库。** 本 crate **不知道私有容器的魔数**（连常量都没有），只看扩展名把 `.cogarith` 交给调用方注入的 `CogarithAdapter`；未注册 adapter 时返回 `LoadError::FormatNotSupported`，不 panic。**改名的容器**（如 `model.bin`）由 adapter 的 `probe()` 认出：probe 只返回 `bool`，本 crate 拿不到任何字节。
2. **不包含私有算法。** 量化细节、权重布局、签名与信任策略、模型清单校验等均属于私有层，本 crate 不读取、不校验、不推断。
3. **只做格式校验，不做沙箱。** `detect_format` 最多读取 8 字节；两个原生后端把解析工作交给 candle。对恶意构造的输入，本 crate 提供的是格式层面的错误返回，而不是进程级隔离。不可信文件应在外部沙箱中处理。
4. **无网络、无遥测。** 本 crate 不下载模型、不访问网络、不上报任何数据。
5. **许可证为 Apache-2.0。** 见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)。

## 省 token 的本地优先路线——不在本 crate 内

COGARITH 平台（私有运行时 `cogarith-core` / `cogarith-app`）解决的核心问题是 **local-first routing + token saving**：端侧小模型能做的就在本地做完，只有本地做不了的复杂任务才回退云端大模型。这一段是**生态上下文**，不是 `cogarith-open` 的功能——本 crate 只做格式识别与加载分派，不做路由、不做压缩、不记账。

私有运行时里已验证存在的机制（代码依据，`cogarith-app`）：

- **本地优先路由**：`model_routing.rs` 有 `RoutingMode::{Smart, Manual, CostSaver}`；按任务复杂度决定走本地还是云端，本地模型未就绪时不选本地；云端兜底前先跑本地，超时可配置，默认 1s（`hybrid_inference.rs`）。
- **上下文压缩 / 精简**：`chat.rs` 有 `context_compression` 与上下文窗口；`model_agent.rs` 的 `trim_history` 按 64 条消息 + 3 MiB 预算丢弃最旧的非系统消息；发送云端前只发压缩后的最小上下文。
- **省 token 记账**：`savings.rs` 记录三类事件——`LOCAL_INTERCEPT`（本地直接处理，未发云端的估算 token 数）、`CONTEXT_COMPRESS`（发云前压缩，原始大小 vs 实际发送）、`CACHE_REUSE`（命中历史摘要缓存，不重发）。
- **披露策略**：`request_router.rs` 有 `DisclosurePolicy::{LocalOnly, RemoteMinimal}`；远端调用不得携带工作区路径。
- **成本可算**：`cost.rs` 用内嵌 `cost_prices.json`（来源为 DeepSeek 官方定价页）按 `prompt/1e6*in + completion/1e6*out` 估算；查不到价就标 `price_unknown`，不猜价。

分工与定价策略（同样属于平台侧，不是本 crate 的 API）：0.6B / 1B 免费，2B 0.05×、4B 0.08×、9B 0.1×，随官方报价同步——倍率表与现状（含 MiniCPM5-2B 审计 NO-GO、9B 基座存在）见 [docs/MODEL_TIER_PRICING.md](docs/MODEL_TIER_PRICING.md)。本文档只说明"平台有这套路线"，不把平台能力写成本 crate 的能力。

## 开发者搜索关键词（本 crate 已真实具备的能力）

下表是 `cogarith-open` 已实现、且是开发者常搜的痛点，便于检索到位：

| 开发者痛点 / 搜索词 | 本 crate 已解决的事实 |
|---|---|
| unified model loader, multi-format model loading | 一个接口覆盖 GGUF / SafeTensors / `.cogarith`；`detect_format` + `Loader::load` 分派 |
| fail-closed, no silent fallback, format detection error | 未识别返回 `UnknownFormat`；扩展名与内容不符返回 `MalformedFile`；不猜、不回退、不 panic |
| private format boundary, adapter injection, zero knowledge | 开源层零魔数、零解析器；注入 `CogarithAdapter`，`probe` 只回 `bool` |
| pinned dependency, reproducible build, offline build | candle 三个 crate 精确锁定 `=0.11.0`；加载期无网络 |
| no telemetry, air-gapped, dependency isolation | 无网络、无遥测；CI 做术语泄漏扫描与依赖隔离 |
| opaque error, error handling, structured errors | `LoadError` / `InferenceError` 结构化错误码；adapter/backend 错误文本按契约不透明 |
| optional feature, feature-gated inspection, dead-code elimination | `inspection` 默认关闭；`default-features = false` 得到只做格式探测的精简构建 |

> 注意：本 crate **不**包含本地路由、上下文压缩、成本记账、模型定价。这些在私有运行时里；任何把本 crate 说成"省 token 框架"的说法都不准确。

## 公开 API 概览

完整的符号、签名、feature 与返回/错误见 [docs/api.md](docs/api.md)。简述如下：

- `detect_format(path)` / `ModelFormat`：读魔数或扩展名，判定 `Cogarith` / `Gguf` / `SafeTensors`。
- `LoaderBuilder` / `Loader`：组装并运行加载器——`detect()`、`load()`，按格式分派到后端。
- `ModelLoader` / `LoadedModel`：单一格式的加载器 trait，以及可执行模型（`forward`、`generate_tokens`、`generate`、`vocab_size`、`metadata`、`tokenizer`）。
- `CogarithAdapter`：`.cogarith` 的注入点——`load_model` 必须实现，`probe` 有默认实现（默认 `false`，fail-closed）。`load_var_builder` 仅在 `inspection` feature 下存在。
- `VarBuilderLike`：面向工具/巡检的只读张量视图，仅在 `inspection` feature 下存在。
- `Tokenizer` / `HuggingFaceTokenizer`：文本与 token id 互转；HuggingFace 实现由 `tokenizer` feature 提供。
- `LoadError` / `InferenceError`：结构化错误。
- `PermissionRequest` / `PermissionDecision` / `ReasonCode`：公开权限契约——只定义输入/输出形状与**封闭原因码**（v1 锁定，新增必须升 `CONTRACT_VERSION`），判定算法在私有侧。契约本身不读策略、不做判定。

`forward` 的契约固定为：输入 `[batch, seq]`，输出 `[batch, vocab]`（仅最后一个位置）。这是 candle 的 Llama 实现本身的行为，`generate_tokens` 也依赖它。

## 最小示例

```rust
use cogarith_open::{Device, LoaderBuilder};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let loader = LoaderBuilder::new().build();

    // 先探测，再加载。
    let format = loader.detect("model.gguf")?;
    println!("format: {format}");

    let mut model = loader.load("model.gguf", &Device::Cpu)?;
    println!("vocab: {}", model.vocab_size());

    let input = candle_core::Tensor::zeros((1, 4), candle_core::DType::U32, &Device::Cpu)?;
    let logits = model.forward(&input)?; // [1, vocab]
    println!("logits: {:?}", logits.dims());
    Ok(())
}
```

注入私有容器适配器：

```rust
use cogarith_open::{CogarithAdapter, Device, LoadError, LoadedModel, LoaderBuilder};
use std::path::Path;

struct MyAdapter;

impl CogarithAdapter for MyAdapter {
    fn load_model(
        &self,
        path: &Path,
        device: &Device,
    ) -> Result<Box<dyn LoadedModel>, LoadError> {
        // 委托给私有解析器，再把张量映射到 candle。
        let _ = (path, device);
        Err(LoadError::adapter("not implemented"))
    }
}

let loader = LoaderBuilder::new()
    .with_cogarith_adapter(Box::new(MyAdapter))
    .build();
assert!(loader.has_cogarith_adapter());
```

没有适配器时，加载 `.cogarith` 返回 `LoadError::FormatNotSupported`。

## Tokenizer

`LoadedModel::generate` 需要文本进出，因此必须挂载 tokenizer：

```rust
use std::sync::Arc;
use cogarith_open::{HuggingFaceTokenizer, LoaderBuilder};

fn build() -> Result<cogarith_open::Loader, Box<dyn std::error::Error>> {
    let tokenizer = HuggingFaceTokenizer::from_file("tokenizer.json")?;
    Ok(LoaderBuilder::new()
        .with_tokenizer(Arc::new(tokenizer))
        .build())
}
```

没有 tokenizer 时用 `generate_tokens`，自行解码 id。

## Features

| Feature | Default | Effect |
|---|---|---|
| `gguf` | yes | native GGUF reader |
| `safetensors` | yes | native SafeTensors reader |
| `tokenizer` | yes | HuggingFace `tokenizer.json` support |
| `inspection` | no | optional tensor-level view (`VarBuilderLike`) |

关闭默认特性可得到只做格式探测的精简构建：

```toml
cogarith-open = { version = "0.1", default-features = false }
```

## Examples

```bash
cargo run --example load_and_generate -- --format gguf model.gguf --tokenizer tokenizer.json
cargo run --example custom_adapter
```

## 构建与测试

Windows + MSVC 下使用隔离的 `CARGO_HOME`：

```powershell
cmd /c "set VSINSTALLDIR=&& set VCINSTALLDIR=&& set VCToolsInstallDir=&& set CARGO_HOME=F:\DevCache\cargo&& call F:\VSBuildTools\VC\Auxiliary\Build\vcvars64.bat >nul && cargo test --offline"
```

测试全部使用合成数据与临时目录，不需要联网，也不需要下载模型。

## 贡献

见 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。扩展格式与注入适配器见 [docs/ADDING_FORMATS.md](docs/ADDING_FORMATS.md)；API 签名见 [docs/api.md](docs/api.md)，能力清单见 [docs/capabilities.md](docs/capabilities.md)，常见问题见 [docs/faq.md](docs/faq.md)。安全问题的上报流程见 [SECURITY.md](SECURITY.md)。

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

[`CogarithAdapter`]: https://docs.rs/cogarith-open/latest/cogarith_open/trait.CogarithAdapter.html
