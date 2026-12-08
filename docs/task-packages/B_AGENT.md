# Agent B: PC OS Private Node

## Ownership

Primary repository: `cogarith-os`.

Owned paths: `core/`, `config/systemd/`, `butane/`, `deploy/`, `scripts/`,
`docs/`, `tests/`. Do not alter `cogarith-open` shared contracts; consume A1
fixtures once merged.

## B1: Fedora CoreOS Upgrade And Platform Baseline

**Depends on:** none. Parallel with A1/C1/D1.

Inventory the current Fedora CoreOS 44 image/profile, kernel stream, rpm-ostree
deployment, Zincati update policy, Secure Boot/TPM availability, SELinux state,
systemd service privileges and rollback behavior. Produce a tested upgrade plan
to the current supported Fedora CoreOS release selected at execution time.

Requirements:

- Do not call the target “Linux 7.0.” Name the actual FCOS stream and artifact.
- Add preflight, staged deployment, health check, reboot, rollback and recovery
  instructions.
- Verify `cog-shell`, `cog-route-daemon` and `cogarith-node` boot behavior on
  the selected VM baseline.
- Identify kernel/BSP-sensitive features and do not claim TPM/Secure Boot when
  the VM/image does not provide them.

Acceptance:

- A reproducible VM upgrade/rollback test reports the exact base version.
- Existing build/verification scripts pass or documented environmental blockers
  are recorded.

## B2: Integrate PC Private-Space Lifecycle

**Depends on:** A1 and B1 merged.

Integrate a PC OS reference lifecycle for Private-Space lock/unlock, task
scoped access, local retrieval boundary and remote `ComputeCapsule` dispatch.

Requirements:

- Use TPM2/OS keyring capability only when detected; expose degraded state
  honestly through `PrivateNodeDescriptor/v1`.
- Add systemd/session lifecycle handling for boot, user session, lock/suspend,
  logout, crash recovery and update reboot.
- `cog-shell` and local daemons use Unix sockets with least privilege; no secret
  or decrypted record enters browser UI IPC.
- Disabled `cogarith-node` must not advertise, listen, allocate shared compute
  or access user context.

Acceptance:

- Canary records in the private space cannot appear in a synthetic remote
  capsule without an explicit `DisclosureGrant` fixture.
- Lock/logout blocks new dispatch and clears/rejects task handles as designed.
- Tests prove immutable `/usr` remains outside Agent write authority.

## B3: PC Node Performance And Artifact Delivery

**Depends on:** A2, B2 and A3 draft fixtures.

Wire the PC reference node to public artifact/capsule verification and measure
local-first performance.

Requirements:

- Verify artifact grant and manifest before cache promotion or model loading.
- Implement bounded resource controls for node sharing: CPU, memory, disk,
  network, idle/thermal/user-activity pause conditions.
- Measure local retrieval, capsule generation, local inference readiness,
  approved remote compute fallback, and release rollback.
- Keep model container parser/weights/private routing out of public logs/docs.

Acceptance:

- Conformance report passes with synthetic artifacts/capsules.
- Benchmark report provides p50/p95 and resource ceilings, not marketing claims.
