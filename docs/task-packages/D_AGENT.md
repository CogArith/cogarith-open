# Agent D: Automotive Reference And Safety Isolation

## Ownership

Primary repository: create `automotive/` beneath `CogArith Mobile OS` unless
the program lead assigns a separate repository. Owned paths are that subtree,
its tests and documentation only. Agent D may read A1 fixtures but must not
modify shared schemas.

## D1: Automotive Threat Model And Domain Separation

**Depends on:** none. Parallel with A1/B1/C1.

Define an automotive reference architecture for an infotainment/telematics
Private Node. It is not an ECU controller and not a safety-certified vehicle
platform.

Requirements:

- Partition domains: safety-critical vehicle control, vehicle gateway, body,
  infotainment, telematics/connectivity and AI node.
- State an absolute one-way policy: Agent/LLM/P2P/cloud outputs cannot command
  steering, braking, acceleration, restraint, powertrain or safety ECUs.
- Treat CAN/CAN-FD, Automotive Ethernet, diagnostics and vehicle signals as
  explicitly brokered, allow-listed, read-only data sources in the AI domain.
- Identify safety/cybersecurity engineering obligations as OEM program work;
  do not claim compliance/certification without evidence.

Acceptance:

- A data-flow diagram and abuse cases show no direct route from AI process to a
  safety actuator.
- Documentation distinguishes simulation, reference code and production vehicle
  integration.

## D2: Automotive Private Node Reference

**Depends on:** A1, C1 and D1 merged.

Implement a host/simulation reference for an automotive Private Node using
Go for daemon concurrency and Rust for verified crypto/schema adapters where
appropriate. This is a safe use of Go routines: bounded worker pools,
`context.Context` cancellation, fixed queues and explicit backpressure.

Requirements:

- Local encrypted driver/profile/vehicle-preference space; no cloud browsing of
  this data.
- `ComputeCapsule` exports only task-minimized, consent/policy-approved data.
- Vehicle data adapter is replay/simulation-only and read-only; no socket/API
  that can transmit vehicle-control frames.
- Node sharing disabled while driving by default; use configurable parked/service
  state, thermal and connectivity gates.
- Add secure update design: signed bundle, staged A/B rollback, health report.

Acceptance:

- Simulated remote compute receives no unrelated synthetic driver/vehicle
  canary.
- Tests prove every vehicle-control request is rejected and no API offers a
  control-frame transmit method.
- Go race tests and Rust tests pass for touched code.

## D3: Automotive Assurance Simulation And Conformance

**Depends on:** A2, A3, D2 merged.

Build a deterministic assurance suite, not a road-driving feature.

Requirements:

- Fault simulations: remote peer timeout, malformed/oversized capsule,
  certificate/revocation failure, update failure/rollback, lock transition,
  network loss, thermal constraint and driving-state transition.
- Verify public `ConformanceReport/v1` generation with no PII/vehicle traces.
- Define performance bounds for infotainment AI and node sharing that preserve
  user interface responsiveness; do not claim real-time safety guarantees.
- Prepare OEM handoff checklist: target ECU/SoC, hypervisor/domain separation,
  HSM, secure boot, vehicle gateway policy, update ownership and incident
  process.

Acceptance:

- All fault cases fail closed or return to local/disabled behavior.
- The suite proves no dependence of any simulated driving-control decision on
  AI, remote compute or P2P availability.
