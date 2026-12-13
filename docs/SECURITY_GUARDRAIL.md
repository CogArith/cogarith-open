# 安全防护准则 · Security Guardrail

> 本文档声明 `cogarith-open` 生态的中立性与责任边界。平台是**中立技术提供者**，不是训练指挥者。
> This document states the neutrality and responsibility boundary of the `cogarith-open` ecosystem. The platform is a **neutral technology provider**, not a training orchestrator.

术语 / Terminology: **私有空间 Private Space**、**防护策略 Guardrail**、**运行时授权 Runtime Authorization**、**默认拒绝 Default Deny**。

---

## 1. 工具中立性 · Tool Neutrality

**中文**
- COGARITH 是纯本地 / 开源开发框架。本框架 MUST NOT 提供、代理或内置任何第三方大模型 API Key。
- 用户的一切 API 调用行为与数据存储 MUST 发生在用户自己的**私有空间（Private Space）**内；平台对调用内容无感知、无代理、无留存。
- 平台是"铁锹"不是"矿主"：我们提供工具与接入层，不代替用户选择模型、不代替用户承担其使用后果。用户 MAY 自由选择、替换、拒绝任何第三方服务。

**English**
- COGARITH is a purely local / open-source development framework. This framework MUST NOT provide, proxy, or embed any third-party large-model API key.
- All of a user's API calls and data storage MUST occur inside the user's own **Private Space**; the platform has no visibility into, no proxy for, and no copy of that traffic.
- The platform is a "shovel", not a "mine owner": we supply tooling and the integration layer; we do not choose models on the user's behalf and do not assume the consequences of their usage. Users MAY freely select, replace, or refuse any third-party service.

---

## 2. 四重免责 · Four-Layer Disclaimer

**第一重 · 服务条款 First layer · Terms of Service**
- 中文：用户 MUST 自行遵守所接入第三方模型服务的条款与当地法律；因违反第三方 ToS 产生的后果由用户自负。
- English: The user MUST comply with the terms of any third-party model service they connect to, and with applicable local law; consequences of violating third-party ToS are borne by the user.

**第二重 · 数据所有权 Second layer · Data Ownership**
- 中文：对话记录、微调数据与生成权重 MUST 仅存放于用户本地私有空间；平台**无后门、不收集、不上传**。
- English: Conversation logs, fine-tuning data and generated weights MUST remain in the user's local Private Space only; the platform has **no backdoor, collects nothing, uploads nothing**.

**第三重 · 技术脱节 Third layer · Technical Disconnection**
- 中文：开源层 MUST NOT 包含"自动收集外部输出 → 自动触发蒸馏训练"的内置黑盒逻辑，与代码现实一致：本仓库**确无自动训练触发器**。蒸馏只能由用户手动触发外部插件或自写脚本完成。
- English: The open-source layer MUST NOT contain built-in black-box logic that automatically harvests external outputs and automatically triggers distillation training — consistent with the code as shipped: **this repository contains no automatic training trigger**. Distillation can only be started by the user, manually, via an external plugin or a script they write.

**第四重 · 许可证豁免 Fourth layer · License Immunity**
- 中文：Apache-2.0 的 **AS IS** 免责条款覆盖因用户违规使用而造成的连带责任；软件按"现状"提供，不附带任何担保。
- English: The Apache-2.0 **AS IS** warranty disclaimer covers consequential liability arising from a user's misuse; the software is provided "as is", without warranty of any kind.

---

## 3. 威胁模型 · Threat Model

| 风险 Risk | 缓解 Mitigation |
|---|---|
| **平台被误判为"蒸馏组织者"** / Platform mischaracterized as a "distillation orchestrator" | 技术脱节 + 免责声明 + 无自动训练管道（本节与 §2 第三重）/ Technical disconnection + explicit disclaimer + no automated training pipeline (§2 third layer) |
| **用户 API Key 被封禁** / User API key gets banned | 平台不承诺账号存活，风险由用户承担；框架不代管凭据 / The platform does not promise account survival; the risk is the user's, and the framework does not custody credentials |
| **恶意用户利用框架攻击** / Malicious use of the framework to attack | 运行时授权（Runtime Authorization）默认拒绝高危操作 / Runtime Authorization applies Default Deny to high-risk operations |

- 中文：上述风险均属**用户侧**风险，平台仅提供技术手段（防护策略 Guardrail）降低误用，不构成对结果的担保。
- English: All risks above are **user-side** risks; the platform only supplies technical means (**Guardrail**) to reduce misuse and makes no guarantee about outcomes.

---

## 4. 适用范围 · Scope

- 中文：本准则适用于 `cogarith-open` 公开层及其文档。私有 SDK 的额外安全承诺以单独协议为准。
- English: This guardrail applies to the `cogarith-open` public layer and its documentation. Any additional security commitments of the private SDK are governed by a separate agreement.