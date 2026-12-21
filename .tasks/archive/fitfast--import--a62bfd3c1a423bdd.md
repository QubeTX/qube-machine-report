# Task #fitfast

Imported from Completed

- [x] **Release adaptive fast reports and terminal settings** - TR-300 5.0.0 is public, the documentation is live, and the workstation upgrade is verified (owner codex) (done 2026-11-28) #fitfast
  - [x] Verify CLI aliases, viewport behavior, preferences, and uninstall confirmation
  - [x] Qualify the protected release and public assets
  - [x] Deploy production documentation and verify the workstation upgrade

# Adaptive fast reports and terminal settings

TT;DR: Release TR-300 5.0.0 with terminal-sized Fast reports and a per-account configuration menu.

## Scope

Both command names support the same report and maintenance options. The menu controls the interactive default and startup independently, manages auto-run, and uses the existing uninstall confirmation. Preserve scripted report formats and the installed upgrade path.

## Status

5.0.0 is public. The site is deployed and the Windows workstation is upgraded.
[Publication and deployment evidence](../../docs/agents/handoff/2026-11-28-v5.0.0-terminal-settings.md)

## Verification

- [x] Verify CLI, terminal sizes, menu persistence, and cancellation.
- [x] Prove exact release CI, crate publication, native installers, and public upgrade checks.
- [x] Verify production docs and the installed workstation version.

## Activity

- 2026-11-28: Implemented the CLI and configuration paths. Started local and hosted qualification.
- 2026-11-28: Completed release qualification and audited the published assets. Verified production documentation and the installed Global MSI upgrade.
