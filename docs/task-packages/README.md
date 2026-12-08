# CogArith Open Task Packages

These task packages coordinate four agents across the public compatibility
layer, PC OS, mobile OS, and automotive research track.

## Release Order

Release packages in this exact order. A numbered task is not started until all
listed dependencies are merged and its acceptance fixtures are available.

| Wave | Agent A | Agent B | Agent C | Agent D |
|---|---|---|---|---|
| 1 | A1 public private-node contracts | B1 PC OS platform inventory | C1 mobile hardware/security inventory | D1 automotive safety boundary |
| 2 | A2 public capsule verifier | B2 PC Private-Space integration plan | C2 mobile Private-Space provider | D2 automotive private-node reference design |
| 3 | A3 conformance suite/release policy | B3 PC node lifecycle integration | C3 mobile node lifecycle integration | D3 automotive simulation and assurance suite |

Read `00_PROGRAM_ARCHITECTURE.md` before starting any task. Each agent must
work only inside the paths assigned by its own package unless a shared-contract
change was approved first.

## Repository Roles

| Repository | Role | Modification policy |
|---|---|---|
| `cogarith-open` | Apache-2.0 public compatibility contracts, verifiers, conformance vectors and reference interfaces | All four agents read it; Agent A owns shared schema/API changes |
| `cogarith-os` | PC/edge immutable Fedora CoreOS reference image | Agent B owns implementation work |
| `CogArith Mobile OS` | Clean-room mobile research baseline | Agent C owns implementation work |
| automotive reference subtree created by D1 | Research-only automotive integration and assurance material | Agent D owns it; no vehicle-control integration |
| `COGARITH` | Private runtime, model artifact, routing, payment and Private-Space implementation | Read-only unless the program lead assigns an explicit private task |

## Mandatory Handoff

Every completed task supplies:

1. Changed paths and immutable contract/schema versions.
2. Commands run and their complete pass/fail result.
3. Security boundary affected and negative tests added.
4. Deployment/migration requirement and rollback point.
5. Metrics collected, if the task has a performance objective.
6. Open risks, assumptions, and work intentionally not performed.

Never claim that a skeleton, mock, interface, or simulation is production
hardware integration. Never add private parser details, model weights, keys,
credentials, routing algorithms, or customer data to `cogarith-open`.
