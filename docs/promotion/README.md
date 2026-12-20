# Promotion drafts (review only)

These are **drafts for human review**, not published posts. Nothing here is
automatically submitted. Each file targets one community and is written to
that community's norms.

## Facts used in every draft (verified against this repo at `06e5f00`)

- `cogarith-open` is Apache-2.0, Rust 1.82+, version 0.1.0.
- It is a small loading layer: detect and load GGUF, SafeTensors and
  `.cogarith` artifacts, then dispatch to a backend.
- The `.cogarith` parser is **not** in this crate. Detection for that container
  is delegated to an injected `CogarithAdapter` whose `probe` returns only
  `bool`; the crate holds no magic constant and never sees the container's
  bytes.
- No network, no telemetry, fail-closed detection.
- 23 unit tests + 1 doctest pass offline; CI covers fmt, clippy, docs,
  three OSes, a terminology leak scan and dependency isolation.
- Explicit non-goals: not a sandbox, no signature/manifest/trust policy,
  not independently audited.

The "26 tools" figure belongs to the private permission contract catalog
(`docs/TOOL_CATALOG.generated.json`, authoritative source in the private
runtime). It is **not** a feature of this crate and must not be presented as
one in public posts.

## Drafts

| File | Community | Language | Notes |
|---|---|---|---|
| `show-hn.md` | Hacker News / Show HN | EN | Re-submission rule: use a NEW URL, not the old one |
| `reddit-localllama.md` | r/LocalLLaMA | EN | Technical, disclose limitations up front |
| `v2ex.md` | V2EX 分享创造 | ZH | Short, no marketing language |
| `juejin.md` | 掘金 | ZH | Long-form architecture article |

## Before posting

1. Confirm the repository is public and the target URL resolves.
2. Pick a **new** URL for HN: a fresh Release page or a standalone article.
   Re-posting the same link is treated as spam on HN.
3. Read each community's self-promotion rules again on the day of posting.
   Show the final text to the project lead and get explicit approval.
4. Post one community at a time; collect feedback before the next.
