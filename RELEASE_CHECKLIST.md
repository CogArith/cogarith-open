# cogarith-open v0.1.0 发布清单

> 2026-10-28。状态：**阻塞在 2 个必须由维护者提供的值**。
> 本文档是「填完值之后的执行步骤」，不是「发布计划」。

---

## 一、阻塞项：两个必须由人提供的值

| # | 需要 | 当前值 | 为什么不能由 AI 生成 |
|---|---|---|---|
| 1 | **仓库 URL** | `https://example.invalid/cogarith-open` | `example.invalid` 是 RFC 2606 保留域名（故意不可解析）。编一个"看起来像真的"URL 比停在占位符更糟——`cargo publish` 会把错的 metadata 发到 crates.io，且**发布后无法修改** |
| 2 | **安全邮箱** | `security@cogarith.local` | `.local` 是 mDNS 保留后缀，邮件发不出去。必须换成真实可收信地址或邮件列表 |

### 1.1 需要替换的位置（全清单）

| 文件 | 行 | 当前内容 |
|---|---|---|
| `Cargo.toml` | 12 | `repository = "https://example.invalid/cogarith-open"` |
| `CHANGELOG.md` | 59 | `[Unreleased]: https://example.invalid/cogarith-open/compare/v0.1.0...HEAD` |
| `CHANGELOG.md` | 60 | `[0.1.0]: https://example.invalid/cogarith-open/releases/tag/v0.1.0` |
| `SECURITY.md` | 18 | ``security@cogarith.local`` |
| `.github/ISSUE_TEMPLATE/config.yml` | 4 | `url: https://example.invalid/cogarith-open/security/policy` |
| `.github/ISSUE_TEMPLATE/config.yml` | 7 | `url: https://example.invalid/cogarith-open/discussions` |

**验收命令**（必须零命中）：

```
rg "example\.invalid|cogarith\.local" -g '!target' -g '!.git' .
```

---

## 二、已准备好的 metadata（不需要再改）

`cargo metadata` 实测输出：

```
authors    = ['COGARITH contributors']
categories = ['parsing', 'science']
keywords   = ['llm', 'gguf', 'safetensors', 'inference']
readme     = README.md
license    = Apache-2.0
rust-version = 1.82
```

### 2.1 本次补齐的三处

| 项 | 之前 | 现在 | 理由 |
|---|---|---|---|
| `authors` | `[]` 空 | `["COGARITH contributors"]` | 空数组在 crates.io 上不显示作者。取值与 `NOTICE` 的 "Copyright 2026 COGARITH contributors" 一致，是真实集体署名而非占位符 |
| `categories` | `["science"]` | `["parsing", "science"]` | 一个模型加载器归到 `science` 不准确；`parsing` 描述"解析容器格式"更贴切。两者都是 crates.io 官方分类枚举内的合法项 |
| `homepage` / `documentation` | 未声明 | 保持未声明 | `documentation` 留空时 docs.rs 会自动生成，无需填；`homepage` 可选，避免多一个要维护的 URL |

---

## 三、填完值之后的执行步骤

> 每步都要看到验收结果才能进下一步。

| 顺序 | 动作 | 验收 |
|---|---|---|
| 1 | 填 `Cargo.toml` 的 `repository`（可选 `homepage`） | `cargo metadata --no-deps` 输出的 `repository` 是真实 URL |
| 2 | 填 `SECURITY.md` 邮箱、`CHANGELOG.md` 两个链接、`ISSUE_TEMPLATE/config.yml` 两个 URL | `rg "example\.invalid\|cogarith\.local"` **零命中** |
| 3 | `cargo publish --dry-run` | exit 0；打包 29 文件；无 warning |
| 4 | `cargo package --list` | 包含 `LICENSE` / `NOTICE` / `README.md` / `CHANGELOG.md` / `SECURITY.md` / `CONTRIBUTING.md` / `CODE_OF_CONDUCT.md` |
| 5 | 等维护者**逐项授权** push / `cargo publish` | 每步单独授权，不合并 |

### 3.1 第 3 步是「填完值的验收」，不是「填完就发」

`--dry-run` 会真的走一遍打包 + 编译验证，只是不上传。它能在**不产生任何公开痕迹**的前提下回答：

- 填的 URL 有没有破坏 manifest 解析
- 包内容有没有因为改动而缺文件
- 有没有引入新的编译错误

### 3.2 一个已知的环境偏差

`cargo publish --dry-run` **不能**加 `--offline`——它需要读 crates.io 索引做打包校验。实测报：

```
error: attempting to make an HTTP request, but --offline was specified
```

所以这一步必须联网。其余所有构建/测试命令仍严格离线。

---

## 四、发布前的最后检查（不依赖 URL/邮箱）

| # | 项 | 状态 |
|---|---|---|
| 1 | `cargo build` / `--no-default-features` | ✅ 通过 |
| 2 | `cargo test` | ✅ 12 单元 + 1 doctest |
| 3 | `cargo clippy --all-features -- -D warnings` | ✅ 零诊断 |
| 4 | `cargo fmt --check` | ✅ 通过 |
| 5 | 泄漏扫描（`lif`/`snn`/`cogarith-core`/`input_projection`/`absmax`/`zstd`） | ✅ 0 命中（含阳性对照验证扫描器有效） |
| 6 | `cargo tree` 无 path 依赖 | ✅ 全部来自 registry |
| 7 | `cargo doc --no-deps` | ✅ 无 broken links |
| 8 | git 工作区 | ✅ 干净，commit `ec444c3`，tag `v0.1.0` |

---

## 五、发布后的第一件事

`crates.io` 的 metadata **发布后不可修改**（只能 yank）。所以填值这一步值得慢一点、核对两遍。

如果发现填错，唯一补救是发布 `0.1.1` 并在 CHANGELOG 里说明——这也是为什么第 2 步的 `rg` 零命中验收不能跳过。
