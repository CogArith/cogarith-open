# 应用标准 · Application Standard (v2.0)

> 本文件定义在 `cogarith-open` 之上构建工具、Skill 与应用时必须满足的技术准入与运行时规则。
> This document defines the technical admission and runtime rules that tools, skills and applications built on `cogarith-open` MUST satisfy.

分级用语 / Normative terms: **MUST（必须）· SHOULD（应该）· MAY（可以）**。中英条目逐条对齐。
本文件的权限形状 MUST 与公开契约 [`PERMISSION_CONTRACT.md`](PERMISSION_CONTRACT.md) 保持一致。
The permission shapes below MUST match the published contract [`PERMISSION_CONTRACT.md`](PERMISSION_CONTRACT.md).

---

## 1. 准入标准 · Admission Standard

- 中文：所有新增工具 / Skill **MUST** 声明 `risk_level`（`low` / `medium` / `high` / `critical`）与 `required_scopes`。
- English: Every new tool / skill **MUST** declare `risk_level` (`low` / `medium` / `high` / `critical`) and `required_scopes`.

- 中文：声明值 **MUST** 经 Default Deny 策略校验后方可注册；未声明或声明不完整的工具 **MUST** 被拒绝加载。
- English: Declared values **MUST** pass Default Deny policy validation before registration; a tool with missing or incomplete declarations **MUST** be refused loading.

- 中文：公开线上契约的 `riskLevel` 字段仅取 `low` / `medium` / `high`（见 `PERMISSION_CONTRACT.md` 的 `PermissionRequest`）。内部 `critical` 级 **MUST** 在契约边界映射为 `high`，并由策略额外要求确认。
- English: The wire `riskLevel` field of the public contract takes only `low` / `medium` / `high` (see `PermissionRequest` in `PERMISSION_CONTRACT.md`). An internal `critical` level **MUST** map to `high` at the contract boundary and additionally require confirmation via policy.

- 中文：若集成预训练模型或数据集，**MUST** 披露模型 / 数据集名称、许可证与用途；无法披露的 **SHOULD** 不在默认清单中启用。
- English: If a pretrained model or dataset is integrated, its name, license and purpose **MUST** be disclosed; anything that cannot be disclosed **SHOULD** remain disabled in the default catalog.

---

## 2. 运行时授权 · Runtime Authorization

- 中文：运行时授权遵循 **OATS 零信任原则**——不信任任何来源，按请求逐次校验。
- English: Runtime authorization follows the **OATS zero-trust principle** — trust no source, validate every request.

- 中文：策略门（Policy Gate）与 LLM 输出 **MUST** 结构隔离；LLM 生成的指令 **MUST NOT** 直接提升权限或跳过策略门。
- English: The policy gate and LLM output **MUST** be structurally isolated; instructions produced by an LLM **MUST NOT** directly escalate privileges or bypass the policy gate.

- 中文：高危操作（`delete` / `transfer` / `exec`）**MUST** 经 FSM 人类确认或二次审批后方可执行。
- English: High-risk operations (`delete` / `transfer` / `exec`) **MUST** require FSM human confirmation or a second approval before execution.

- 中文：判定输出 **MUST** 复用公开契约的三态 `PermissionDecision.action`（`allow` / `confirm` / `deny`），并附结构化 `reasonCode`（封闭原因码 v1，例如 `denied_missing_scope`、`confirm_required_high_risk`）。
- English: A verdict **MUST** reuse the contract's three-way `PermissionDecision.action` (`allow` / `confirm` / `deny`) with a structured `reasonCode` (closed v1 vocabulary, e.g. `denied_missing_scope`, `confirm_required_high_risk`).

