# Task #perf55

Imported from Completed

- [x] **Ship faster TR-300 reports on Windows and Linux with the Mac improvements** (owner codex) (done 2026-12-13) #perf55
  - [x] Measure the workstation and check report accuracy on native runners
  - [x] Publish the verified crate, installers and documentation
  - [x] Upgrade the workstation Global MSI and verify both commands

# TR-300 cross-platform performance

TT;DR: Bring the M6 improvements to the release with faster Windows and Linux collection. Verify the installed command pair on the hybrid workstation.

## Why

Windows Fast starts unused CPU counters. Full can spend two seconds waiting for an unavailable optional encryption result. Linux serializes short helper calls and scans the system process list.

## Scope and impact

Keep CLI and JSON compatibility, trusted helper selection, missing readings, CPU and GPU sampling windows, and the current install channel. Separate native hosted Linux evidence from physical dual-boot hardware.

## Plan and acceptance

Compare alternating builds on Windows, exercise native Linux, Windows and Mac runners, qualify the protected release and update the existing Global MSI.

## Verification

- [x] Check both commands, report parity and performance against 5.4.2.
- [x] Verify native checks, crate provenance, installers, public downloads and live guides.
- [x] Confirm the registered version and compare both installed binaries with the public archive.

## Evidence

[Performance measurements](../../TESTING.md#v550--2026-12-13) and [publication evidence](../../docs/agents/handoff/2026-12-13-v5.5.0-performance.md).

## Status

Complete. The workstation has one Global MSI registration for 5.5.0. Both installed commands match the public x64 archive and passed Fast, Full and GPU tests.

## Activity

- 2026-12-13 — Fetched the Mac candidate from PR 63 and profiled the Windows release build. The CPU refresh took 327–351 ms in Fast. The BitLocker worker reached its two-second limit in both Full traces. (agent: codex)
- 2026-12-13 — Added Windows native Fast inventory, overlapped BitLocker with GPU sampling, reduced Linux subprocess work and applied the processor group and ARM64 name review findings. See TESTING.md for the initial comparison. (agent: codex)
- 2026-12-13 — Merged PRs 63 and 64, published 5.5.0, verified all 44 files and deployed the guide through homepage PR 41. The portable pair passed while the first two elevation prompts expired. (agent: codex)
- 2026-12-13 — With administrator consent, the installed updater upgraded 5.4.2 to 5.5.0. Verified the registration, executable hashes, shell behavior and update status. Median interactive startup fell from 254 to 79 ms in a fresh comparison. (agent: codex)
