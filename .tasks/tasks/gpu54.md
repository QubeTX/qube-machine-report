# Ship TR-300 5.4.1 GPU reporting and native Windows ARM64

## Status

The 5.4.0 crate and immutable tag are published. Its GitHub draft is private. The 5.4.1 installer correction is in progress on `codex/gpu54-windows-packaging`.

## Activity

- 2026-12-07 — Started implementation after hardware investigation and approval of native Windows ARM64 installers and compact GPU activity in ordinary reports.

- 2026-12-07 — Implemented the collectors and release producers. The two command names cross-linked for native Windows ARM64. Local Windows tests, cross-target Clippy and the documentation build passed. PR 59 started native hosted installer qualification. Homepage PR 37 has a passing preview build.
- 2026-12-07 — Native Windows ARM64 verified the Corporate custom upgrade folder, managed installation and SSH startup. The merged source passed CI and trusted publication. The tagged seven-target build created the private 24-asset draft.
- 2026-12-07 — Inspection of the assembled x64 Global MSI identified a new VC runtime dependency before publication. Stopped the 5.4.0 GitHub publisher and moved the Windows archive-payload correction to 5.4.1.

## Verification

- [x] Validate per-adapter diagnostics, short summaries, optional readings and startup speed.
- [ ] Qualify both native Windows architectures, installation channels and migrations.
- [ ] Publish the crate and complete distribution, verify public updates and deploy the command and download guides.
