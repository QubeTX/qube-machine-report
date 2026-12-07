# Ship TR-300 5.4.2 GPU reporting and native Windows ARM64

## Status

The 5.4.1 crate and all 44 GitHub downloads are public. Private Windows validation, native MSI/EXE upgrades, and public Mac and Linux checks passed. The public managed upgrade from 5.3.0 restored the old command and required the exact-tag PowerShell installer. The 5.4.2 correction and the remaining qualification are in progress.

## Activity

- 2026-12-07 — Started implementation after hardware investigation and approval of native Windows ARM64 installers and compact GPU activity in ordinary reports.

- 2026-12-07 — Implemented the collectors and release producers. The two command names cross-linked for native Windows ARM64. Local Windows tests, cross-target Clippy and the documentation build passed. PR 59 started native hosted installer qualification. Homepage PR 37 has a passing preview build.
- 2026-12-07 — Native Windows ARM64 verified the Corporate custom upgrade folder, managed installation and SSH startup. The merged source passed CI and trusted publication. The tagged seven-target build created the private 24-asset draft.
- 2026-12-07 — Inspection of the assembled x64 Global MSI identified a new VC runtime dependency before publication. Stopped the 5.4.0 GitHub publisher and moved the Windows archive-payload correction to 5.4.1.
- 2026-12-07 — PR 60 corrected Windows installer payloads and Corporate channel detection. Both native Windows CI jobs passed. Protected main passed CI, and the trusted publisher released the 5.4.1 crate from `8493402e860c44a9e57c115d98d76c12adf36549`.
- 2026-12-07 — All 44 public downloads matched the published digests. Native MSI and EXE updates passed on both Windows architectures. The managed updater lost receipt evidence after renaming the command. Started the fix-forward in `codex/gpu542-managed-updates`.

## Verification

- [x] Validate per-adapter diagnostics, short summaries, optional readings and startup speed.
- [ ] Qualify both native Windows architectures, installation channels and migrations.
- [ ] Publish the crate and complete distribution, verify public updates and deploy the command and download guides.
