# Agent A: Public Contracts And Conformance

## Ownership

Primary repository: `cogarith-open`.

Owned paths: `src/`, `tests/`, `examples/`, `docs/task-packages/`, plus new
`docs/specs/` and `schemas/` within this repository. Do not modify OS
repositories except for fixture-consumer documentation requested by the lead.

## A1: Define Private Node Public Contracts

**Depends on:** none.

Create versioned, canonical, privacy-preserving public schemas for
`PrivateNodeDescriptor/v1`, `DisclosureGrant/v1`, `ComputeCapsule/v1`,
`ComputeReceipt/v1`, `ArtifactGrant/v1`, and `ConformanceReport/v1`.

Requirements:

- Use deterministic encoding and stable field ordering where signatures/digests
  apply.
- Include schema version, correlation ID, recipient/audience, purpose, expiry,
  size limits and non-delegation semantics.
- Make `ComputeCapsule` opaque payload bytes plus metadata; do not define a
  `.cogarith` parser, plaintext private-content format, private key format or
  proprietary routing field.
- Define structured fail-closed error codes.
- Supply JSON fixtures using synthetic data only.

Acceptance:

- Rust serialization/deserialization and digest tests pass.
- Invalid schema, expired grant, wrong audience, oversized capsule and
  delegable grant fixtures fail deterministically.
- A Go-consumable JSON fixture document is published.

## A2: Build Reference Verification Interfaces

**Depends on:** A1 merged.

Add narrow public traits/interfaces for a private key provider, secure record
store, disclosure policy decision, capsule verifier and receipt verifier.

Requirements:

- Interfaces expose no master keys or generic record enumeration method.
- Provide an in-memory test provider only; label it non-production.
- Verify recipient binding, expiry, byte limits, capsule/receipt digest binding
  and revocation callback semantics.
- Ensure `cogarith-open` stays network-free and contains no telemetry.

Acceptance:

- Tests prove a verifier rejects wrong recipient, altered payload, stale grant,
  receipt replay and revoked grant.
- README/API docs clearly state the interfaces do not replace OS TEE/TPM APIs.

## A3: Publish Conformance Suite And Compatibility Policy

**Depends on:** A2 merged; B1, C1 and D1 provide platform requirements.

Create a cross-platform conformance harness and release policy for PC/mobile/
automotive reference implementations.

Requirements:

- Fixtures cover lock state, no-disclosure default, canary exclusion, capsule
  verification, disabled-node behavior and update rollback report shape.
- Define compatibility versioning, required vs optional features, deprecation,
  and reporting rules.
- Add CI command/documentation for offline test execution.

Acceptance:

- A reference report can be produced from synthetic PC/mobile/automotive test
  adapters.
- The suite never requires private containers, models, live network, keys or
  vehicle hardware.
