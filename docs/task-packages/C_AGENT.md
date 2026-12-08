# Agent C: Mobile Private Node

## Ownership

Primary repository: `CogArith Mobile OS`.

Owned paths: `cmd/`, `internal/`, `rust/`, `proto/`, `schemas/`, `selinux/`,
`docs/`, `device/`, `scripts/`. Preserve clean-room rules. Do not import AOSP,
vendor BSP, proprietary SDK source or platform signing material.

## C1: Mobile Platform And Threat Baseline

**Depends on:** none. Parallel with A1/B1/D1.

Turn the current Phase 1/2 skeleton into an explicit platform capability and
threat inventory.

Requirements:

- Document target integration assumptions: Verified Boot, hardware-backed
  Keystore/TEE/StrongBox, per-user/profile storage, SELinux/Binder boundary,
  lock screen, biometric/PIN mediation, suspend and background restrictions.
- Identify what is mock today: TEE provider, KWS, RPA bridge, transport, image
  builder and system service integration.
- Select a device/OEM integration strategy without copying OS source and without
  claiming a production phone image.
- Map data classes and remote-disclosure risks for mic/camera/location/contact/
  notification content.

Acceptance:

- Updated threat model names all privileged boundaries and explicitly separates
  mock behavior from production requirements.
- Existing clean-room and Phase 1 tests pass.

## C2: Mobile Private-Space Provider

**Depends on:** A1 and C1 merged.

Implement the public private-node interfaces with a mobile reference provider
that uses the `cog-tee-provider` boundary and explicitly rejects insecure
production configuration.

Requirements:

- Per-user/per-profile encrypted record model with AAD bound to user, record
  type, ID and schema version.
- Lock/unlock state machine; no background component can mint a disclosure grant
  while locked.
- Permission-aware local collection adapters: protected UI nodes, mic/camera,
  contacts and notifications are deny-by-default and require OS/user consent.
- Export only a minimized `ComputeCapsule`; remote peers cannot issue local
  filesystem/UI/permission queries.

Acceptance:

- Unit tests cover lock, app backgrounding, expiry, wrong recipient, stale
  capsule, denial of `FLAG_SECURE` UI content and synthetic canary exclusion.
- Non-secure mock keys remain test-only and cannot be selected in a release
  configuration.

## C3: Mobile Node Lifecycle And Energy Policy

**Depends on:** A2, C2 and A3 draft fixtures.

Add a mobile node policy that is conservative by default.

Requirements:

- Node sharing is off by default and cannot run while locked, low battery,
  thermal constrained, roaming, user-active, or policy-disabled.
- Add bounded Go routines/channels/context cancellation; no unbounded goroutine
  spawning, queue growth or implicit background network work.
- Model/artifact transport accepts only authorized content-addressed chunks and
  verifies before storage.
- Produce public conformance reports without user content or identifiers.

Acceptance:

- Tests simulate lock, low battery, thermal stop, network change, cancellation
  and malicious capsule/provider responses.
- Go race test and Rust workspace tests pass for touched packages.
