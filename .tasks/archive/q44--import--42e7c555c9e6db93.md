# Task #q44

Imported from Completed

- [x] **Audit the public v4.4.0 distribution and close the release ledger** - public byte, MSI EULA, and website audits pass; all nine post-public Windows jobs passed; protected full/docs PR/main/idempotent checks and closure complete (needs #r44) (ms #v44) (owner codex) (done 2026-11-11) #q44
  - [x] Verify exact public asset inventory, digests, signatures, and latest-release identity
  - [x] Verify `report` and `tr300` lifecycle behavior from the published channels
  - [x] Record run IDs, public evidence, task closure, and final docs in a protected follow-up PR

TT;DR: Audit the exact public v4.4.0 bytes and lifecycle behavior, then close the tracked release ledger through a protected documentation PR. Publication prerequisite `#r44` is complete.

## Why
Public availability, updater discovery, asset integrity, signatures, and installed behavior are independent of workflow success summaries. Release closure needs exact external evidence.

## Scope
In scope: crates metadata/checksum/provenance, latest GitHub release identity and 34-asset inventory, digests/signatures, PATH-level `report` behavior from published channels, post-public smokes, homepage versionless continuity, task/milestone/docs/handoff closure, and follow-up PR CI.

## Plan
Freeze public metadata and asset inventory after `#r44`; verify exact bytes and behavior; update TESTING/MASTER_PLAN/agent guides/handoff/task ledger as applicable; merge the protected follow-up docs PR and confirm the idempotent crates workflow.

## Impact
Produces the durable acceptance record and closes the v4.4 milestone without overstating physical hardware gates already tracked elsewhere.

## Acceptance
**Functional bar:** the v4.4.0 baseline is complete and internally consistent, and exposes both commands through supported published install paths; complete v4.4.4 now supersedes it as latest.

**Evidence bar:** external public metadata, checksum/signature verification, lifecycle smokes, exact workflow IDs, and green follow-up PR/main gates.

**Gate ownership:** repository release policy.

## Verification
- [x] Public crates.io v4.4.0 is unyanked with expected checksum/provenance
- [x] Latest GitHub Release targets the immutable source/tag and has exactly 34 nonempty digest-bearing assets
- [x] Published install/update/uninstall checks prove both `report` and `tr300` behavior without duplicate ownership
- [x] Release ledger, task board, and handoff close through a protected green follow-up PR

## Status
Complete (2026-11-11). The v4.4.0 byte/license/website/lifecycle evidence remains
valid; v4.4.4 is now the complete latest public security distribution. Full
process CI 43154206746/proof 43154206867 and docs PR 44/main
CI 43154266882/43155508207/proof 43155508130 passed. The single TESTING.md receipt
closes this historical ledger without changing its published bytes or
claiming separate hardware/UAC acceptance.

## Activity
- 2026-08-25 23:01 — created as the final public-distribution and documentation qualification gate (agent: codex)

- 2026-09-24 — Public audit `target/public-v4.4.0-audit.json` verifies all 34 GitHub digests/sizes, 13 sidecars, eight aggregate checksums, six paired archives, source wrapper bindings, aliases, and latest/source identity.
- 2026-09-24 — Public MSI proof `target/public-v4.4.0-msi-proof.json` verifies complete license text and both command files in both editions. Downloaded Windows commands pass version/help/fast JSON/full ASCII checks.
- 2026-09-24 — Website 1.21.8 at `f137414f442e67bee5d3a79ad52e46bc84ab0e0f`, production `6652671791`, passed all four routes and actual Chrome MSI-before-EXE checks. Physical hardware/UAC tasks remain open.
- 2026-09-24 — Closure docs and new handoff prepared; protected PR, final Windows workflow, and follow-up main checks remain pending.

- 2026-09-24 — Post-public Windows `36087344916` passed all nine jobs. Publication task complete; only protected documentation follow-up checks remain.
- 2026-11-11 — Completed real full/docs qualification: corrected full main CI 43154206746 and proof 43154206867 pass; docs PR 44 CI 43154266882 and main CI 43155508207/proof 43155508130 pass with heavy work and OIDC skipped. Public v4.4.4 inventory/crate unchanged; one completion receipt, separate hardware tasks preserved (agent: codex).
