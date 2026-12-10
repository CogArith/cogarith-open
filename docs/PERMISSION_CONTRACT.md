# Public permission contract (v1)

The permission judgement algorithm is private. This document is the **public,
auditable contract** an integrator compiles against: what is submitted, what comes
back, and what every reason code means. It does not describe how the private
pipeline reaches a verdict.

Source of truth: `cogarith-open/src/permission.rs`. Contract version:
`CONTRACT_VERSION = 1`.

## Input — `PermissionRequest`

| Field | Type | Meaning |
|---|---|---|
| `toolName` | `string` | Tool being requested; must match the authoritative tool catalog ([`TOOL_CATALOG.generated.json`](TOOL_CATALOG.generated.json)). |
| `args` | `serde_json::Value` | Passed through verbatim. This public layer never parses or interprets arguments; validation is private. |
| `riskLevel` | `low` \| `medium` \| `high` | Declared risk for this request. |

## Output — `PermissionDecision`

| Field | Type | Meaning |
|---|---|---|
| `action` | `allow` \| `confirm` \| `deny` | Three-way verdict state. |
| `reasonCode` | closed enum (below) | Auditable reason for the state. |
| `message` | `string` | Developer-facing, human-readable explanation. |

`PermissionDecision::is_consistent()` checks that `action` agrees with
`reason_code`'s public mapping. It is pure and usable on untrusted input.

## Closed reason-code vocabulary (v1, frozen)

`ReasonCode` has **no** `non_exhaustive`: clients may match it exhaustively. Adding a
variant is a breaking change and **must bump `CONTRACT_VERSION`**. There is no
`unknown` / catch-all code — an unrecognized code cannot be represented in v1.

| Variant | Wire name | Action | Public meaning |
|---|---|---|---|
| `Allowed` | `allowed` | `allow` | Request admitted. |
| `MissingScope` | `denied_missing_scope` | `deny` | A required permission scope is missing. |
| `HighRiskRequiresConfirm` | `confirm_required_high_risk` | `confirm` | High-risk operation needs explicit human confirmation. |
| `PolicyDenied` | `denied_by_policy` | `deny` | An explicit policy rule refused the operation. |
| `UnknownTool` | `denied_unknown_tool` | `deny` | Tool name not present in the authoritative catalog. |

## Boundary

- Public: request/decision shapes, three states, closed reason-code semantics, consistency check.
- Private: policy files, scope resolution, tool risk classification, the mapping from an internal verdict record to a reason code, and every judgement algorithm.

This mirrors the permission pipeline's internal `verdict/stage/reason/decision_id`
record without exposing it: the public reason code is the auditable transition
condition for each state change, the algorithm that selects it stays private.