## V2EX · 分享创造

标题：做了一个本地模型加载层：GGUF / SafeTensors / .cogarith 统一接口，私有格式解析器留在注入侧

---

最近把一个开源层整理出来了，发这里听听意见。

`cogarith-open` 是一个很小的 Rust crate，做一件事：识别本地模型容器格式，交给对应后端，返回一个可执行的模型。支持三种容器：GGUF、SafeTensors，以及一个私有容器 `.cogarith`。

设计上纠结最久的是边界：私有格式的解析器**不在**开源仓库里。这个 crate 连它的魔数常量都没有，只认扩展名，然后把文件交给调用方注入的 adapter。adapter 的 `probe` 只返回 `bool`，不会把任何内部字节回传给开源层。没有注册 adapter 时，加载 `.cogarith` 直接返回不支持，不猜格式、不回退。

原生格式走 candle：GGUF 用 `quantized_llama`，SafeTensors 用 `llama`，需要同目录的 `config.json`，CPU 上 F16/BF16 会转 F32。

几个明确的边界，避免误解：

- 不联网、不遥测；
- 不做沙箱，格式校验不等于进程隔离，不可信文件请放到外部沙箱；
- 没有签名 / manifest / 信任策略；
- 没有第三方审计。

Apache-2.0，Rust 1.82+，0.1.0。离线测试 23 个单元 + 1 个 doctest，CI 覆盖三个系统。

仓库：https://github.com/CogArith/cogarith-open

想请教两个问题：

1. `probe` 只返回 `bool`，对需要给出拒绝原因的 adapter 会不会太窄？
2. SafeTensors 的 `config.json` 同目录自动发现，是大家预期的做法吗？

欢迎拍砖，尤其是觉得这个边界设计别扭的地方。
