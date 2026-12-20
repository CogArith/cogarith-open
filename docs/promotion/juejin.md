## 掘金 · 技术文章

标题：把一个私有模型格式挡在开源层之外：cogarith-open 的边界设计

标签：Rust / 开源 / 本地推理 / 架构设计

---

### 开头

做本地模型加载器时，一个常见 temptation 是"把格式识别写全"：能认多少种容器就认多少种。但如果其中一种格式是私有的，写得越全，边界就越模糊——开源层会慢慢长出一个私有格式的解析器，谁来维护、谁来审计、泄露了怎么办，都变成问题。

`cogarith-open` 选择了相反的做法：私有格式 `.cogarith` 的解析器完全不在开源仓库里。这篇文章记录这个边界是怎么落地的，以及它带来的取舍。

### 一、这个 crate 只做三件事

1. 识别容器格式（GGUF / SafeTensors / `.cogarith`）；
2. 分派到对应后端；
3. 返回一个可执行的模型。

它不下载模型、不访问网络、不上报数据。格式识别失败就报错，不猜。

### 二、私有格式怎么进来

开源层只认 `.cogarith` 这个扩展名，然后把它交给调用方注入的 `CogarithAdapter`：

- `load_model` 是必须实现的，由应用侧委托给私有解析器；
- `probe` 有默认实现，默认 `false`，用于识别改过扩展名的文件；
- `probe` 只返回 `bool`，私有容器的字节、魔数、布局信息一概不回传。

没有注册 adapter 时，加载 `.cogarith` 返回 `FormatNotSupported`，不 panic，也不回退到别的格式。这是 fail-closed。

这里有个刻意的选择：`probe` 返回 `bool` 而不是一个带原因的结构体。原因是开源层不需要知道拒绝的理由——理由属于私有侧，写进公开 API 就是把内部信息往外漏。代价是 adapter 想表达"为什么拒绝"时得自己记日志。这个取舍还在评估中。

### 三、两个原生后端

- **GGUF**：candle 的 `quantized_llama`，支持 Q4_K_M / Q8_0；
- **SafeTensors**：candle 的 `llama`，需要同目录的 `config.json`，CPU 上 F16/BF16 权重转 F32。

candle 三个 crate 都锁死到 `=0.11.0`，避免上游版本漂移影响行为。`inspection` feature 默认关闭——张量视图只给确实需要的工具用。

### 四、明确的"不做什么"

这部分比功能列表更重要：

- **不是沙箱**。格式校验不等于进程隔离，恶意输入照样由 candle 在调用方进程里解析。不可信文件请放外部沙箱。
- **没有信任策略**。没有签名、发布者身份、manifest、溯源或吊销检查。能解析不代表可信。
- **没有第三方审计**。有单测和 CI 泄漏扫描，但没有独立安全评审。

把这些写进 README 和 CHANGELOG，是为了让人别把它当成安全边界用。

### 五、验证情况

- 离线：`cargo test --all-features` 23 单元 + 1 doctest 通过；
- CI：fmt、clippy、doc，Linux / Windows / macOS 三平台；
- 依赖：全部来自 registry，无 path 依赖；CI 检查许可证白名单；
- 泄漏扫描：公开词表 + 私有词表（放在仓库 secret 里，fork 自动降级为只扫公开词）。

### 结尾

仓库：https://github.com/CogArith/cogarith-open

如果你也在处理"开源层和私有层怎么切"的问题，欢迎聊聊。特别是 `probe` 只返回 `bool` 这个决定，我觉得还有讨论空间。
