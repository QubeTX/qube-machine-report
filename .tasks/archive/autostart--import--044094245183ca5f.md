# Task #autostart

Imported from Completed

- [x] **Choose startup reports by terminal session** - verified Full and Auto in the draft PR, with matching installation and startup guide updates (owner codex) (done 2026-11-29) #autostart

# Choose startup reports by terminal session

## Status

Full startup and Auto shipped in 5.1.0. See the [publication record](../../docs/agents/handoff/2026-12-01-v5.1.0-session-aware-startup.md).

## Verification

- [x] Verify local graphical, SSH, text console, and unknown-session mode selection in automated tests.
- [x] Run the supported Windows, macOS, and Linux CI matrix.
- [x] Check the updated installation and startup guidance in a website build.

## Activity

- 2026-11-29: Added session-based startup selection, complete Full rendering, and matching documentation.
- 2026-11-29: Ran Windows CLI and native console checks. Tightened detection for forwarded displays and bounded reads of the account preference.
- 2026-11-29: [CI](https://github.com/QubeTX/qube-machine-report/actions/runs/46324401850) passed on Windows x64, macOS Intel and Apple Silicon, and Linux x64 and ARM64. Native Unix terminal fixtures verified Full output in a short window and Fast over a real SSH login with graphical markers. The website lint and production build passed locally.
