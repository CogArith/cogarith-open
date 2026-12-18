# Governance

Who can do what in `cogarith-open`, how those roles are earned, and how decisions
are made. It is deliberately short: the project is small, and the goal is a
predictable process rather than ceremony.

## 1. Scope

`cogarith-open` is the public loading layer. The compute and scheduling core is a
separate, private repository and is **not** governed by this document. Nothing
here grants access to private code, weights, or infrastructure.

## 2. Roles

| Role | Can | Earned by |
|---|---|---|
| Contributor | Open issues and pull requests, comment on reviews | First contribution, no gate |
| Reviewer | Approve pull requests in the subsystems they own | Sustained merged contributions, plus maintainer nomination |
| Maintainer | Merge to `main`, cut releases, manage repository settings | Long-term ownership of a subsystem, plus maintainer consensus |
| Security Reviewer | Approve changes touching permissions, secrets, or the open-source boundary | Security background, plus maintainer nomination |

A role is listed only after the person accepts it. Being listed is an obligation
to respond, not a reward for volume.

## 3. Subsystem ownership

Review authority is per subsystem, not global. The subsystems map to this crate's
modules and to the Conventional Commit scopes used in `CONTRIBUTING.md`:

| Subsystem | Paths | Commit scope |
|---|---|---|
| loader | `src/loader.rs` | `loader` |
| format detection | `src/format.rs` | `format` |
| GGUF backend | `src/backend/gguf.rs` | `backend/gguf` |
| SafeTensors backend | `src/backend/safetensors.rs` | `backend/safetensors` |
| tokenizer | `src/tokenizer.rs` | `tokenizer` |
| permission contract | `src/permission.rs`, `docs/PERMISSION_CONTRACT.md` | `permission` |
| errors | `src/error.rs` | `error` |
| documentation | `docs/`, `README.md`, `llms.txt` | `docs` |
| CI and packaging | `.github/`, `Cargo.toml` | `ci`, `build` |

A subsystem may have no owner. The maintainers then review it collectively, and
the standing goal is to recruit an owner rather than let one person become the
bottleneck.

## 4. Decision making

- **Routine change** (a fix, a doc correction, a new test): one Reviewer approval.
- **Public API change**, or anything touching the open-source boundary: two
  approvals, at least one from a Maintainer or Security Reviewer.
- **Process change** (this document, `CONTRIBUTING.md`, the CI gates): maintainer
  consensus, announced in an issue for at least 7 days before merging.
- **Disagreement**: the Maintainer who owns the subsystem decides and writes the
  reason in the issue. Anyone may escalate to the maintainer group. The default is
  to keep the status quo rather than merge under dispute.

There is no committee and no vote. If the project outgrows this, this section
changes first and the change is announced.

## 5. Review expectations

- First response target: **72 hours**. A maintainer who cannot review says so and
  names an alternative.
- A review that says "LGTM" without reading the diff is not a review.
- A pull request that ignores `CONTRIBUTING.md` may be closed after one reminder.

## 6. Becoming a maintainer

There is no application form. An existing Maintainer nominates a contributor in a
public issue, and the nomination stays open for 7 days. Criteria:

- sustained contribution to one subsystem across at least two release cycles,
- review work that other contributors relied on,
- demonstrated care for the open-source boundary: no private detail leaked, no path
  dependency, no network access at load time.

## 7. Stepping down and removal

- Any role holder may step down at any time by saying so in an issue.
- A role is removed after 6 months of inactivity without notice, or immediately for
  a boundary violation: leaking private detail, adding a path dependency, or
  bypassing CI. Removal is decided by maintainer consensus and recorded publicly.

## 8. Not covered here

Funding and compensation are **not** described in this document. There is currently
no funding pool, and no contribution is tied to a payment. Sponsorship, if it ever
exists, does not create an investment relationship or any claim on the project.
