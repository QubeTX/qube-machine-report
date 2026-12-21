# Task #macm6

Imported from Completed

- [x] **Qualify TR-300 on the M6 MacBook Pro** - physical hardware, sensors, curl lifecycle, latency and native CI verified (ms #hw4) (owner codex) (done 2026-12-10) #macm6
  - [x] Verify Mac GPU activity, CPU topology and report performance
  - [x] Exercise both commands and account settings on the physical Mac
  - [x] Record opt-in sensor findings and qualify the candidate in native CI

# Qualify TR-300 on the M6 MacBook Pro

TT;DR: Test the managed 5.4.2 release and a local candidate against macOS on the physical Mac. Verify ordinary reports, opt-in sensor research and the existing install path.

## Status

Complete. The physical Mac and the six native CI legs passed. See the [verification record](../../TESTING.md#m6-macbook-pro-qualification--development-candidate-2026-12-10) and [draft PR 63](https://github.com/QubeTX/qube-machine-report/pull/63).

## Verification

- [x] Compare both binaries and the release build against macOS, including PTY, save and latency checks.
- [x] Exercise managed-wrapper transaction fixtures and shell integration.
- [x] Record temperature, fan and power research and native CI results.

## Activity

- 2026-12-10 — Verified the installed 5.4.2 pair, then built the baseline and candidate with Rust 1.95. Compared device-wide activity, physical hardware, terminal behavior and two batches of paired timings. The maintainer chose to retain the existing curl installer.
- 2026-12-10 — Verified curl install, update and Complete uninstall in an isolated home. The physical Mac passed the settings and startup suite with Bash, Zsh, Fish and PowerShell. The candidate passed native Apple Silicon, Intel Mac, Linux and Windows jobs. [Full qualification](https://github.com/QubeTX/qube-machine-report/actions/runs/48710385822)
