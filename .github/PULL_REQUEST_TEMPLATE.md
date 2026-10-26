# Pull request

## Summary

<!-- One paragraph: what changed and why. Link the issue with "Closes #123". -->

## Type of change

- [ ] Bug fix (non-breaking)
- [ ] New feature (non-breaking)
- [ ] Breaking change to the public API
- [ ] Documentation only
- [ ] Build, CI or packaging

## Open-source boundary

- [ ] This change adds no private `.cogarith` parsing or private algorithm detail.
- [ ] This change adds no path dependency and no dependency on a private crate.
- [ ] This change adds no network access or telemetry at load time.

If any box cannot be ticked, explain why in the summary. Changes that cross the
boundary belong in the private layer, not here.

## How it was verified

<!-- Commands you ran, and what you observed. -->

```text
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --no-default-features
cargo doc --no-deps
```

## Tests

- [ ] Added or updated a test that fails before this change (behaviour changes).
- [ ] Tests use synthetic data and temporary directories only.
- [ ] No model weights, tokenizer files, credentials or private fixtures added.

## Public API

- [ ] Public items have rustdoc (the crate is built with `#![warn(missing_docs)]`).
- [ ] `CHANGELOG.md` updated under `[Unreleased]`.
- [ ] Breaking changes are called out in a `BREAKING CHANGE:` footer.

## Risk and rollback

<!-- What could break for integrators, and how to revert if it does. -->

## Sign-off

- [ ] Every commit carries a `Signed-off-by` trailer (`git commit -s`).