- 中文：`reasonCode` 取自**封闭原因码**（v1 冻结：`allowed`、`denied_missing_scope`、`confirm_required_high_risk`、`denied_by_policy`、`denied_unknown_tool`）；新增原因码 **MUST** 升 `CONTRACT_VERSION`，禁止就地扩展。
- English: `reasonCode` is drawn from the **closed vocabulary** (v1 frozen: `allowed`, `denied_missing_scope`, `confirm_required_high_risk`, `denied_by_policy`, `denied_unknown_tool`); adding a code **MUST** bump `CONTRACT_VERSION` — in-place extension is prohibited.

- 中文：缺失必需 scope 时 **MUST** 返回 `denied_missing_scope`；工具不在权威目录时 **MUST** 返回 `denied_unknown_tool`。
- English: When a required scope is missing the result **MUST** be `denied_missing_scope`; when the tool is absent from the authoritative catalog the result **MUST** be `denied_unknown_tool`.

---

## 3. 审计与可观测性 · Audit & Observability

- 中文：每次工具执行、权限决策与模型调用 **MUST** 产生 **metadata-only** 审计事件，包含 `task_id`、`action_type`、`decision`、`reason_code`。
- English: Every tool execution, permission decision and model call **MUST** emit a **metadata-only** audit event containing `task_id`, `action_type`, `decision`, `reason_code`.

- 中文：审计事件 **MUST NOT** 记录 Prompt 原文与 PII；如需排障，**SHOULD** 使用脱敏摘要或哈希。
- English: Audit events **MUST NOT** record raw prompts or PII; for debugging, a masked summary or a hash **SHOULD** be used.

- 中文：审计日志 **MUST** 写入私有空间的 append-only JSONL 文件，用户 **MAY** 随时导出；平台 **MUST NOT** 上传。
- English: Audit logs **MUST** be written to an append-only JSONL file inside the Private Space; the user **MAY** export it at any time; the platform **MUST NOT** upload it.

---

## 4. 数据治理与隐私 · Data Governance & Privacy

- 中文：脱敏前置——任何离开用户内存的数据（如上报的 ErrorEnvelope）**MUST** 先经 PII 清洗，手机号、邮箱、IP、Token **MUST** 替换为 `<MASKED>`。
- English: Mask before it leaves — any data leaving user memory (e.g. a reported ErrorEnvelope) **MUST** first pass PII scrubbing; phone numbers, emails, IPs and tokens **MUST** be replaced with `<MASKED>`.

- 中文：最小特权——工具 **MUST** 仅申请完成其功能所必需的 `required_scopes`，**SHOULD NOT** 申请宽泛或跨领域权限。
- English: Least privilege — a tool **MUST** request only the `required_scopes` its function needs, and **SHOULD NOT** request broad or cross-domain permissions.

- 中文：用户 **MAY** 随时删除其私有空间内的任何数据；平台侧不保留副本。
- English: The user **MAY** delete any data in their Private Space at any time; the platform keeps no copy.

---

## 5. 红队对抗 · Red Teaming

- 中文：发布前 **MUST** 通过 Prompt Injection 与 Jailbreak 对抗测试。
- English: Before release, every application **MUST** pass Prompt Injection and Jailbreak adversarial testing.

- 中文：测试方法学与缓解结果 **MUST** 在发布文档中披露；未披露的 **SHOULD NOT** 进入默认启用清单。
- English: The testing methodology and mitigation results **MUST** be disclosed in the release documentation; undisclosed work **SHOULD NOT** enter the default-enabled catalog.

- 中文：发现的高危绕过 **MUST** 作为回归用例固化，并在修复后复测。
- English: A high-risk bypass that is found **MUST** be frozen as a regression case and re-tested after the fix.

---

## 6. 与公开契约的一致性 · Consistency with the Public Contract

- 中文：本标准的请求 / 判定 / 原因码形状 **MUST** 与 [`PERMISSION_CONTRACT.md`](PERMISSION_CONTRACT.md) 一致；如二者冲突，以公开契约为准并修订本标准。
- English: The request / decision / reason-code shapes in this standard **MUST** match [`PERMISSION_CONTRACT.md`](PERMISSION_CONTRACT.md); on conflict, the published contract prevails and this standard is revised.