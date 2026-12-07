# Ship TR-300 5.4.0 GPU reporting and native Windows ARM64

## Status

Active on `codex/gpu-arm64-release`.

## Activity

- 2026-12-07 — Started implementation after hardware investigation and approval of native Windows ARM64 installers and compact GPU activity in ordinary reports.

- 2026-12-07 — Implemented the collectors and release producers. The two command names cross-linked for native Windows ARM64. Local Windows tests, cross-target Clippy and the documentation build passed. PR 59 started native hosted installer qualification. Homepage PR 37 has a passing preview build.

## Verification

- [x] Validate per-adapter diagnostics, short summaries, optional readings and startup speed.
- [ ] Qualify both native Windows architectures, installation channels and migrations.
- [ ] Publish the crate and complete distribution, verify public updates and deploy the command and download guides.
