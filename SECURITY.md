# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x | yes (release candidate) |
| < 0.1 | no |

Only the latest 0.1.x release receives fixes. There are no long-term support
branches.

## Reporting a vulnerability

Do not open a public issue, pull request or discussion for a suspected
vulnerability.

Report it privately to the maintainers at `security@cogarith.local`. Encrypt
sensitive material if you can; ask for a key in your first message and do not
send exploit details until you have one.

Include:

- the affected version or commit,
- the platform and toolchain (`rustc -V`, target triple),
- a minimal reproducer, ideally a small synthetic file and the exact call,
- the observed impact and your assessment of severity,
- whether the issue is already public anywhere.

## Response times

These are targets, not contractual guarantees:

| Stage | Target |
|---|---|
| Acknowledgement of the report | 3 business days |
| Initial triage and severity assignment | 7 business days |
| Fix or documented mitigation for critical/high | 30 days |
| Fix or documented mitigation for medium/low | 90 days |
| Coordinated public disclosure | by agreement, normally within 90 days of triage |

If a fix takes longer, we will say so and publish a mitigation. We will credit
reporters in the advisory unless asked not to.

## Scope

In scope:

- panics, aborts, unbounded allocation or denial of service triggered by a
  malformed model file passed to `detect_format`, `Loader::load`, or the GGUF
  and SafeTensors backends;
- incorrect format detection that makes a caller treat one container as another;
- memory-safety issues in code owned by this crate;
- supply-chain issues in the published package (unexpected files, build scripts,
  path dependencies).

Out of scope:

- vulnerabilities in candle, tokenizers, serde or other upstream crates. Report
  those upstream; tell us as well if the impact reaches this crate;
- the security of the private `.cogarith` container format or of any
  application-supplied adapter;
- model quality, prompt injection, or harmful model output. This crate does not
  evaluate model behaviour;
- denial of service caused by loading a model the caller chose to load, where
  the cost is inherent to the artifact size.

## Known boundaries

These are deliberate limits of the public layer. They are documented so that
integrators do not mistake this crate for a security boundary it is not.

1. **No model trust or signature policy.** This crate parses formats and runs
   backends. It does **not** verify model signatures, publisher identity, model
   manifests, provenance, revocation, or any trust policy. Those live in the
   private layer. A file that parses is not a file that is trusted.
2. **No sandboxing.** Input validation stops at the format layer: magic bytes,
   extension, header shape, declared sizes and dtypes. A malicious artifact is
   still parsed by candle in the caller's process, with the caller's memory and
   privileges. There is no seccomp, job object, container, address-space limit or
   worker isolation here. Treat untrusted models as untrusted code input and run
   them inside an external sandbox with resource limits.
3. **No memory-mapping hardening.** The SafeTensors backend uses
   `VarBuilder::from_mmaped_safetensors`. Concurrent truncation or modification
   of the mapped file is undefined behaviour, as with any mmap. Keep model files
   on read-only storage that the loading process cannot write.
4. **No authentication of the `.cogarith` container.** The crate does not know
   the container's magic, header or layout — it only knows the `.cogarith`
   extension and a trait. Format detection for renamed files is delegated to
   `CogarithAdapter::probe`, which returns a bare `bool`. Everything else,
   including integrity and authenticity checks, is the adapter's responsibility.
   Without an adapter the load fails closed with `LoadError::FormatNotSupported`.
5. **No secret handling.** The crate never reads keys, tokens or credentials and
   provides no constant-time primitives. Do not store secrets in model metadata.
6. **No network access.** Loading never downloads, resolves or phones home. A
   missing file is an I/O error, not a fetch.
7. **Not independently audited.** The code has unit tests and a CI leak scan, but
   no third-party security review. Absence of a known issue is not evidence of
   absence of issues.

## Safe integration checklist

- Load only artifacts from a trusted source, or verify them in the private layer
  before handing the path to `Loader::load`.
- Run the process with the least privilege that works, and cap memory.
- Keep model directories read-only while a model is mapped.
- Do not log full metadata blobs; they are attacker-controlled strings.
- Pin the exact crate version (`=0.1.0`) if your threat model includes
  supply-chain drift.
