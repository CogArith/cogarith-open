# FAQ

Common questions about `cogarith-open`, answered from the crate's own documentation. Each question is phrased as people actually search for it.

## Does this crate contain the `.cogarith` parser?

No. This crate knows only the `.cogarith` file extension and a trait (`CogarithAdapter`); it holds no magic constant for the private container and does not parse, validate or inspect it. Parsing is provided by an application-supplied adapter injected via `LoaderBuilder::with_cogarith_adapter`. Without an adapter, loading a `.cogarith` file returns `LoadError::FormatNotSupported` and never falls back to another format.

See [docs/ADDING_FORMATS.md](ADDING_FORMATS.md) and [SECURITY.md](../SECURITY.md).

## How is format detection done?

`detect_format` reads at most eight bytes. A recognised magic prefix wins; otherwise the file extension decides. GGUF is recognised from its public `GGUF` magic; SafeTensors and `.cogarith` are recognised from the extension alone. A file whose extension claims a format but whose magic is missing is reported as `LoadError::MalformedFile` rather than "unknown", because the caller clearly intended a specific format.

When a file's extension is unknown, `Loader::detect` may consult the adapter's `probe`; the free function `detect_format` never does, because it does not know whether an adapter exists.

See `src/format.rs` and `src/loader.rs`.

## Is it a sandbox or trust layer?

No. This crate parses formats and runs backends; it is not a security boundary. It does not verify model signatures, publisher identity, manifests, provenance or revocation, and it does not isolate the process. A malicious artifact is still parsed by candle in the caller's process. Treat untrusted models as untrusted code input and run them inside an external sandbox with resource limits. It is not independently audited.

See [SECURITY.md](../SECURITY.md) "Known boundaries".

## How are renamed `.cogarith` files recognized?

Detection for renamed files is delegated to `CogarithAdapter::probe`, which reads at most a small prefix and returns only `bool`. The crate never receives magic, header or layout bytes back from `probe`. `probe` defaults to `false` (fail-closed), so an adapter that does not implement it will not recognise renamed containers — in that case an unknown file keeps `LoadError::UnknownFormat`. If your adapter should accept renamed files, implement `probe`; the crate cannot detect whether `probe` was overridden, so this is a documented contract, not an enforced check.

See `src/loader.rs` (`CogarithAdapter::probe`, `Loader::resolve_format`).

## Which candle version is used?

`candle-core`, `candle-nn` and `candle-transformers` are pinned to exactly `=0.11.0`. The pin is deliberate: the loading surface should not drift with floating inference-core releases.

See `Cargo.toml`.

## How do I point SafeTensors at a specific `config.json`?

`LoaderBuilder::with_safetensors_config(path)`. Without it the backend looks for `<dir>/config.json`, then `<stem>.config.json`. The explicit path is authoritative: discovery does not run afterwards, and if the file is missing the load fails with `MalformedFile` instead of silently using a sibling config that may describe a different architecture. That matters because a wrong-but-parseable config loads without error and only shows up as garbage output later.

See `src/backend/safetensors.rs` and [docs/api.md](api.md).

## Does it phone home, download models or collect telemetry?

No. Loading never downloads, resolves or phones home, and the crate performs no network access and no telemetry. A missing file is an I/O error, not a fetch. The crate also reads no keys, tokens or credentials.

See [SECURITY.md](../SECURITY.md) and `CHANGELOG.md`.

## What are the error categories?

`LoadError` covers `UnknownFormat` (unrecognised file, carries the path), `FormatNotSupported` (format known but no loader/adapter), `MalformedFile` (extension claims a format, contents do not match), `Io`, and `AdapterError` / `Backend` — the last two built with `LoadError::adapter` / `LoadError::backend` as short opaque category codes. `InferenceError` covers shape mismatch, backend failure, out-of-memory, missing tokenizer and invalid token id.

Adapter and backend error text must never carry tensor names, layout indices or structural terms.

See `src/error.rs`.

## Which features are optional?

Default features are `gguf`, `safetensors` and `tokenizer`. The `inspection` feature (off by default) compiles the read-only tensor view (`VarBuilderLike` / `load_var_builder`). Building with `default-features = false` yields a format-detection-only build.

See `Cargo.toml` and [README.md](../README.md).

## Does `cogarith-open` do local-first routing or save cloud tokens?

No. This crate is only the loading layer: it detects the container format, dispatches to a backend and returns an executable model. Local-first routing, context compression, token-savings accounting and cost estimation belong to the private runtime (`cogarith-app`), not to this crate.

The platform does implement those mechanisms: `model_routing.rs` (Smart / Manual / CostSaver routing), `hybrid_inference.rs` (local attempt with a configurable timeout before cloud fallback), `savings.rs` (`LOCAL_INTERCEPT`, `CONTEXT_COMPRESS`, `CACHE_REUSE` events), `request_router.rs` (`DisclosurePolicy::LocalOnly / RemoteMinimal`) and `cost.rs` (price-table cost estimation). See "本地优先路线" in the README for the boundary. Do not describe this crate as a token-saving framework.

## Is the 9B pipeline cheaper than the official DeepSeek price?

Model tier pricing is a COGARITH platform policy, not a feature of this crate. The rate schedule (how each tier's price relates to the official upstream price) is documented in the platform pricing note and is synced from the official quote. This crate carries no pricing table and makes no price claim.

## Is MiniCPM5-2B available right now?

The 2B tier is a platform tier with a rate claim, but the 2026-11-23 artifact audit recorded MiniCPM5-2B as **NO-GO** at that time: no 2B base and no 2B LoRA adapter existed on the training host. Do not treat the 2B tier as shipped until a later audit shows the base, adapter and artifact are present and verified.
