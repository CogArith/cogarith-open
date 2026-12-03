# Adding a format

`cogarith-open` ships two native backends and one extension point. This document
describes the extension point without describing any private container internals.

## The three pieces

```text
ModelLoader   one per format, lives in this crate
LoadedModel   executable model returned by a loader
CogarithAdapter  injected by the application, for the private container
```

## Option A: a new native backend

Add a module under `src/backend/`, behind a feature flag:

```rust
pub struct MyLoader {
    tokenizer: Option<Arc<dyn Tokenizer>>,
}

impl ModelLoader for MyLoader {
    fn format(&self) -> ModelFormat { ModelFormat::MyFormat }

    fn load(&self, path: &Path, device: &Device)
        -> Result<Box<dyn LoadedModel>, LoadError>
    {
        // Parse the file, build the model, return it.
    }
}
```

Then extend `ModelFormat`, `detect_format`, and the dispatch in `Loader::load`.
Keep the loader free of application policy: no download, no cache, no UI.

## Option B: inject an adapter

Implement `CogarithAdapter` in your own crate:

```rust
impl CogarithAdapter for MyAdapter {
    fn load_model(&self, path: &Path, device: &Device)
        -> Result<Box<dyn LoadedModel>, LoadError>
    {
        // 1. Validate the artifact (integrity, signature, policy).
        // 2. Read tensors.
        // 3. Build a LoadedModel.
    }
}
```

Register it once at startup:

```rust
let loader = LoaderBuilder::new()
    .with_cogarith_adapter(Box::new(MyAdapter))
    .build();
```

## Rules

1. **Do not leak container internals into this crate.** When using the optional
   `VarBuilderLike::get` (behind the `inspection` feature), tensor names are a
   flat name→tensor table chosen by the adapter; the crate does not prescribe a
   naming scheme and no concrete tensor names appear in this repository.
   Bookkeeping such as layer indices belongs to the adapter.
2. **Fail closed.** An unrecognised artifact returns an error. Never guess, never
   downgrade to another format.
3. **Validate before allocating.** Check declared sizes against the file length
   before allocating buffers; a hostile file must not be able to trigger a
   multi-gigabyte allocation.
4. **Return structured errors.** `LoadError::MalformedFile` for a corrupt
   artifact, `LoadError::FormatNotSupported` when no loader exists,
   `LoadError::AdapterError` (build it with `LoadError::adapter`) when policy
   rejects the file. Adapter error text is opaque: a short category, never
   tensor names, layout indices or structural terms.
5. **Keep `forward` shapes stable.** `[batch, seq]` in, `[batch, vocab]` out.
   That is what candle's Llama implementations return: they narrow to the last
   position (`x.i((.., seq_len - 1, ..))`) before the output head, so the sequence
   dimension is gone. Do **not** return `[batch, seq, vocab]` — the bundled
   `gguf`/`safetensors` backends and `generate_tokens` all assume `[batch, vocab]`.

## Testing an adapter

Use synthetic tensors and a temporary directory; do not depend on a real model
download in unit tests:

```rust
#[test]
fn adapter_reports_missing_artifact() {
    let adapter = MyAdapter;
    let error = adapter
        .load_model(Path::new("missing.cogarith"), &Device::Cpu)
        .unwrap_err();
    assert!(matches!(error, LoadError::AdapterError(_) | LoadError::Io(_)));
}
```

The tensor-level view (`CogarithAdapter::load_var_builder` and
`VarBuilderLike`) is only compiled with the `inspection` feature. Most adapters
do not need it; implement `load_model` alone.
