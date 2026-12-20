# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `LoaderBuilder::with_safetensors_config` (and
  `SafeTensorsLoader::with_config`) to pass an authoritative `config.json` for
  a SafeTensors checkpoint. Previously discovery was implicit only — a
  checkpoint whose config lived elsewhere had no way to name it. An explicit
  path skips discovery, and a missing explicit file fails the load rather than
  silently using a sibling config with a different architecture.

### Changed

- `VarBuilderLike` and `CogarithAdapter::load_var_builder` are now behind the
  new `inspection` feature (off by default). Adapters implement `load_model`
  alone; the tensor walk is opt-in.
- Adapter error text is opaque by contract. `LoadError::adapter` and
  `LoadError::backend` build short category codes; `AdapterError(String)` and
  `Backend(String)` must never carry tensor names, layout indices or structural
  terms.
- `ModelFormat` is `#[non_exhaustive]`, so downstream matches stop being
  exhaustive over the format set.
- Documentation no longer shows concrete tensor-naming examples, and the
  `probe` requirement is stated as "validate fully, return no bytes" rather than
  a fixed byte/header recipe.

## [0.1.0] - 2026-10-26

Initial release candidate.

### Added

- Unified loader with a single dispatch surface over three model containers:
  GGUF, SafeTensors and the private `.cogarith` format.
- `detect_format` and `ModelFormat`. GGUF is recognised from its public magic
  prefix (at most eight bytes are read); SafeTensors and the private container
  are recognised from the file extension alone. This crate holds no magic
  constant for the private container — its own detection lives in the injected
  adapter. A file whose extension claims a format but whose magic is missing is
  reported as `LoadError::MalformedFile` instead of `UnknownFormat`.
- `CogarithAdapter` injection point. The `.cogarith` parser is not part of this
  crate; without an injected adapter, loading such a file returns
  `LoadError::FormatNotSupported` and never falls back to another format.
- `VarBuilderLike`, an optional read-only tensor view that adapters can expose
  for tooling.
- `LoaderBuilder` and `Loader`, with optional tokenizer wiring.
- GGUF backend on candle's `quantized_llama` (`gguf` feature).
- SafeTensors backend on candle's `llama` (`safetensors` feature), with sibling
  `config.json` discovery and upcast of F16/BF16 weights to F32 on CPU.
- `LoadedModel` trait with `forward`, `generate_tokens`, `generate`,
  `vocab_size`, `metadata` and `tokenizer`. `forward` takes `[batch, seq]` and
  returns `[batch, vocab]` for the last position, matching candle's Llama
  implementations.
- `Tokenizer` trait plus a HuggingFace `tokenizer.json` implementation behind
  the `tokenizer` feature.
- Structured `LoadError` and `InferenceError` types, including out-of-memory and
  invalid-token reporting.
- `load_and_generate` and `custom_adapter` examples.
- `docs/ADDING_FORMATS.md`, describing both extension points.
- CI covering formatting, clippy, tests, a private-terminology leak scan and
  dependency isolation.

### Security

- Format detection fails closed: an unrecognised artifact is an error, never a
  guess.
- The crate performs no network access and no telemetry.

### Known limitations

- No model signature, manifest or trust policy. That belongs to the private
  layer.
- No sandboxing of untrusted artifacts beyond format validation.
- `.cogarith` support requires an application-supplied `CogarithAdapter`.

[Unreleased]: https://github.com/CogArith/cogarith-open/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/CogArith/cogarith-open/releases/tag/v0.1.0
