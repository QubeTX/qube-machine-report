# Qualify TR-300 on the M6 MacBook Pro

TT;DR: Test the managed 5.4.2 release and a local candidate against macOS on the physical Mac. Verify ordinary reports, opt-in sensor research and the existing install path.

## Status

Active. The candidate passes native Rust, physical hardware, terminal and managed-wrapper checks. Hosted qualification is pending.

## Verification

- [x] Compare both binaries and the release build against macOS, including PTY, save and latency checks.
- [x] Exercise managed-wrapper transaction fixtures and shell integration.
- [ ] Record temperature, fan and power research and native CI results.

## Activity

- 2026-12-10 — Verified the installed 5.4.2 pair, then built the baseline and candidate with Rust 1.95. Compared device-wide activity, physical hardware, terminal behavior and two batches of paired timings. The maintainer chose to retain the existing curl installer.
