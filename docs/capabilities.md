# Capabilities

`cogarith-open` is a public, Apache-2.0 loading layer for local model artifacts. It provides one small interface to detect a container, dispatch it to a backend and return an executable model. Every capability below states what it does **and** what it deliberately does not do.

## 1. Unified loading over three containers

**Does:** `detect_format(path)` reports a `ModelFormat`; `Loader::load(path, device)` dispatches to the matching backend. GGUF and SafeTensors load natively on candle; `.cogarith` is delegated to an injected `CogarithAdapter`. `LoadedModel` exposes `forward`, `generate_tokens`, `generate`, `vocab_size`, `metadata` and `tokenizer`.

**Does not:** download a model, choose a model for the caller, or add a backend the caller has not built in. `ModelFormat` is `#[non_exhaustive]`; the crate does not promise a fixed, closed set of formats to match on.

SafeTensors carries no architecture description, so the backend needs a `config.json`. It looks for `<dir>/config.json`, then `<stem>.config.json`. When the caller knows the right file, `LoaderBuilder::with_safetensors_config` names it explicitly; that path is authoritative, discovery is skipped, and a missing file is a `MalformedFile` error rather than a silent fallback to a sibling config with a different architecture.

Source: `src/lib.rs`, `src/format.rs`, `src/loader.rs`.

## 2. Injected adapter boundary (`probe` → `bool`)

**Does:** the application supplies a `CogarithAdapter` at startup. `load_model` is the required entry point. `probe` is an optional fallback for renamed files; it returns only `bool`. The crate never links to, compiles or inspects the private parser.

**Does not:** read or store the private container's magic, header or layout; prescribe any tensor naming scheme; or accept bytes back from `probe`. The adapter owns full validation of the private container; this crate does not assume which checks make up that validation. `VarBuilderLike`, when enabled, is a flat name→tensor view chosen by the adapter, not a container layout description.

Source: `src/loader.rs` (`CogarithAdapter`, `VarBuilderLike`), `src/format.rs`, `docs/ADDING_FORMATS.md`, `CHANGELOG.md`.

## 3. Fail-closed identification

**Does:** an unrecognised artifact returns `LoadError::UnknownFormat` (carrying the path); a file whose extension claims a format but whose magic is missing returns `LoadError::MalformedFile`. Without an adapter, `.cogarith` returns `LoadError::FormatNotSupported` and never falls back to another format. `probe` defaults to `false` so an unimplemented probe is not treated as a match.

**Does not:** guess a format, downgrade to another format, panic on a malformed file, or probe when the extension is already known. Recognition of the private container's own magic is not performed here.

Source: `src/format.rs`, `src/loader.rs` (`resolve_format`), `src/error.rs`, `CHANGELOG.md`.

## 4. Opaque errors

**Does:** `LoadError::adapter` and `LoadError::backend` build short category codes. Adapter and backend error text is opaque by contract.

**Does not:** embed tensor names, layout indices, structural terms or any detail from which the private format could be reconstructed in an error string.

Source: `src/error.rs`, `CHANGELOG.md`, `docs/ADDING_FORMATS.md`.

## 5. Pinned candle toolchain

**Does:** declare `candle-core`, `candle-nn` and `candle-transformers` at the exact pinned version `=0.11.0`. Both native backends use candle's Llama implementations; `forward` takes `[batch, seq]` and returns `[batch, vocab]` for the last position.

**Does not:** float on a newer candle release, or promise a different `forward` shape contract — returning `[batch, seq, vocab]` is not supported by the bundled backends or by `generate_tokens`.

Source: `Cargo.toml`, `src/loader.rs`, `docs/ADDING_FORMATS.md`.

## 6. No network, no telemetry, no path dependencies

**Does:** keep loading entirely local. A missing file is an I/O error, not a fetch. Tests use synthetic data and temporary directories; CI covers formatting, clippy, tests, a private-terminology leak scan and dependency isolation.

**Does not:** download, resolve, cache or phone home; read keys, tokens or credentials; or introduce path dependencies in the published package.

Source: `SECURITY.md`, `CHANGELOG.md`, `README.md`, `Cargo.toml`.

## 7. Feature-gated tokenizer and inspection

**Does:** provide a small `Tokenizer` trait for text↔token-id conversion, with a HuggingFace `tokenizer.json` implementation behind the `tokenizer` feature (on by default). `LoadedModel::generate` requires an attached tokenizer. A read-only tensor view (`VarBuilderLike` / `CogarithAdapter::load_var_builder`) is behind the opt-in `inspection` feature (off by default).

**Does not:** bundle a tokenizer, require a tokenizer for `generate_tokens`, or compile the tensor view into default builds. Turning off default features leaves a format-detection-only build.

Source: `src/tokenizer.rs`, `src/lib.rs`, `src/loader.rs`, `Cargo.toml`, `README.md`.

## The `.cogarith` parser is not in this crate

The crate knows only the `.cogarith` extension and a trait. It holds no magic constant for the private container. All parsing, integrity and authenticity decisions for that container belong to the application-supplied adapter or to the private layer. See [SECURITY.md](SECURITY.md) and [docs/ADDING_FORMATS.md](ADDING_FORMATS.md).

## Not in scope

These are deliberate limits, stated so that integrators do not mistake this crate for a security boundary it is not:

- **Not a sandbox.** Input validation stops at the format layer. A malicious artifact is still parsed by candle in the caller's process, with the caller's memory and privileges; there is no process isolation or resource limit here. Run untrusted models in an external sandbox.
- **No model trust or signature policy.** No signature, publisher identity, model manifest, provenance or revocation checks. A file that parses is not a file that is trusted.
- **No mmap hardening.** The SafeTensors backend memory-maps files; concurrent truncation or modification is undefined behaviour. Keep model files on read-only storage.
- **Not independently audited.** The code has unit tests and a CI leak scan, but no third-party security review. Absence of a known issue is not evidence of absence of issues.
- **No secret handling.** The crate never reads keys, tokens or credentials and provides no constant-time primitives.

Basis: `SECURITY.md` "Known boundaries", `CHANGELOG.md` "Known limitations", `README.md` "开源边界声明".
