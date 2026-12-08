# Cross-Platform Private Node Program

## Product Definition

CogArith devices are Private Nodes. A PC, mobile device, or automotive
information/telematics device stores its own Private-Space data locally,
performs local-first planning and inference, and can participate in approved
distributed computation without giving a peer or cloud model arbitrary read
access to its private records.

```text
user authentication / device unlock
  -> encrypted private space
  -> local retrieval + local small agent + deterministic disclosure policy
  -> one-time encrypted ComputeCapsule when remote compute is approved
  -> remote GPU/expert executes bounded computation only
  -> encrypted response -> local verification -> encrypted local persistence
```

The remote endpoint is a computation participant, not a Private-Space reader.
Cloud web interfaces never become a transparent browser into a device's private
space.

## Version Baseline

There is no supported target named “Linux 7.0.” Linux is a kernel ecosystem;
release selection must name a distribution, kernel stream, support window and
hardware BSP. The current PC reference is **Fedora CoreOS 44**, using
rpm-ostree, Zincati, Ignition, SELinux, Wayland/sway and systemd. Upgrade work
must target a tested supported Fedora CoreOS stream, with a staged deployment,
health check and rollback, rather than a made-up generic Linux version.

The mobile repository is a clean-room Phase 1/2 research skeleton, not a
shipping mobile OS. It lacks a production SoC BSP, production TEE integration,
Binder/system-service integration, production P2P, and production image signing.

The automotive track is research/reference architecture only. It must keep AI,
P2P, cloud, LLM and infotainment workloads outside safety-critical driving
control. Any production vehicle program requires an OEM, target ECU/SoC,
certified supplier stack, and domain-specific compliance assessment.

## Shared Security Invariants

1. Private data remains encrypted at rest in the private space and is only
   unsealed by the local trusted runtime after user/device authorization.
2. Unrelated history, memory, local search results, file paths, credentials,
   keys and system assets do not enter a remote request by default.
3. Every remote transfer is a recipient-bound, size-bounded, expiring,
   non-delegable `ComputeCapsule` or artifact transfer. Transport encryption is
   not a substitute for minimum disclosure.
4. S3 secrets and S4 system assets are never exported to cloud models, peers,
   search providers, logs or UI IPC.
5. Model artifact authorization is independent from user-data authority.
6. A device lock, logout, suspend, identity change or revocation cancels new
   disclosures and removes task-scoped decrypted material as practical.
7. Nodes default to no compute sharing. Participation, CPU/GPU/storage ceilings,
   network policy and metering are explicit and revocable.
8. Automotive driving functions cannot depend on an LLM, P2P node, cloud model,
   optional GPU peer or mutable user-space agent.

## Open-Core Boundary

Open under Apache-2.0:

- public capsule/artifact/route/health schemas and canonical encoding rules;
- traits and interfaces for local secure storage, key providers, model loading,
  capability transport and disclosure enforcement;
- reference verifier code, synthetic fixtures and conformance tests;
- PC image build recipes and non-secret security configuration examples;
- mobile/automotive reference architecture, simulations and threat models;
- documented wire-level error codes and compatibility policy.

Keep private:

- `.cogarith` private parser, weight layout/transform and proprietary loader;
- CRD model weights, distillation data, teacher output corpus and evaluation
  calibration;
- signing root and operational signing keys, merchant/payment secrets, customer
  data and device recovery secrets;
- proprietary routing/ranking/reputation algorithms and production fleet data;
- commercial SKU logic, fraud thresholds, provider payout logic and deployment
  credentials.

## Public Contracts

Agent A owns the public form of these contracts. Other agents consume fixtures,
not copied structs:

| Contract | Function |
|---|---|
| `PrivateNodeDescriptor/v1` | Platform/TEE state, lock state, software version and capabilities without exporting private topology/data |
| `DisclosureGrant/v1` | Authorizes exactly one minimized disclosure to one recipient for one purpose |
| `ComputeCapsule/v1` | Encrypted bounded task input/activation and compute ABI; no file/system read capability |
| `ComputeReceipt/v1` | Binds result status, executor and output digest to a capsule |
| `ArtifactGrant/v1` | Authorizes one signed model revision/manifest; separate from user data |
| `ConformanceReport/v1` | Standard evidence from a node implementation without sensitive contents |

## Performance Model

High performance is a pipeline, not a promise to execute every token remotely:

```text
verified cache -> local model -> local specialist -> approved private capacity
-> remote GPU/expert -> managed cloud fallback
```

Use the local device for context retrieval, policy, redaction, compression,
cache, encryption, orchestration and result merge. Use a remote GPU only for
bounded model compute when the expected quality/latency/cost policy justifies
it. On high-latency networks, do not split dense decoder layers token-by-token
across arbitrary peers; that amplifies WAN tail latency.

Required per-platform metrics: unlock latency, local retrieval latency, capsule
build time/bytes, transport p50/p95, remote compute p50/p95, local fallback
rate, memory, battery/thermal state where relevant, and verified cache hit rate.

## Safety Profile By Platform

| Platform | Trusted root target | Primary safety constraint |
|---|---|---|
| PC/edge | Secure Boot + TPM2 where available + OS keyring + immutable image | Do not let agent tools mutate immutable system root or export private records |
| Mobile | Verified Boot + hardware-backed Keystore/TEE/StrongBox where supported | No application-level implementation may claim system-level isolation before platform integration exists |
| Automotive | OEM secure boot/HSM plus domain separation | AI node remains in infotainment/telematics domain; never controls steering, braking, acceleration, restraint or safety ECU communications |

## Global Gates

1. Contract gate: canonical fixtures verify in Rust and Go.
2. Privacy gate: synthetic canaries in unrelated encrypted records never reach
   a remote capsule or telemetry.
3. Lock gate: after lock/logout, no new disclosure can dispatch until unlock.
4. Node gate: disabled node shares no compute/storage and publishes no service.
5. Update gate: signed/staged update health checks roll back safely on failure.
6. Automotive gate: simulation proves no route from AI/telematics process to
   safety-critical vehicle-control APIs; no road use is implied.
