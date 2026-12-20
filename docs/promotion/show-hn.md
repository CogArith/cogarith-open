## Show HN: cogarith-open – one loader for GGUF, SafeTensors and .cogarith

URL to submit: **use a new URL** (a fresh Release page or an article written
for this launch). Do not resubmit the previous Show HN link.

---

Hi HN,

I built `cogarith-open`, a small Apache-2.0 Rust crate that gives one loading
interface to three local model containers: GGUF, SafeTensors and `.cogarith`.

The interesting part is the boundary. The `.cogarith` container is private,
and this crate deliberately knows nothing about it: no magic constant, no
parser, no layout details. Detection is delegated to an application-supplied
adapter whose `probe` returns only `bool`. With no adapter registered, loading
such a file returns `FormatNotSupported` and never falls back to guessing.

What it does:

- detect and load GGUF (candle `quantized_llama`) and SafeTensors (candle
  `llama`, needs a sibling `config.json`);
- dispatch `.cogarith` to an injected adapter;
- expose a typed tokenizer trait and structured errors;
- pin candle to an exact version, with no path dependencies.

What it explicitly does not do: no network, no telemetry, no model signature
or trust policy, no sandbox, and no third-party audit. Untrusted artifacts
still need an external sandbox. These are documented limits, not oversights.

It is 0.1.0, Rust 1.82+, with 23 unit tests and one doctest passing offline.
CI runs fmt, clippy, docs, three OSes, a terminology leak scan and dependency
isolation.

Repo: https://github.com/CogArith/cogarith-open

I would value feedback on the adapter boundary in particular: is returning
only `bool` from `probe` the right shape, or should it carry a typed reason?
Happy to answer questions.
