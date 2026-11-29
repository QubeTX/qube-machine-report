# Choose startup reports by terminal session

## Status

Implemented Full startup and an optional Auto setting. The candidate and its platform checks are in [PR 53](https://github.com/QubeTX/qube-machine-report/pull/53).

## Verification

- [x] Verify local graphical, SSH, text console, and unknown-session mode selection in automated tests.
- [ ] Run the supported Windows, macOS, and Linux CI matrix.
- [x] Check the updated installation and startup guidance in a website build.

## Activity

- 2026-11-29: Added session-based startup selection, complete Full rendering, and matching documentation.
- 2026-11-29: Ran Windows CLI and native console checks. Tightened detection for forwarded displays and bounded reads of the account preference.
