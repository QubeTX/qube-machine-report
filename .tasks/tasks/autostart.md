# Choose startup reports by terminal session

## Status

Full startup and Auto are implemented and verified in [draft PR 53](https://github.com/QubeTX/qube-machine-report/pull/53). The website changes are prepared in the local website branch `codex/tr300-session-aware-startup-docs`.

## Verification

- [x] Verify local graphical, SSH, text console, and unknown-session mode selection in automated tests.
- [x] Run the supported Windows, macOS, and Linux CI matrix.
- [x] Check the updated installation and startup guidance in a website build.

## Activity

- 2026-11-29: Added session-based startup selection, complete Full rendering, and matching documentation.
- 2026-11-29: Ran Windows CLI and native console checks. Tightened detection for forwarded displays and bounded reads of the account preference.
- 2026-11-29: [CI](https://github.com/QubeTX/qube-machine-report/actions/runs/46324401850) passed on Windows x64, macOS Intel and Apple Silicon, and Linux x64 and ARM64. Native Unix terminal fixtures verified Full output in a short window and Fast over a real SSH login with graphical markers. The website lint and production build passed locally.
