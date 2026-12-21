# Task #win

Imported from Completed

- [x] **Validate TR-300 on the Alienware Windows machine** - updater, functionality, hardware fields, hybrid topology, modes, save behavior, code page, and performance (ms #hw4) (done 2026-07-17) #win

TT;DR: Alienware Windows verification is complete, including the natural MSI update, functional/report checks, hardware fields, hybrid topology, code page, save behavior, and performance.

## Why

Direct operator order to continue Windows validation after the Mac session and prove that broad application functionality remained intact.

## Plan

Historical completed task; detailed evidence lives in TESTING.md and the canonical handoff.

## Impact

Supplies real Windows evidence for v4.1.0 and establishes the Alienware Core Ultra hybrid-topology fixture.

## Acceptance

Natural MSI update preserves path/registration/channel; reports and hardware fields are coherent; no duplicate active copy appears; runtime modes and performance meet expectations.

## Verification

- [x] Natural Global MSI update preserved Program Files path, registration, marker, and PATH without duplicates
- [x] Full/fast/table/ASCII/JSON/manual-save/code-page checks passed
- [x] Hardware evidence reports 6P + 10E, 16 physical, 22 logical cores and coherent system fields
- [x] Fast-mode median remained below the 1.5-second budget

## Status

Complete. See TESTING.md v4.1.0 release-candidate section for exact evidence.

## Activity

- 2026-07-17 23:59 — completed Alienware Windows validation and recorded evidence (agent: codex)
