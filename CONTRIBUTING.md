# Contributing to cogarith-open

Thanks for taking the time to contribute. This document covers the development
environment, the commit and review conventions, and the sign-off requirement.

By participating you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## 1. Scope of this repository

`cogarith-open` is the public loading layer: format detection, the `ModelLoader`
trait, the GGUF and SafeTensors backends, and the `CogarithAdapter` injection
point. It must never contain:

- a parser for the private `.cogarith` container,
- private algorithm details (quantization internals, weight layout, model
  manifest policy, signature or trust policy),
- a dependency on any private crate or on a path outside this repository,
- network access, telemetry, or model downloads at load time.

If a change needs any of the above, it belongs in the private layer, not here.
`docs/ADDING_FORMATS.md` explains both extension points.

## 2. Development environment

Rust 1.82 or newer (the crate declares `rust-version = "1.82"`). CI runs stable
on Linux, Windows and macOS.

### Windows (MSVC) with an isolated `CARGO_HOME`

Builds on this machine must run under the MSVC environment with a dedicated
`CARGO_HOME`, because the shared cargo cache is primed for offline builds. Use
exactly this command shape:

```powershell
cmd /c "set VSINSTALLDIR=&& set VCINSTALLDIR=&& set VCToolsInstallDir=&& set CARGO_HOME=F:\DevCache\cargo&& call F:\VSBuildTools\VC\Auxiliary\Build\vcvars64.bat >nul && cargo test --offline"
```

Notes:

- Clearing `VSINSTALLDIR`, `VCINSTALLDIR` and `VCToolsInstallDir` first avoids
  picking up a stale Visual Studio installation.
- `set CARGO_HOME=...&&` must not contain a space before `&&`.
- Pass `--offline`: the dependency set is already vendored in that cache.
- A cold build of the candle and tokenizers dependency tree takes 5-10 minutes;
  allow a long timeout.

### Linux and macOS

```bash
rustup component add clippy rustfmt
cargo test --all-features
```

## 3. Before opening a pull request

Run the same gates CI runs:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --no-default-features
cargo test --no-default-features
cargo doc --no-deps
```

All six must pass. Do not silence a lint with `#[allow(...)]` unless the lint is
a demonstrable false positive; explain the reason in the PR description.

### Benchmarks are required for performance changes

A change that claims to make loading, detection or decoding faster or smaller
must include a before/after measurement in the PR, filled into the Benchmark
section of the pull request template. Without numbers there is nothing to review,
so the pull request is returned rather than merged on trust.

Requirements for the measurement:

- same input, same machine, same command for both sides;
- state the sample size (`n` runs) or say "single run" plainly;
- report the metric you actually changed (wall time, peak RSS, file bytes read);
- do not mix a performance change with a refactor in one PR.

Tests use synthetic data and temporary directories only. Never commit model
weights, tokenizer files, credentials, or fixtures taken from a private
artifact.

## 4. Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<scope>): <short imperative summary>

<body: what changed and why, wrapped at 72 columns>

<footer: BREAKING CHANGE, refs, sign-off>
```

Allowed types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`,
`chore`. Common scopes: `loader`, `format`, `backend/gguf`,
`backend/safetensors`, `tokenizer`, `error`, `docs`, `ci`.

Rules:

- Subject in the imperative mood, lower case, no trailing period, at most 72
  characters.
- One logical change per commit; keep formatting-only changes separate.
- A breaking change to a public trait, type or feature flag must be called out in
  a `BREAKING CHANGE:` footer and noted in `CHANGELOG.md`.

## 5. Developer Certificate of Origin (DCO)

Every commit must be signed off. The sign-off is a single line in the commit
message trailer:

```text
Signed-off-by: Your Name <you@example.com>
```

Add it automatically with:

```bash
git commit -s -m "fix(loader): reject empty prompt before decoding"
```

The sign-off certifies the Developer Certificate of Origin, version 1.1:

```text
By making a contribution to this project, I certify that:

(a) The contribution was created in whole or in part by me and I have the right
    to submit it under the open source license indicated in the file; or

(b) The contribution is based upon previous work that, to the best of my
    knowledge, is covered under an appropriate open source license and I have
    the right under that license to submit that work with modifications,
    whether created in whole or in part by me, under the same open source
    license (unless I am permitted to submit under a different license), as
    indicated in the file; or

(c) The contribution was provided directly to me by some other person who
    certified (a), (b) or (c) and I have not modified it.

(d) I understand and agree that this project and the contribution are public and
    that a record of the contribution (including all personal information I
    submit with it, including my sign-off) is maintained indefinitely and may be
    redistributed consistent with this project or the open source license(s)
    involved.
```

Use your real name and a reachable address. `git commit --amend -s` fixes a
missing sign-off on the last commit; for older commits use an interactive rebase
with `--signoff`.

## 6. Pull request process

1. Fork the repository and create a topic branch from `main`
   (`feat/quantized-gguf-metadata`, `fix/detect-short-file`).
2. Keep the branch focused. Rebase on `main` rather than merging it in.
3. Fill in the pull request template: what changed, why, how it was verified,
   and the risk.
4. Make sure the CI matrix is green, including the leak scan and the dependency
   isolation job.
5. A maintainer reviews. At least one approval is required; changes to public
   API or to the open-source boundary need two.
6. Squash on merge unless the commits are independently meaningful. The
   `Signed-off-by` trailer must survive the squash.

Review expectations:

- Behaviour changes need a test that fails before the change.
- Performance changes need the before/after numbers from the PR template.
- Public items need rustdoc, because the crate is built with
  `#![warn(missing_docs)]`.
- New dependencies need a justification in the PR. Prefer the existing candle,
  serde and thiserror stack. Adding a path dependency is always rejected.
- Keep `LoadError` and `InferenceError` variants structured; do not collapse
  them into strings.

## 7. Reporting security issues

Do not open a public issue for a vulnerability. Follow `SECURITY.md`.

## 8. License

Contributions are accepted under the Apache License, Version 2.0. See `LICENSE`.
By submitting a pull request you agree to license your contribution under those
terms.
