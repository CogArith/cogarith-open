## r/LocalLLaMA

Title: `cogarith-open: a small Apache-2.0 loader that keeps the .cogarith parser out of the open layer`

Flair: `Discussion` or `Project` — check the subreddit's current rules for
self-promotion before posting.

---

I have been working on a small loading layer for local model containers and
wanted to share the design decision that took the most iteration.

`cogarith-open` handles GGUF, SafeTensors and a private container called
`.cogarith` through one interface. The private one is the reason the crate
exists in this shape: the open layer does not contain its parser, its magic
bytes or any layout information. Instead the application injects an adapter.
Its `probe` reads the file and returns only `bool`; no bytes flow back into
the open crate. If no adapter is registered, the load fails closed.

The native formats are straightforward: GGUF goes to candle's
`quantized_llama`, SafeTensors goes to candle's `llama` with a sibling
`config.json`, and F16/BF16 weights are upcast to F32 on CPU.

A few things I chose not to do, in case that matters to anyone evaluating it:

- No network calls or telemetry at load time.
- No signature, manifest or trust policy — that belongs to a different layer.
- No sandbox. Format validation is not process isolation; untrusted files
  should be handled elsewhere.
- No third-party audit yet.

It is Apache-2.0, Rust 1.82+, version 0.1.0. Offline tests: 23 unit tests and
one doctest. CI covers Linux, Windows and macOS.

Repo: https://github.com/CogArith/cogarith-open

Questions I would actually like input on:

1. Is a `bool`-only `probe` too restrictive for adapters that want to report a
   reason for rejection?
2. For SafeTensors, is sibling `config.json` discovery the convention people
   expect, or should the path be explicit?

I will keep this post updated if the contract changes.
