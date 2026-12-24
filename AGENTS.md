# Agent Guide (AGENTS.md)

This file is the working guide for AI coding agents in this repository.
Use this file as the canonical source when `AGENTS.md` and `CLAUDE.md` differ.

Companion docs:
- [`CLAUDE.md`](./CLAUDE.md) — edit-time rules, proportionate development/review guidance, CI gates, code patterns.
- [`docs/architecture-decisions.md`](./docs/architecture-decisions.md) — canonical ADR ledger through 2026-11-11: cross-platform/product/output semantics, origin-preserving updates and reusable installer contract, v4 save/Mac trust and evidence boundaries, protected release/OIDC custody, `main` plus Actions runtime, toolchain/release policy, Windows accuracy/distribution/consolidation, thermals/battery/probe budgets, and install safety. Open this before undoing or revising a decision; it records context, rejected alternatives, consequences, evidence, and revalidation triggers.
- [`MASTER_PLAN.md`](./MASTER_PLAN.md) — what's shipped, what's pending, where to pick up next session.
- [`TESTING.md`](./TESTING.md) — manual cross-platform verification matrix + per-release verification log.
- [`docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md`](./docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md) — historical v4.4.4 publication evidence and completed process qualification.
- [`docs/agents/handoff/2026-07-14-002-v4-release-and-personal-fleet-continuation.md`](./docs/agents/handoff/2026-07-14-002-v4-release-and-personal-fleet-continuation.md) — historical v4 release ledger, enforced Mac freeze, and personal-fleet continuation.
- [`docs/agents/handoff/2026-07-14-001-macos-hardening-alienware-continuation.md`](./docs/agents/handoff/2026-07-14-001-macos-hardening-alienware-continuation.md) — historical Mac/shared implementation checkpoint.

Last verified against source: 2026-12-13

TR-300 **5.5.0** is the public GitHub release and unyanked crate at `cd3c58bfc26a429b0ca1be8cee67fbce7d00c98a`. GitHub release `480172932` has 44 assets. [5.5.0 publication record](docs/agents/handoff/2026-12-13-v5.5.0-performance.md)

The historical security release was **v4.4.4**,
immutable source/tag `9f5110a3e8665f5fa2eb2e1744778c8025dc241f`. Public release
`441625880` became latest at `2026-11-11T12:29:18Z` with exactly 34 audited,
nonempty assets. PR #39 head `ab014dfc81327ab7a2b3fc0051b2de129db07b70`
passed CI `43005013711` and Release plan `43005012888`; exact-main CI
`43006272757` and automatic trusted-OIDC publication `43006272686` passed.
The crate checksum is
`bb22808f4434aadc6c70f19605619d7ecb6f74b75b4c1c182662c28d823d138f`.

Release `43007443270` attempt 3 passed 13/13 jobs; Windows assembly
`43015387367` passed 3/3, private Windows validation `43015777726` passed
16/16, and macOS `43015387253` completed all 12 jobs through attempt 6.
Post-public Windows validation `43030855472` passed 9/9. Native macOS CI
provided the signing/notarization evidence; the public-byte audit bound those
proofs to the exact published bytes. Hashes/sizes, 13 sidecars, eight aggregate
checksum entries, six paired archives plus source, managed-wrapper bindings,
anonymous latest wrapper URLs, homepage HTTP 200, and Windows binary smokes
passed. Both `report` and `tr300` retain the full CLI, and both Windows MSI
editions retain the complete PolyForm license.

Publication and process qualification are complete. PRs #42/#43 deployed the
reviewed CI changes and passed full main validation plus the read-only
existing-version proof. Record-only PR #44 then passed on the PR in 18 seconds
and on main in 25 seconds, with three jobs and no native builds or installer
tests. Registry follow-ups skipped package validation and OIDC publication.
The single receipt in [TESTING.md](TESTING.md) closes `#cif`, `#sec35`, `#q44`,
and milestone `#v44`. Public v4.4.4 bytes are unchanged. Personal hardware/UAC
acceptance remains open under `#hw4`; see the
[publication handoff](docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md).

v4.4.4 fixes completed native-version verification in the managed PowerShell
wrapper. Pre-tag CI now exercises the actual paired command payload under
PowerShell 7 and Windows PowerShell 5 after the release build. CI reuses the
pinned audit tool through a protected-main-written cache but runs the advisory
audit on every invocation; caching never substitutes for a gate. PR #40 was a
closed, unmerged diagnostic: an Intel probe recorded Apple CloudKit connection
loss while identical files passed other calls, then the unchanged original
Intel job passed. All required native/public jobs completed without merging
the diagnostic or cutting another version. Apple builders remain pinned to
`macos-15` / `macos-15-intel`.

Historical v4.4.0 source/tag `f49d50a256842ac6c677d1c743c553b3dd92717f`
and public 34-asset release `396235243` remain the preceding complete
baseline. v4.4.1, v4.4.2, and v4.4.3 tags/crates remain immutable; the
v4.4.2 private draft `441328198` and v4.4.3 private 30-asset draft
`441480713` remain historical and private. v4.4.3 source/tag
`452d60f33174b9c7f9e282fcafed0ee05072e8ea` passed both native Mac lifecycles
but stopped Windows acceptance on the version-probe defect fixed in v4.4.4.

## Task management system

Write task descriptions, comments, results and local check-ins and checkouts in plain English. Use `agent evidence` for technical details. Comment on discoveries, setbacks and fixes. Finish with the problem, how you investigated, the solution, what changed and what passed. Before a requested commit, use `node .tasks/board-server.mjs agent handoff [ID]` and include related tracked records and archives. Leave unfinished tasks open with the next step.

Keep tasks and check-ins in the background. Without a project hook or account launcher, run `node .tasks/board-server.mjs session` once when work starts. Open once on request with `node .tasks/board-server.mjs ensure --open`. Use `node .tasks/board-server.mjs agent auto-open on|off` only when asked to change the local preference for this project (default off). Use `agent checkins [ID]` to read local updates. Use `node .tasks/setup.mjs` for updates. [Agent guide](https://github.com/RealEmmettS/shaughv-tasks/blob/main/AGENT-QUICKSTART.md)

This repo uses the SHAUGHV `tasks-*` system locally. The board source of truth is
`.tasks/TASKS.md`; milestones live in `.tasks/MILESTONES.md`, and tasks join one with an
`(ms #id)` tag. Each task's handoff lives at `.tasks/tasks/<id>.md`; keep its `## Status`,
`## Activity`, and `## Verification` current while work is active.

Use indented checkbox subtasks for small required steps visible in the dashboard, with
indented description lines when needed. Keep reasoning, implementation sequence, impact,
acceptance, and resume context in the parent detail file. Large dependent work is a separate
top-level task linked with `(needs #id)`. A task cannot complete over unchecked subtasks or
open verification items, and a milestone cannot complete over open child tasks.

Never put secrets in board or memory files; use environment variables, the OS keychain, or
`.tasks/secure/`, which is gitignored. Resolve the live board from
`.tasks/.board-server.json` and verify its root rather than assuming a port. Relevant skills:
`tasks-start`, `tasks-create`, `tasks-management`, `tasks-update`, `tasks-memory`,
`tasks-boards`, and `tasks-remove`.

### Skill routing and current guidance

Use `/tasks-start` to initialize, repair, upgrade, relaunch, or resume the board.
`/tasks-create` is the preferred way to add a well-formed milestone, task, or proper
dashboard-visible subtask; `tasks-management` is the format and completion contract.
Use `/tasks-update` to upgrade and reconcile the existing board, sync/triage current
work, and refresh memory. `tasks-memory` governs that memory, `tasks-boards` governs
live-server identity, and `/tasks-remove` decommissions the system. As work changes,
keep `.tasks/TASKS.md` plus each Active task's `## Status` and `## Activity` current.

Setup checks stable GitHub releases. Use the returned `update.skills` directory
when present, otherwise use `.agents/skills/`. Run `node .tasks/setup.mjs --offline`
to skip the release check. For recovery see `.agents/skills/tasks-start/references/updates.md`.

## Project Snapshot

- Project: TR-300, a standalone Rust machine-report CLI
- Cargo package name: `tr300`
- Library import path: `tr300`
- Current crates.io / complete GitHub distribution / working manifest:
  `5.5.0` / `5.5.0` / `5.5.0`. The 5.4.1 release shipped the GPU command and native Windows ARM64 installers. Its public ARM64 upgrade job stopped at the 5.3.0 managed updater. [5.4.1 publication record](docs/agents/handoff/2026-12-07-v5.4.1-gpu-publication.md)
  Historical v4.4.0 qualification: CI `36084969867` and crates `36084969841` attempt 2,
  Release `36085847270`, Windows `36086249950`, private validation
  `36086484931` attempt 2, and Mac publication `36086249996` passed.
- Prior v4.3.12 distribution ledger: working manifest was `4.3.12` (battery hardening, Windows
  full-mode latency, thermal reporting, and Windows/Apple release-bootstrap
  repairs). PR #14
  merged as `2f997d2e1a1dac764ca170abd0c227264858a8c9` after its exact head passed
  local, hosted, security, review, and benchmark gates; exact-main CI run
  `32766014047` passed all 19 jobs. Publisher PR #17 merged as `c788029d`;
  exact-main CI `32794371259` and automatic trusted-OIDC run `32794371283`
  published exact unyanked v4.3.0 with `trustpub_only=true`. Its immutable tag
  stopped before draft creation in Release `32795846831` when a guard rejected
  the official cargo-dist installer's normal NTFS hard-linked alias. PR #18
  fixed that path at exact head `4979636`; PR CI `32799513518` passed 20/20 and
  Release plan `32799513464` passed. It merged/tagged as exact
  `07e0e3ae265eb70856eb5ee0602beb11850ea00d`; exact-main CI `32800131846` and
  automatic trusted-OIDC run `32800131893` published exact unyanked v4.3.1.
  Native credential preflight `32800830054` passed, and tagged Release
  `32800944635` passed all six platform builds, but both checkout-free Apple
  signers failed before signing/upload because macOS system Bash 3.2 rejected
  Bash-4-only `declare -A`/`mapfile`. PR #19 fixed that boundary and merged as
  `c246ded23a93f8c383498989a334268442ec2e57`; exact-main CI `32809616793`,
  automatic trusted-OIDC crates run `32809616807`, and native preflight
  `32810343902` passed. Tagged Release `32810420213` built all six targets, but
  both Apple signers rejected cargo-dist 0.31.0's valid two-LF raw checksum
  sidecars before credential use. PR #20 then fixed the checksum producer
  contract and merged as exact
  `cf1ac838ac582569bb7d3ea2c76b5773b44a4083`; exact-main CI
  `32814328977`, automatic trusted-OIDC crates run `32814329178`, and native
  preflight `32815263338` passed. Tagged Release `32815338720` built all six
  targets, but both Apple signers rejected cargo-dist's safe full POSIX mode
  encoding (`040755`/`0100755`/`0100644`) before credential use. PR #21 fixed
  that boundary at exact head `a631e971786682bc823b3351e4cf3a569afe491f`;
  PR CI `32819974330` and Release plan `32819974234` passed. It merged as exact
  `ed22545e444f968296d5a34cbc27a0a205e92ae0`; exact-main CI `32820725614`,
  automatic trusted-OIDC crates run `32820725583`, and native preflight
  `32821497928` passed. Crates.io serves exact unyanked v4.3.4 with checksum
  `b74d1aec64b44f5f7f56d284dcb89dd44f1d6b2aa18400e49adb2acb27cbd304`.
  Tagged Release `32821575317` passed its plan, all six platform builds, both
  Apple signer/notary jobs, and global artifacts, then the uncredentialed
  24-asset preparation failed closed when its jq filter indexed a boolean as
  the release manifest. Host and every downstream workflow skipped; no draft
  exists. PR #22 exact head `f9aac4f7e4601402e34c0959f790d587bdabab76`
  passed CI `32823394621` and Release plan `32823394660`, then merged as exact
  `42879b4af0699148aea46a841e76aa5fc1673786`. Exact-main CI `32823922777`,
  automatic trusted-OIDC crates run `32823922726`, and native preflight
  `32824834401` passed. Crates.io serves exact unyanked v4.3.5 with checksum
  `a5facb0b31419f128e85f74c8636bf134388212b68937bf795bf498924c99032`.
  Tagged Release `32824925889` passed through exact 24-asset preparation and
  created private draft release `376242296`, then the host failed because
  GitHub's by-tag endpoint returns 404 for drafts. Announcement and every
  downstream workflow skipped; the correct 24-asset draft remains private.
  PR #23 exact head `ebb4f76a87b7d3eaea7970dce9cb35c68332723c` passed Release
  plan `32829236145` and CI `32829236226`, then merged as exact
  `9ab392f4df56aa8824f5a8627f940eaee0b62b44`. Exact-main CI
  `32830286853`, automatic trusted-OIDC crates run `32830286932`, and native
  preflight `32830369613` passed. Crates.io serves exact unyanked v4.3.6 with
  checksum `4ebfb22c54355c489f48f79aa5a6bd5a72f3fc0a7285201885957081ce1bd427`.
  Tagged Release `32831292249` passed its plan, all six builds, both Apple
  signer/notary jobs, global artifacts, and exact 24-asset preparation. Host
  job `97751759346` created exact private draft `376283574`, then failed after
  draft validation because default `sha256sum` writes `tr300-installer.sh` as
  field two while the managed-installer lookup required
  `*tr300-installer.sh`. Announcement and downstream workflows skipped.
  PR #24 exact head `eebce78cb0e62efce1e9d70ec20068316f5c36d5` passed Release
  plan `32833632174` and all 20 CI jobs in `32833632116`, then merged as exact
  `b9aa12850720b49c120c6465cefd094a843c5fc4`. Exact-main CI
  `32834399658`, automatic trusted-OIDC crates run `32834399800`, and native
  preflight `32835377627` passed. Crates.io serves exact unyanked v4.3.7 with
  checksum `225ccf12c8b1d844f74ffe18ac8164ee4fc3cbe96214e3b864f9606ddbd5554c`.
  Tagged Release `32835470143` passed all 13 jobs and created exact private
  24-asset draft `376309349`. The automatic Windows and macOS workflow-run
  source resolvers then failed in runs `32835918254` and `32835918239`: their
  read-only GitHub tokens do not have push access, so GitHub's authenticated
  release collection omits private drafts and both resolvers deterministically
  saw zero matching releases. Every downstream build/publication job skipped;
  the exact draft remains private. Exact main and tag v4.3.8 resolve to
  `0b726a854666ed73e42fda675645a097fa887824`; exact-main CI `32842065507`
  passed 20/20 and automatic trusted-OIDC run `32842065501` published exact
  unyanked v4.3.8 with checksum
  `f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`.
  Native preflight `32842865442` passed. Tagged Release `32842969776` passed
  all 13 jobs and created exact private 24-asset draft `376357745`. Automatic
  macOS run `32843468883` then failed deterministically in uncredentialed
  prepare job `97787965884`: the trusted freezer emitted its intended six-file
  Apple/source inventory while its consumer still required four archive files.
  Automatic Windows run `32843468892` failed deterministically in build job
  `97787896541` at `Install the pinned official Inno Setup 6.7.3` because
  `gh release verify-asset` had no `GH_TOKEN` after build-job hardening. Both
  publishers skipped; the draft stayed private at exactly 24 assets and
  nothing became public. v4.3.9 repaired both boundaries, passed exact-main CI,
  OIDC publication, native preflight, Release 13/13, and Windows assembly; its
  exact draft reached 30 assets. macOS run `32850002313` then stopped before
  Apple credential use because its checksum-name comparator depended on locale
  ordering. Private Windows validation `32850359079` passed every case except
  the Global MSI/EXE live-image worker, which could not fetch an anonymous
  exact-tag asset while v4.3.9 remained private. v4.3.10 repaired both defects,
  published its exact crate, passed Release/Windows/private validation, and
  reached exact private 30-asset draft `376446284`. macOS run `32856291645`
  signed/notarized both artifacts, then stopped because the native harness
  expected PackageKit to repeat the preinstall script's human message. PR #28
  repaired only that assertion and merged as `e55c71b`. v4.3.11 then passed
  exact-main CI/OIDC, native preflight, Release, and Windows assembly and
  reached exact private 30-asset draft `376514152`; its signed/notarized Mac
  package passed the managed-install rejection before both native jobs failed
  only while removing a fixture from root-owned `/Users` without privilege.
  v4.3.12 carried the unchanged product and installer policy plus that narrow
  test-cleanup repair through the normal automated chain. Exact source/tag
  `19246b76f39c53340e6be62a332cedca9bca766c` passed exact-main CI/OIDC,
  native preflight, private 24-to-30 asset assembly, private Windows
  validation, native Intel/Apple Silicon PKG lifecycles, macOS-only 34-asset
  publication, post-public Windows/updater validation, and public smokes.
  No production updater custody is weakened. Never move, delete, reuse, or
  rerun an immutable v4.3.0 through v4.3.11 tag unchanged.
  v4.3.12 is the prior complete public GitHub distribution with exactly 34
  nonempty stable-name assets; v4.2.2 remains the prior complete baseline.
  The v4.3 candidate's Linux thermals select the hottest valid sensor
  deterministically, honor hwmon fault state, and include `soc_thermal`;
  Windows exposes NVIDIA GPU temperature only through mode-bounded
  `nvidia-smi`, with CPU temperature absent/JSON `null`; macOS exposes no
  thermals. Linux battery hardening recognizes `*_avg` and valid signed
  current/power readings, but does not prove the source of the historical Pi
  "30%" report. Seven alternating Windows full runs per version produced
  medians of 5146.9 ms versus 2120.2 ms (~3026.6 ms, 58.8%, 2.43×); 11
  alternating fast runs per version at 257.3 ms versus 260.4 ms (+1.2%) are
  background-level and carry no gain claim.
  v4.2.2 passed exact-SHA CI/crates, signed archives, every Windows package and
  transition job, and universal PKG/compatibility-DMG sign/notary/install/
  update/uninstall gates on native Intel and Apple Silicon. It fixes the
  immutable v4.2.1 finding that strict Mac ownership rejection happened after
  payload installation by using a signed `preinstall` probe, and separates the
  current Windows asset contract from historical baseline requirements.
  Alienware public-binary functionality/hardware validation is real evidence;
  its natural Global MSI remains v4.1.3 until the user completes the final
  v4.2.2 UAC ceremony.
  AMD64 Linux laptop and Raspberry Pi 4 live verification remain open. The
  major v4 boundary
  is required because public Rust records gained fields and collector helpers
  changed signature; the CLI and additive schema-v1 JSON stay compatible.
  Changed public records are `#[non_exhaustive]`.
  v4.3 release hardening supersedes only the automatic managed-to-PKG Mac
  transition: native Intel/ARM runners proved a failed `postinstall` can leave
  the new payload behind. The candidate direct PKG therefore rejects standard
  managed evidence (`~/.cargo/bin/tr300` or
  `~/.config/tr300/tr300-receipt.json`) in every `/Users` home, including
  dot-prefixed unregistered residue, plus all eligible local Directory Service
  homes during `preinstall`, independent of console or launch environment. Each
  `/Users` itself and every fixed parent level must be real listable directories
  before absence is accepted; the scan is non-recursive. It uses the pre-macOS-12 plist-reader
  contract and accepts only the current system volume (`/`). It ships no
  `postinstall`/migration helper.
  A managed user must first refresh through the managed installer, then run
  receipt-aware Complete uninstall before switching to PKG. PKG-to-managed
  remains supported.
- Previous v4.3.12 fully published distribution state: release source/tag
  `19246b76f39c53340e6be62a332cedca9bca766c` passed exact-main CI, trusted-OIDC
  crates publication, all Windows packaging/transitions, and the native
  Intel/ARM universal direct-PKG/legacy-DMG workflow. The public v4.3.12 release
  has 34 nonempty stable-name assets whose digests and versionless `latest`
  entrypoints were audited against the immutable bytes. The live homepage at
  `https://reports.qubetx.com/` already uses those versionless links; exact
  evidence is in `TESTING.md` and the current handoff.
- MSRV: `1.95` (declared in both `Cargo.toml` `rust-version` AND `rust-toolchain.toml` `channel` — the two-place pin is required; see "Toolchain pinning" below)
- Binary name: `tr300`
- Packaged full command alias: `report` (`report.exe` on Windows), installed
  beside `tr300` by every v4.4+ distribution. `--install` configures optional
  shell auto-run; the command itself does not depend on a shell profile.
- License: PolyForm-Noncommercial-1.0.0
- Repo: `https://github.com/QubeTX/qube-machine-report`
- Default branch: `main` (renamed atomically from `master` on 2026-07-17;
  `origin/master` no longer exists)
- Actions supply-chain runtime: every external action is pinned to a reviewed
  40-hex commit. Checkout jobs use `actions/checkout` v6.1.0 (Node 24) with
  read-only GitHub authorization and persisted checkout credentials disabled.
  Fresh Apple signers and GitHub Release asset publishers deliberately have no
  checkout. The crates publisher checks out only the exact SHA under read-only
  authorization before OIDC and executes no package code while the publish
  token exists. Do not restore mutable action refs or the Node 20-based v4
  checkout.
- Release tooling: cargo-dist `0.31.0`

The crate exposes:
- the canonical binary in `src/main.rs`
- the full command alias in `src/bin/report.rs`
- a library in `src/lib.rs`, including `generate_report()`, `generate_report_with_config()`, `format_bytes()`, `CollectMode`, `SystemInfo`, `Config`, `AppError`, and `Result`

Keep both executable entry points and the library working when refactoring.

For v4 migration notes, distinguish Rust source compatibility from CLI/JSON
compatibility. Direct external struct literals or exhaustive patterns over
the crate's public collector/config/CLI/error records and enums must adapt to
non-exhaustive types; the high-level collection/report APIs and existing JSON
keys remain available. The exact v4 boundary includes `Action`, `Cli`,
`CollectMode`, `CommandTimeout`, all public collector information records,
`Config`, `OutputFormat`, `BoxChars`, `AppError`, `UninstallOption`,
`MigrateOptions`, and `MarkdownSaveOutcome`.

## Repository Map

```text
.claude/
  settings.local.json         # Claude Code local output style setting

.github/workflows/
  ci.yml                      # cross-platform Rust/speed/audit/dist/bootstrap/workflow gates
  crates-publish.yml          # automatic exact-main push/CI-gated trusted-OIDC crates.io publication
  release.yml                 # cargo-dist builds + fresh private-draft publisher
  windows-installers.yml      # adds eight x64/ARM64 installers and their checksums
  windows-installer-validation.yml # exact-byte pre-public matrix + public updater smoke
  macos-installer.yml         # native Apple gates and sole 44-asset final publisher

docs/
  agents/handoff/              # tracked cross-machine continuation records
  architecture-decisions.md   # long-form rationale for MSRV policy, Windows accuracy patterns, etc.
  thinking/                    # tracked release/design reasoning canvases

rust-toolchain.toml           # rustup pin (channel = "1.95", rustfmt + clippy components) — see "Toolchain pinning"

man/
  tr300.1                     # generated man page

src/
  cli.rs                      # clap CLI definition shared by main.rs and build.rs
  main.rs                     # binary entrypoint and action dispatch
  bin/report.rs               # forwards all arguments to the exact adjacent tr300
  lib.rs                      # public library exports and helpers
  config.rs                   # config flags, widths, box char sets
  error.rs                    # AppError + Result alias
  report.rs                   # table/JSON/markdown report generation
  update.rs                   # self-update flow
  migrate.rs                  # hidden Windows cross-install cleanup action
  render/
    mod.rs
    table.rs                  # fixed-width table renderer
    bar.rs                    # percent bar renderer
  collectors/
    command.rs                # subprocess timeout helper for optional probes
    mod.rs                    # SystemInfo aggregate + parallel collection pipeline
    os.rs
    cpu.rs
    memory.rs
    disk.rs
    network.rs
    session.rs
    platform/
      mod.rs
      linux.rs
      macos.rs
      windows.rs
  install/
    mod.rs
    prompt.rs                 # interactive uninstall menu/confirm
    shared.rs                 # marker parsing, atomic write, backup helpers
    unix.rs                   # bash/zsh profile edits
    windows.rs                # PowerShell profile edits

tests/
  integration.rs

scripts/
  sign-notarize-macos.sh       # fail-closed Developer ID + Apple notary archive gate
  build-sign-notarize-macos-installer.sh # universal PKG/DMG data-only builder
  install-pinned-inno-setup.ps1 # official Inno 6.7.3 custody/installation gate
  test-release-workflow-provenance.py # executable resolver/security contract

wix/
  main.wxs                    # Global MSI packaging template (perMachine, system PATH)

wix-corporate/
  corporate.wxs               # Corporate MSI packaging template (perUser, no admin) — v3.15.0+, in separate dir so cargo-wix's wix/ scan doesn't bundle both into one MSI

inno/
  global.iss                  # Inno Setup script for Global EXE installer (perMachine) — v3.15.0+
  corporate.iss               # Inno Setup script for Corporate EXE installer (perUser) — v3.15.0+

build.rs                      # generates man/tr300.1 via clap_mangen
Cargo.lock                    # tracked for locked local checks and crates.io publishing
Cargo.toml                    # package metadata, dependencies, cargo-dist config
CHANGELOG.md                  # release history (technical)
HUMAN_CHANGELOG.md            # release history (plain-English mirror — see CLAUDE.md companion-changelog rules)
README.md                     # user-facing docs
```

## How The Program Works

### Runtime flow (`src/main.rs`)

1. Parse CLI args from `src/cli.rs` with `clap`.
2. Build `Config` up front so action commands can honor output/color settings.
3. Apply `--ascii` or automatic ASCII fallback when Unix locale is not UTF-8.
4. Apply `--json`, `--no-color`, `--no-elevation-hint`, and custom `--title`.
5. On Windows terminals, set console output code page to UTF-8.
6. Handle action flags or positional actions with early exit:
   - `--config` or `config`
   - `--update`
   - `--install`
   - `--uninstall`
   - `update`
   - `install`
   - `uninstall`
7. Choose collection mode:
   - `CollectMode::Fast` for `-f`, `--fast`, or `fast`
   - The account's default for interactive table reports without a save request
   - `CollectMode::Full` for other reports and as the factory manual default
8. Collect system data with `SystemInfo::collect_with_mode(mode)`.
9. Render with the adaptive startup layout for interactive Fast reports.
   Full startup and other reports use `report::generate(...)`.
10. Print to stdout.
11. Only when the CLI supplied `-r`/`--report`/`-s`/`--save`, save the full
    table as a collision-safe Markdown report in the OS Downloads directory and
    print the path or warning to stderr. Ordinary runs never call the writer.

Important ordering rule:
- Do not print Unicode box-drawing characters before `is_utf8_locale()` and Windows UTF-8 setup have run.

### CLI definition (`src/cli.rs`)

`src/cli.rs` is included by both:
- `src/main.rs`
- `build.rs`

Because `build.rs` uses `include!("src/cli.rs")`, `src/cli.rs` must use normal `//` comments rather than inner doc comments like `//!`.

Current supported flags:
- `--ascii` -> ASCII table + `#`/`.` bars
- `--json` -> JSON output
- `--install` -> configure the optional shell auto-run block
- `--uninstall` -> interactive uninstall path
- `--config` -> full-screen account settings. Left/Right cycles report modes in place. Enter opens choices, and Esc goes back.
  `TERM=dumb` uses numbered prompts. Complete removal uses the shared
  path-specific confirmation after the settings screen closes.
- `--update` -> self-update from GitHub releases
- `-t, --title <TITLE>` -> custom title
- `--no-color` -> disables update-flow ANSI styling
- `-f, --fast` -> fast collection and adaptive layout in interactive terminals
- `--startup` -> preview the configured startup report
- `-r, --report` with visible aliases `-s, --save` -> manually persist a full
  table Markdown report; conflicts with fast/JSON/action modes
- `--no-save` -> hidden backwards-compatible no-op; reports are not saved by default
- `--no-elevation-hint` -> suppress the optional Linux elevation footer

Current supported positional actions:
- `update` -> self-update from GitHub releases
- `install` -> configure the optional shell auto-run block
- `uninstall` -> interactive uninstall path
- `config` -> interactive account settings
- `fast` -> fast report
- `gpu` -> per-adapter diagnostics. Both command names accept `gpu --json`.
- `help` -> full command reference and examples, equivalent to `--help`

These are optional positional values, not clap subcommands. They intentionally
share the same dispatch paths as the legacy flags, and clap rejects mixed
actions such as `tr300 update --install`.

### Data pipeline (`src/collectors/mod.rs`)

`SystemInfo::collect_with_mode(mode)` runs collectors in parallel with `std::thread::scope`.

The scoped collector threads are:
- `os::collect(mode)`
- `cpu::collect(mode)`
- `memory::collect_with_mode(mode)`
- `disk::collect()`
- `network::collect_network_info(mode)`
- `session::collect(mode)`
- `platform::collect(mode)`

Thread panic behavior:
- Core collector thread panics are converted to `AppError::SystemInfo`.
- Platform collector panics fall back to `PlatformInfo::default()`.

After collection it:
- Selects one root/system volume (`/` or normalized Windows system drive), then
  the largest fixed volume, then a removable volume only when no fixed volume
  exists. It never sums potentially overlapping or unrelated mounts.
- Computes disk percent from allocated blocks and memory percent from each
  platform's explicitly named used-memory definition.
- Preserves virtualization as optional positive evidence. Absence stays `None`;
  it is not converted to `Bare Metal`.
- Builds final `SystemInfo` with the collection mode stored in `mode`.

### Fast mode (`CollectMode::Fast`)

Fast mode avoids slow subprocess-heavy checks and uses the adaptive renderer
for interactive reports. The `--startup` preview and automatic hooks use the
account's startup setting, which starts at Fast. Full prints the regular table.
Auto picks Full only with local graphical-terminal evidence, with SSH markers
taking priority. The interactive manual default starts at Full. Both preferences
are available through `--config`.
Exact skipped work varies by platform collector, so check
`src/collectors/platform/{linux,macos,windows}.rs` before changing fast-mode behavior.

v4.3 thermal/battery tripwires: Linux's pure-sysfs thermal scan runs in both
modes, chooses the hottest valid sensor deterministically within the preferred
class, treats unreadable/malformed fault state as a bad channel, and recognizes
`soc_thermal`. Windows may run `nvidia-smi` in fast mode only after NVIDIA
adapter detection and must use the collection mode's command budget; it does
not report a Windows CPU temperature because ACPI zone identity is not trusted.
macOS reports no thermals, and its `pmset` fallback requires an
`-InternalBattery-N` record. Linux battery corroboration includes `*_avg` and
valid signed current/power readings. Do not claim the historical Pi battery
source is known until physical sysfs evidence exists.

### Rendering flow (`src/report.rs`)

- `Config::format == OutputFormat::Table`: render fixed-width terminal table.
- `Config::format == OutputFormat::Json`: build a typed `serde_json::Value` and
  serialize it once.
- Full table mode calls `save_markdown_report(info)` only when the CLI supplied
  an explicit save alias. Normal full/fast/JSON runs perform no report-file write.

Table rendering is fixed width:
- Label column: 12 chars
- Data column: 32 chars
- Total row width with borders/spaces: 51 chars

`src/render/table.rs` uses `unicode-width` for display width. Use `UnicodeWidthStr::width()` or `UnicodeWidthChar::width()` instead of `.chars().count()` for visible terminal alignment.

## Output Format Details

### Table sections and row behavior

Rendered order:

1. Header block
   - top border
   - title
   - subtitle
   - top divider
2. OS section
   - `OS`
   - optional `EDITION`, `CODENAME`, `BUILD`
   - `KERNEL`
   - `ARCH`
   - optional `MODEL`
   - optional `BOARD`
   - optional `BIOS`
   - optional `BOOT MODE`, `DESKTOP`, `SESSION`, `DISPLAY`
3. Network section
   - `HOSTNAME`
   - optional `DEFAULT IP`
   - `SSH CLIENT` (`Not an SSH session` if none)
   - `DNS  IP 1..5` rows
   - `USER`
4. CPU section
   - `PROCESSOR`
   - `CORES`
   - optional `CORE TYPE`
   - GPU rows:
     - 1 GPU: `GPU`
     - 2-3 GPUs: `GPU 1`, `GPU 2`, `GPU 3`
     - 4+ GPUs: single `GPUs` row
   - optional `HYPERVISOR`
   - optional `MAX FREQ` or `REPORTED FREQ`
   - optional `CPU USAGE`
   - optional `CPU TEMP`, `GPU TEMP`
   - `LOAD/CPU 1m`, `LOAD/CPU 5m`, `LOAD/CPU 15m` bars when available
5. Disk section
   - `VOLUME`
   - `DISK USAGE` bar
   - `ZFS HEALTH` only when available
6. Memory section
   - `MEMORY`
   - `AVAILABLE`
   - optional `SWAP`
   - optional `RAM SLOTS`
   - `USAGE` bar
7. Session section
   - optional `LAST LOGIN`
   - optional `LOGIN ORIGIN`
   - `UPTIME`
   - optional rows: `LOGIN SHELL`, `TERMINAL`, `LOCALE`, `BATTERY`,
     `BAT HEALTH`, `ENCRYPTION`
8. Footer

Renderer behavior:
- Strings are padded/truncated to fixed display width with `...` ellipsis.
- Header text is centered and truncated when needed.
- Footer is single-line in current output via `render_footer()`.

Bar behavior (`src/render/bar.rs`):
- Percent is clamped to `0..100`.
- Filled cells are rounded from `(percent / 100) * width`.
- Table bars use width 32.

### JSON output shape

Top-level keys:
- `schema_version`
- `collection_mode`
- `elevated`
- `elevation_unlocks_more`
- `system`
- `os`
- `network`
- `cpu`
- `disk`
- `memory`
- `session`

Important implementation details:
- JSON is assembled through `serde_json::json!`; do not reintroduce manual
  punctuation/escaping. The compatibility `escape_json(...)` helper delegates
  to `serde_json` and is test-only in normal builds.
- Optional values are emitted as string literals or `null`.
- `--update --json` is a separate JSON shape implemented in `src/update.rs`.
- Existing `cpu.cores` remains the logical processor count for compatibility;
  `cpu.logical_processors` and `cpu.physical_cores` make the distinction explicit.
- Normalized `cpu.load_*` values mean percent of logical CPU capacity. Unix-only
  `cpu.load_raw_*` values mean runnable-queue average; Windows leaves both sets
  absent when it cannot establish time-windowed loads.
- `disk.used_definition`, `disk.available_definition`,
  `memory.usage_definition`, and `memory.availability_definition` are part of
  the accuracy contract. Do not change their meaning without an architecture
  decision and consumer review.
- Additive nullable/context keys also include OS build/codename/session uptime,
  boot/display details, default-route/SSH scopes, frequency provenance, root
  mount/filesystem, available/swap bytes, exact uptime seconds, and thermal
  readings (`cpu.temperature_c` / `cpu.gpu_temperature_c`, null when no
  trusted sensor answers).

## Collector Behavior By Module

### `os.rs`

Uses `sysinfo::System` static getters for:
- OS name/version
- kernel version
- hostname
- uptime seconds

Architecture defaults to `std::env::consts::ARCH` unless platform collection provides a richer value.

### `cpu.rs`

- Full mode refreshes CPU info with a short delay for stable usage values.
- Brand/frequency come from the first CPU entry.
- Logical cores come from `sys.cpus().len()`.
- Physical cores come from `physical_core_count`; failure remains unknown (`0`)
  rather than falling back to logical threads.
- Sockets:
  - Linux: sysfs physical package IDs, fallback locale-stable `lscpu`
  - Windows: native logical-processor API, fallback bounded WMI
  - macOS: `sysctl -n hw.packages`
  - otherwise: `None`
- Load averages:
  - Unix: `/proc/loadavg` first, then `libc::getloadavg`; retain raw queue
    averages and derive percent of logical capacity separately
  - Windows: `None`; one instantaneous usage sample must not be copied into
    1m/5m/15m windows
- Physical topology remains `0`/unknown when the OS cannot establish it; never
  relabel logical threads or vCPUs as physical cores.
- On Apple Silicon under Rosetta, CPU frequency is intentionally unavailable
  because the translated compatibility value is not a host measurement.

### `memory.rs`

Uses `sysinfo` memory/swap totals. Non-macOS used memory is
`total - operating-system-available`. macOS parses `vm_stat` and defines used as
active + wired + compressed; available is the exact total-minus-used complement.
The table/JSON/Markdown surfaces available memory and swap as well as the
definitions.

### `disk.rs`

Uses `sysinfo::Disks` for enumeration, then queries per-mount capacity with
`statvfs` on Unix or `GetDiskFreeSpaceExW` on Windows:
- mount point
- filesystem
- total/free/available/used (used = total - all-free; available is caller view)
- removable flag
- name

Skips disks with `total == 0`.

### `network.rs`

Machine/default-route IP:
- Windows: WMI/native default-route-aware platform batch, fallback `ipconfig`
- Linux: `ip route get 1.1.1.1` source, fallback `hostname -I`
- macOS: `scutil --nwi` primary address/interface, then `ipconfig`/route fallback

Client IP:
- from `SSH_CLIENT` or `SSH_CONNECTION`

DNS servers:
- Windows: default-route-aware platform WMI/native batch, fallback `ipconfig /all`
- Linux: `/etc/resolv.conf`, fallback `resolvectl status`
- macOS: `scutil --dns`
- de-duplicated, max 5

The module also contains legacy network interface collection using `sysinfo::Networks`.

### `session.rs`

Collects:
- username
- home dir
- shell
- cwd
- terminal
- last login
- optional login IP

Last-login strategy:
- Linux: `lastlog2`, fallback `lastlog`, fallback `last`
- macOS: `last`
- Windows: native WTS session APIs (`WTSQuerySessionInformation`); address
  parsing follows the `WTS_CLIENT_ADDRESS` family/layout contract

### `collectors/platform/*`

Adds OS-specific enrichments, some not currently rendered:
- virtualization/hypervisor signals
- GPU names
- architecture
- machine model
- CPU core topology where available
- motherboard, BIOS, and RAM slot details when elevated Linux `dmidecode`
  can provide them
- ZFS health in full mode where `zpool` is available
- shell and terminal details
- locale
- battery
- display resolution
- desktop/display server/edition/codename/boot mode metadata

Platform implementations:
- `linux.rs`: `/proc`, `lscpu`, `/sys` (including deterministic hottest-valid,
  fault-aware hwmon/thermal-zone temperatures with `soc_thermal`, plus hardened
  power_supply battery selection that accepts `*_avg` plus signed current/power
  readings), `ip`, resolver files, ZFS and elevated `dmidecode` commands where
  available. AMD64 laptop and Raspberry Pi physical verification remain open;
  fixture coverage is not physical proof of the historical Pi symptom.
- `macos.rs`: quick `sysctl`/`sw_vers`/environment/`pmset`/`ioreg` probes plus
  one full-mode `system_profiler` JSON snapshot for hardware, displays, power,
  and software. Under Rosetta it requests the native arm64 profiler slice, then
  falls back to translated output. It never surfaces serial/UUID fields. The
  `pmset` fallback requires an `-InternalBattery-N` record. No thermal
  collection (SMC requires unsafe IOKit or sudo).
- `windows.rs`: Win32 APIs and registry first, WMI/PowerShell fallbacks in full
  mode only. Per-adapter GPU readings can use the driver's D3DKMT temperature.
  The legacy aggregate GPU temperature comes from the hottest valid NVIDIA
  reading returned by a mode-bounded `nvidia-smi` query. CPU temperature is always
  `None`/JSON `null`; do not revive ACPI thermal-zone output without a reliable
  CPU-identity contract and a new architecture decision.

The v4.3 Windows benchmark records seven alternating full-mode runs per version
with medians of 5146.9 ms before and 2120.2 ms after (~3026.6 ms, 58.8%,
2.43×). Eleven alternating fast runs per version produced 257.3 ms and 260.4 ms
medians; the measured +1.2% is background-level, so documentation and tests
must not claim a fast-mode performance gain. PR #14 exact head `8f5919b` passed
the complete local, hosted, security, review, and benchmark gates before merge
as `2f997d2`; exact-main CI run `32766014047` passed all 19 jobs. These results
do not establish AMD64 Linux/Raspberry Pi physical acceptance.

Optional subprocess probes should use `collectors::command` timeout helpers.
Missing tools, timeouts, malformed output, and permission failures should
return `None`/fallback values silently rather than blocking or failing the
whole report. The helper drains stdout/stderr concurrently, caps captured
output under the shared 8 MiB budget, and terminates Unix process groups or a
best-effort Windows Job Object on timeout. Do not replace it with
`Command::output()` plus polling.

## Install/Uninstall System

Entry points in `src/install/mod.rs`:
- `install()`
- `uninstall()`
- `uninstall_complete()`
- prompt helpers re-exported from `prompt.rs`

`report` is a packaged executable that forwards every argument to the exact
adjacent `tr300`, including install, update, and uninstall. It preserves the
canonical help/version output, streams, and exit status without searching PATH
or invoking a shell. Native packages, managed installers, and Cargo install both
commands. Profile configuration is optional; `tr300 install` and `report install`
write only the guarded auto-run block. Rewriting an owned legacy block retires
its old `report` alias. Foreign aliases/functions remain untouched and may
shadow the packaged command; installation warns about detected conflicts.

### Interactive uninstall (`--uninstall`)

Prompt options:
- profile-only cleanup
- complete uninstall (profile + owned command payloads + exact matching
  cargo-dist receipt, when present)
- cancel

Complete uninstall requires explicit confirmation and shows every ownership
path before deletion. On Unix, it must preflight an exact managed receipt before
profile mutation and remove the owned `tr300`/`report` payloads and receipt
transactionally. A historical single-binary receipt does not authorize deleting
an unrelated `report` sibling; malformed, foreign, linked, or changing evidence
fails closed.
Do not bypass the prompt unless implementing a clearly requested
non-interactive variant.

### Shell integration

Managed wrappers configure the installing account after verifying both commands. Windows Global and the macOS PKG configure machine scope. Corporate packages require explicit opt-in. The startup renderer uses the visible viewport and prioritizes identity, power and the connected address in SSH sessions. Interactive Fast uses the same renderer. Full manual tables, redirected output, JSON and Markdown retain their output contracts.

Keep per-account opt-out, marker checks, profile ownership, atomic writes, idempotent repair, quiet scripted launches and per-terminal deduplication in sync across Bash, Zsh, Fish, PowerShell and Windows Command Prompt. See the implementation in `src/install/` for the current platform snippets.

### Managed installer contract (MIC-1)

Public installation guidance recommends the versionless managed wrappers:

- Windows: `irm .../tr300-installer.ps1 | iex`
- macOS/Linux: `curl .../tr300-installer.sh | sh`

The release workflow renders each wrapper with one exact tag/version plus the
SHA-256 of its corresponding raw cargo-dist script, and keeps those scripts
under the internal stable `tr300-dist-installer.*` names. A wrapper verifies the
downloaded raw script before execution; the shell wrapper supplies a private
system-backed `sha256sum` shim so cargo-dist cannot skip archive verification on
macOS. A wrapper first establishes and verifies its own managed install, then
converges only exact recognized prior ownership. Windows enumerates the fixed
TR-300 MSI UpgradeCodes/Inno AppIds and uses UAC only for machine-wide removal.
macOS removes a PKG only after receipt, root payload, per-file owner, path, and
Developer ID identity all agree. The direct PKG intentionally does not perform
the reciprocal cleanup: it rejects standard managed binary/receipt evidence in
  every `/Users` home (including dot-prefixed unregistered residue) plus all
  eligible local Directory Service homes before payload installation,
  independent of console or launch environment. It first proves `/Users`
  itself enumerable, then enumerates only the fixed
  parent levels and fails closed on symlinked, non-directory, or unlistable
  intermediates; it does not recursively traverse homes or discover arbitrary
  custom Cargo/cargo-dist/XDG locations, and
rejects non-root PackageKit target volumes. A managed user first refreshes or
reinstalls through the v4.3-or-later managed installer, runs receipt-aware
Complete uninstall, then launches the PKG. Before
cargo-dist mutates the managed path, each wrapper snapshots any prior
managed/Cargo binary and receipt; a failed native convergence restores that
snapshot and reports the surviving native owner.

`tr300 update` is latest-only and preserves the proven channel. A deliberately
launched fresh installer is authoritative user intent only inside its proven
platform transaction, including same-version or downgrade repair. A direct Mac
PKG refuses managed ownership instead of taking it over. Opposite-edition native Windows installers
stop before mutation and direct users to the managed PowerShell convergence
path; they do not cross scope behind Windows Installer. Raw `cargo install` is
advanced/unmanaged because Cargo has no TR-300 post-install hook. Ambiguous
evidence never causes deletion, and success requires the final binary and
durable ownership state to agree with no recognized shadowing copy.

## Self-Update System

`--update` is implemented in `src/update.rs`.

Behavior:
- fetches latest release from `https://api.github.com/repos/QubeTX/qube-machine-report/releases/latest`
- uses `ureq` with a 15 second timeout
- sends `User-Agent: tr300/<current version>`
- reuses a nonempty caller-provided `GITHUB_TOKEN` or `GH_TOKEN` for hosted
  release discovery without printing or persisting it; ordinary public updates
  remain unauthenticated
- strips leading `v` from release tags
- compares semver-like numeric components
- resolves the release once, then builds exact-tag asset/sidecar URLs with
  stable versionless filenames; public recovery remains `/releases/latest`
- detects one install channel and never crosses into another:
  - **Windows MSI/EXE:** scoped `InstallSourceGlobal` /
    `InstallSourceCorporate` markers, then the legacy marker; a missing marker
    is recoverable only from one unambiguous matching Add/Remove Programs
    registration and running path. Global/Corporate, MSI/EXE, and scope are
    preserved exactly.
  - **cargo-dist PowerShell/shell:** matching receipt plus recorded
    `install_prefix`; invokes the exact-tag installer through the same shell.
  - **Cargo:** current executable plus Cargo metadata; runs
    `cargo install tr300 --version <resolved> --force --locked`, with
    best-effort `rustup update stable` first when rustup exists.
  - **macOS PKG:** `/usr/local/bin/tr300` plus the
    `com.qubetx.tr300.pkg` receipt whose ID/version/scope, payload path,
    per-file owner, and Developer ID product identity match the running binary;
    verifies the direct PKG/sidecar, signature, notarization staple, and
    Gatekeeper install assessment, then waits for Apple Installer. Immutable
    v4.1.x clients still use the compatibility DMG; v4.2+ clients do not.
  - **unknown, conflicting, or portable:** no mutation; exact recovery guidance
    only
- records skipped/failed/blocked attempts but does not cross-fallback between
  channels
- downloads installer payloads/sidecars with explicit size caps into a private
  randomized staging directory that is explicitly removed on success or
  failure; cleanup failure is appended to the diagnostic. Checksum comparison
  detects corruption/mismatch but is not an independent signature because
  payload and sidecar share transport
- classifies likely antivirus/Group Policy/filesystem blocks during create,
  write, sync, or launch as `PolicyBlocked`, stops the fallback chain rather
  than making more write-heavy attempts, retains the current install, reports
  the official release/manual URL, and exits 2. Do not add a force prompt,
  atomic-backup bypass, or direct running-binary replacement fallback
- verifies the installed binary's `--version` before claiming success
- on Windows user-scoped Cargo, cargo-dist PowerShell, Corporate MSI, and
  Corporate EXE channels, atomically renames the running image to a randomized
  private sibling, installs/verifies the replacement at `tr300.exe`, restores
  the old image on strategy failure, and asks only the verified new binary to
  delete the backup after the old process exits. The hidden cleanup action
  accepts only an absolute same-parent numeric private name. Later updates
  preserve prior recovery files; only their verified-success transaction may
  schedule cleanup. Interrupted cleanup can leave a retained private backup.
- on Windows Global MSI/EXE, the non-elevated parent resolves and pins the
  exact channel/version, then uses native `ShellExecuteExW` `runas` with a
  returned process handle for one UAC prompt. The hidden worker accepts only
  `msi_global`/`exe_global`, a plain three-part version, matching origin, and a
  strict unused Program Files sibling; elevated, it performs the same rename,
  install, verify, rollback, and delayed-cleanup transaction. The parent stays
  alive and alone emits final JSON. Never replace this with a PowerShell
  elevation/quoting boundary or let the worker rediscover/switch channels.
- **Fresh-installer intent:** a manually launched installer is the user's newest
  channel choice. WiX removes the same-edition Inno product before MSI file
  installation; Inno enumerates/removes the same-edition MSI before Setup
  proceeds. Ordinary MSI UpgradeCode/Inno AppId upgrades stay within format.
  Cross-edition native Windows attempts stop before mutation. The managed
  wrappers provide the supported cross-scope/native convergence path. On Mac,
  an exact PKG may still transition to managed shell; the reverse transition
  requires receipt-aware Complete uninstall before the direct PKG runs. The
  direct PKG postinstall registers shell startup through its protected helper. Managed install state remains under its original owner. The
  hidden bounded `migrate-cleanup` never deletes the running install, toolchain,
  shared Cargo PATH, or Downloads. Current Windows native packages always use
  its mandatory `--strict` mode with no cleanup opt-out; a present cargo-dist
  receipt is validated before its binary is quarantined, and the prior pair is
  restored if strict cleanup cannot commit. Legacy direct calls without
  `--strict` retain the historical advisory behavior only for compatibility.

JSON mode:
- `tr300 update --json`, `tr300 --json update`, and `tr300 --update --json`
  print exactly one JSON object to stdout; child progress is stderr-only
- fields include `action`, `success`, `message`, `current_version`,
  `latest_version`, `update_available`, `install_channel`, `recovery_url`, and
  `requires_user_action` when applicable
- **Windows (v3.15.0+):** every response also includes a top-level `install_origin` field (`msi-global`, `msi-corporate`, `exe-global`, `exe-corporate`, `cargo-or-installer`, or `unknown`).
- successful updates include legacy `"method"` plus precise `"strategy"`
  (`msi_global`, `msi_corporate`, `exe_global`, `exe_corporate`, `cargo`,
  `installer_powershell`, `installer_pwsh`, `installer_curl`,
  `installer_wget`, or `mac_pkg`); `install_channel` is the stable
  launcher-independent channel identity
- failed updates include an `"attempts"` array with per-strategy diagnostics;
  `result` is `skipped`, `failed`, or `blocked`; every failed JSON response
  includes `manual_install_url`; a known installer channel also includes its
  immutable `exact_installer_url`, and a blocked response includes
  `official_releases_url`

Exit codes:
- `0`: success or already current
- `2`: failure, cancellation, ambiguity, or installer restart required

## Distribution And Release Methods

### Packaging model

Release automation uses cargo-dist and GitHub Actions.

### Enforced macOS archive signing and direct native PKG

v4.0.0 makes the Mac trust path explicit and fail-closed. In each publishing
Apple matrix job, `.github/workflows/release.yml` runs
`scripts/sign-notarize-macos.sh` after `dist build` and before cargo-dist
Post-build/upload. The script:

1. creates an ephemeral keychain and private work directory;
2. imports the Developer ID Application PKCS#12, resolves exactly one matching
   identity inside that keychain, temporarily adds that private keychain to the
   user search list, and signs by its certificate fingerprint so a duplicate
   display name in the login keychain cannot make signing ambiguous;
3. signs `tr300` with identifier `com.qubetx.tr300`, hardened runtime, and a
   trusted timestamp; immediately restores the original keychain search list;
   then verifies the embedded leaf-certificate fingerprint, authority, Team ID,
   identifier, runtime, and timestamp;
4. submits the exact binary to Apple Notary Service and requires `Accepted`;
5. repacks those exact signed bytes, regenerates the `.sha256` sidecar, patches
   the per-target cargo-dist manifest checksum, and verifies the sidecar; and
6. restores the original keychain search list from cleanup as a fallback and
   deletes the keychain and decoded credentials on every exit path.

The bare cargo-dist archives retain that Developer ID/notary contract. The
native installer path is `.github/workflows/macos-installer.yml` plus
`scripts/build-sign-notarize-macos-installer.sh`: it combines the two exact
tagged archives into one universal Mach-O, signs/notarizes it, and builds the
signed, notarized, stapled system-wide `com.qubetx.tr300.pkg`. The direct PKG is
the recommended native download and the v4.2+ updater payload because the PKG,
  not a DMG, owns `/usr/local/bin/tr300` and supplies the stable receipt. Its non-mutating `preinstall` refuses standard managed ownership and checks the startup payload destinations before placement. Its `postinstall` registers startup using the package-owned helper. A
  signed/notarized/stapled DMG containing the
byte-identical PKG is still published only so immutable v4.1.x updaters can cross
the transition; current clients never use that bridge.

Hosted packaging order is load-bearing. Read-only preparation jobs without Apple
signing credentials bind the exact Release run ID, attempt, repository,
tag/current-main SHA, artifact IDs/digests,
and fixed input inventories before any Apple secret is available. Fresh
`apple-signing` jobs have no checkout and execute only inline, reviewed system-
tool logic over those data-only artifacts. Xcode 16.4 architecture verification
must use `lipo <file> -verify_arch arm64 x86_64` in both the builder and
installed-binary gate. A second-hop `workflow_run` never inherits transitive
tag identity; every resolver peels the stable tag and rebinds the exact upstream
workflow ID/path/event/repository/SHA/attempt and Release target.

The protected `apple-signing` environment (main and immutable `v*` refs only)
uses these names; values are secrets and must never enter git, logs, tasks,
handoffs, or docs:

- secrets: `APPLE_CERTIFICATE_P12_BASE64`,
  `APPLE_CERTIFICATE_PASSWORD`,
  `APPLE_INSTALLER_CERTIFICATE_P12_BASE64`,
  `APPLE_INSTALLER_CERTIFICATE_PASSWORD`, `APPLE_API_KEY_P8_BASE64`,
  `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID`;
- variables: `APPLE_SIGNING_IDENTITY`, the full Developer ID Installer common
  name in `APPLE_INSTALLER_SIGNING_IDENTITY`, and `APPLE_TEAM_ID`.

The one-time Apple secret migration completed on 2026-08-24. Native Apple
Silicon and Intel preflights proved both Application/Installer certificate
import/signing plus read-only notary authentication from environment secrets;
the repository copies and `RELEASE_SECRET_MIGRATION_TOKEN` were deleted, and
PR #16 removed `apple-secret-migration.yml`. Do not recreate that workflow or
repository-scoped Apple secrets for routine releases. A future credential
rotation must retain fresh native preflight proof and the protected
`apple-signing` boundary.

The least-privilege App Store Connect key has Developer role. Installer-key RSA
material/CSR may be generated with OpenSSL on Windows, issued through the Apple
Developer portal, converted to an encrypted PKCS#12 outside the repository, and
uploaded with authenticated GitHub CLI. Apple requires an RSA-2048 CSR for this
certificate. Upload secret bytes through raw stdin (omit `--body`; do not use
literal `--body -`) and prove the resulting PKCS#12 by signing a disposable PKG
on both hosted architectures. Never print, commit, or place secret values in
tasks/docs/browser fields.

Native `macos-15` Apple Silicon and `macos-15-intel` jobs are blocking for every
shared/macOS release change. The package workflow additionally installs and
exercises the direct PKG and verifies the compatibility DMG on both
architectures before publication. A
physical Mac is optional visual smoke testing and becomes required only for a
GUI-only defect the hosted runners cannot expose. Windows alone cannot execute
Apple signing tools, but it can author the workflow and conduct the credential
ceremony; do not invent a cross-signing workaround.

Every inline `run:` block in the native Apple signer and installer jobs must
parse under the system `/bin/bash` 3.2. Do not use Bash-4-only associative
arrays, `mapfile`, or `readarray` in `sign-apple-artifacts` or the native installer prepare,
credential-preflight, build, validate, and legacy-bridge jobs. Exact file
inventories use Python standard-library `os.scandir` plus non-following
regular-file checks. Before a tag is eligible, both native Mac CI legs must
assert system Bash 3.2, syntax-check every affected inline block plus the
classified Bash blocks in the tag-only build matrix, execute the exact signer
staging, and run the exact installer inventory snippets against positive and
fail-closed fixtures. Keep credentialed Apple signer jobs fresh and
checkout-free.

`Cargo.toml` (`[workspace.metadata.dist]`):
- `cargo-dist-version = "0.31.0"`
- `ci = "github"`
- `allow-dirty = ["ci", "msi"]` so cargo-dist accepts the checked-in release
  workflow alias-copy/latest-link steps and customized WiX MSI source
- `installers = ["shell", "powershell"]`. The Windows packaging workflow builds the native installers.
- targets:
  - `aarch64-apple-darwin`
  - `aarch64-pc-windows-msvc`
  - `aarch64-unknown-linux-gnu`
  - `x86_64-apple-darwin`
  - `x86_64-unknown-linux-gnu`
  - `x86_64-unknown-linux-musl`
  - `x86_64-pc-windows-msvc`
- `pr-run-mode = "plan"`
- `install-updater = false`
- `install-path = "CARGO_HOME"`
- `publish-prereleases = false`

### CI workflow (`.github/workflows/release.yml`)

High-level job flow:
1. `plan` rejects anything except a stable `vX.Y.Z` tag before checkout/build.
2. `build-local-artifacts` and `build-global-artifacts` use read-only GitHub
   authorization with no persisted checkout, signing, or publication credential.
3. `sign-apple-artifacts` consumes fixed unsigned artifacts on fresh,
   checkout-free `apple-signing` runners, uses only system-Bash-3.2-compatible
   staging, and emits canonical signed archives. The ordinary Intel/ARM Mac CI
   legs execute that exact staging block and syntax-check every native release
   block before a tag can qualify.
4. `prepare-host-assets` renders and validates the fixed 24-file base inventory
   without a write token.
5. `host` is a fresh, checkout-free `release-publishing` job that rebinds tag =
   current protected main = exact CI SHA, downloads the prepared artifact by
   immutable ID/digest, and creates a **private 24-asset draft**.
6. `announce` confirms only the private-draft handoff.

Triggers:
- pull requests run cargo-dist planning
- broad semver-like tag pushes enter the workflow, but its first step accepts
  only exact stable `vX.Y.Z`; immutable tag rulesets block update/delete
- Apple secrets are consumed only when `needs.plan.outputs.publishing == 'true'`;
  pull-request planning never receives them

### Installer outputs

cargo-dist publishes via `release.yml`:
- the raw generated shell/PowerShell installers under internal stable names
  `tr300-dist-installer.sh` and `tr300-dist-installer.ps1`;
- rendered MIC-1 managed wrappers as the recommended public
  `tr300-installer.sh` and `tr300-installer.ps1` entrypoints;
- legacy wrapper aliases `tr-300-installer.sh` and
  `tr-300-installer.ps1` for v3.14.2 updater compatibility after the crate name
  was canonicalized to `tr300`;
- seven platform archives containing both commands, including x64 and ARM64 Windows ZIPs.

`windows-installers.yml` uses each architecture's verified ZIP to build Global
and Corporate MSI and EXE installers. The x64 EXEs use Inno Setup. Each native
ARM64 setup EXE embeds the MSI for its edition. The fresh publisher adds eight
installers and eight checksum files to the 24-asset draft.

`windows-installer-validation.yml` first freezes and byte-validates that exact
40-asset private draft, runs fresh installs plus authenticated direct prior-to-
candidate transitions/rollback/uninstall without letting `/releases/latest`
see the candidate, and emits an immutable acceptance proof. The real updater-
to-candidate matrix remains post-public. `macos-installer.yml` then builds the
universal direct PKG plus
compatibility DMG from exact Release-run artifacts, validates trust,
  managed-conflict rejection, clean/native install/update/uninstall,
  checksum-bound public-v4.2.2-managed refresh plus receipt-aware
  managed-to-PKG preparation, and PKG-to-managed takeover on
  native Intel and Apple Silicon, and its sole fresh finalizer publishes only after matching the proof,
the exact 44-asset inventory, and every asset byte. It adds:
- `tr300-universal-apple-darwin.pkg`
- `tr300-universal-apple-darwin.pkg.sha256`
- `tr300-universal-apple-darwin.dmg`
- `tr300-universal-apple-darwin.dmg.sha256`

Windows users can choose from four installer formats and scopes on each architecture.
The public updater and published Linux/macOS smokes run only after the macOS
finalizer publishes the 44-asset release. A failed supplement leaves the draft private.

### crates.io publishing (`.github/workflows/crates-publish.yml`)

The crates.io workflow is intentionally separate from `release.yml`. A
same-repository push to `main` automatically starts it alongside `CI`. Its
read-only validator has no registry credential, waits for that exact SHA's CI
run to finish successfully, re-fetches the run identity, and rebinds current
`main` before exact Cargo 1.95 builds and dry-runs the normalized package and
records the exact `.crate` hash. A fresh protected
`crates-io` environment job executes no repository/package code while
credentialed: it repackages with `--no-verify`,
requires byte equality, mints a short-lived OIDC token, publishes, and proves
the public checksum plus crates.io trusted-publisher repository/run/SHA
metadata. `trustpub_only=true` is a blocking policy gate.

The exact trusted-publisher tuple and `trustpub_only=true` are steady-state
configuration. The optional `probe_trusted_publisher` dispatch is diagnostics
only; normal publication must remain automatic after successful exact-main CI.
An already-published matching version exits successfully without minting a
publish token.

`Cargo.lock` is tracked and included in the crate package because both local
release verification and the GitHub publish workflow use `--locked`. Do not
re-ignore or remove it unless the publish workflow is changed in the same
release.

### MSI specifics (`wix/main.wxs` — Global Edition)

- Product name: `tr300`
- Manufacturer: `Emmett S`
- Install scope: `perMachine` (requires admin/UAC)
- Default folder under Program Files (`tr300` with `bin/tr300.exe`)
- Optional PATH feature included in MSI feature tree (system PATH)
- Upgrade/path GUIDs are defined in `Cargo.toml` metadata (`5CD540A8-…` UpgradeCode, `0F93D599-…` Path component)
- `MajorUpgrade AllowDowngrades='yes'` treats a fresh older or same-version MSI
  launch as the user's newest instruction. The automatic updater still resolves
  only the latest release. Historical pre-v4.1.0 MSI files are immutable and
  may safely block a downgrade because their old policy cannot be rewritten.
- writes legacy `InstallSource=msi-global` plus scoped
  `InstallSourceGlobal=msi-global` via the permanent marker Component so
  `tr300 update` can dispatch only to the matching installer

### Corporate MSI specifics (`wix-corporate/corporate.wxs` — Corporate Edition, v3.15.0+)

- Product name: `tr300 (Corporate Edition)`
- Manufacturer: `Emmett S`
- Install scope: `perUser` (no admin, no UAC) via
  `Package InstallScope='perUser'`; do not add redundant empty `ALLUSERS` or
  `MSIINSTALLPERUSER` properties
- Default folder: `%LocalAppData%\Programs\tr300\bin\` (via `LocalAppDataFolder > Programs > tr300 > bin`)
- PATH modification: user PATH only (`Environment ... System='no'`)
- UpgradeCode `93F465CB-…` (DIFFERENT from Global MSI — never collide), Path component `13D45AEB-…`, InstallSourceMarker `405304C3-…`
- Same fresh-install `AllowDowngrades='yes'` policy as the Global MSI.
- Writes legacy `InstallSource=msi-corporate` plus scoped
  `InstallSourceCorporate=msi-corporate`

### Inno Setup EXE installers (`inno/global.iss` + `inno/corporate.iss`, v3.15.0+)

Built by `windows-installers.yml` using the shared
`scripts/install-pinned-inno-setup.ps1` contract. It downloads the official
JRSoftware Inno Setup 6.7.3 installer, verifies the exact size/SHA-256, GitHub
attestation, valid Pyrsys B.V. Authenticode signature, ProductVersion, absolute
ISCC path, and installed ISCC version before use; Chocolatey is not trusted as
the installer source. Inputs are the prebuilt `target/release/tr300.exe` and the
corresponding `.iss` script. Outputs are the Global and Corporate Setup EXEs.

- Global: `AppId={{AB14223F-…}`, `PrivilegesRequired=admin`, installs to `{commonpf}\tr300` = `%ProgramFiles%\tr300`, writes system PATH via HKLM, marker = `exe-global`.
- Corporate: `AppId={{76A253EB-…}`, `PrivilegesRequired=lowest`, installs to `{userpf}\tr300` = `%LocalAppData%\Programs\tr300`, writes user PATH via HKCU, marker = `exe-corporate`.
- Both use the canonical `[Code]` block with `EnvAddPath()` / `EnvRemovePath()` for duplicate-safe PATH modification with clean uninstall.
- Both support `/SILENT /SUPPRESSMSGBOXES /NORESTART` (used by `tr300 update`).
- An explicit MSI removes its same-edition Inno registration before writing
  shared-path files; an explicit Inno install enumerates/removes its
  same-edition MSI product first. This implements newest fresh-installer intent
  without changing Global/Corporate scope silently.
- All four installer GUIDs (Global+Corp MSI UpgradeCodes, Global+Corp EXE AppIds) plus the two MSI Component GUIDs are permanent — never regenerate. Renaming breaks user upgrade paths.

### Proportionate development and release qualification

Use a focused plan, relevant tests, and independent review for security,
platform, installer, or workflow changes. No runtime-specific plan mode,
named agent, seven-phase sequence, fixed multi-PR campaign, or automatic
memory/version update is required. Local checks follow the changed boundary;
repeat affected/failed checks and their dependents rather than unrelated
successful work for unchanged inputs.

`scripts/ci_policy.py` defines the positive record-only allowlist: root
`AGENTS.md`, `CLAUDE.md`, `CODEX_PROJECT.md`, `MASTER_PLAN.md`, `TESTING.md`,
and Markdown under `docs/` or `.tasks/`. Every changed path must qualify,
including both old/new rename paths. README, license/man/changelog files,
`.agents`/`.claude` skills, scripts, workflows, package inputs, unknown paths,
and missing/ambiguous diff evidence select full CI. Executable records,
symlinks/submodules, and unsupported file modes also select full. Operational
Markdown is not automatically record-only.

The stable `CI gate` validates classifier and heavy-job results. Then exactly
one marker runs: `Full CI qualification` or `Documentation CI qualification`,
with the other skipped. Release consumers require the successful gate and full
marker from the same exact run/current attempt; documentation cannot authorize
a tag, new crate, release asset, or native publication.

Full CI keeps five native/platform legs (Linux x86_64/ARM64, macOS ARM/Intel,
Windows), sharing each leg's tests, release build, and smokes on one runner.
Linux x86_64/macOS ARM/Windows retain warmup plus five fast-mode samples and
the 1500 ms median gate before native fixtures. Both Mac acceptance legs,
Windows source/transition tests, audit, workflow/provenance, actual dist plan,
and fresh signing/publishing boundaries remain intact. The designed job
allocation is 15 full (12 heavy plus classifier/gate/full marker) or three
record-only (classifier/gate/docs marker); no elapsed-time gain is claimed
until hosted measurement.

Record-only work needs fact/link/encoding review and `git diff --check`, not
Rust builds or installer campaigns. The Release workflow also ignores those
exact allowlisted PR paths for its plan job. The crates preflight can only
prove an already published unyanked version from public metadata/bytes, immutable tag
ancestry, and unchanged packaged Git inputs. It has no Cargo build/package/
dry-run, OIDC, or publishing job. Full maintenance with unchanged package
inputs may reuse that same existing-version proof.

Do not bump the product merely for repository docs, skills, CI, or evidence.
A new version is needed when new published package/distribution bytes are
required. Record release evidence and one closure receipt, linking actual
checks instead of creating another PR just to record the previous record
PR. Diagnose hosted capacity/service failures before code changes; retry only
failed jobs/dependents with unchanged qualified source/artifacts when the
evidence supports it. Never waive native or public acceptance.

### Release checklist

The v4.1.0 release includes real Alienware Windows evidence. AMD64 Linux laptop
and Raspberry Pi 4 checks remain tracked continuation work. The full checks below apply when publishing new package or distribution
bytes. Record-only and repository-maintenance paths follow the qualification
policy above; native acceptance is never waived for an actual release.

1. For an actual new published version, update `Cargo.toml`, its lockfile
   package entry, generated man pages, and affected release records in lockstep.
   Repository-only docs/infrastructure changes do not automatically bump it.
2. Update affected documentation for the release, install, update, or
   deployment behavior change; do not force unrelated per-PR edits: `CHANGELOG.md`,
   **`HUMAN_CHANGELOG.md`** (plain-English mirror — see
   `CLAUDE.md` § "HUMAN_CHANGELOG.md (companion changelog)" for the
   strip/keep rules; always update both files in the same commit),
   `README.md`, `CODEX_PROJECT.md`, `AGENTS.md`, `CLAUDE.md`,
   `MASTER_PLAN.md`, `TESTING.md`, and `docs/architecture-decisions.md`
   when rationale or release workflow changes. Host-specific guides or memory
   are not release prerequisites and stay within user-authorized scope.
   For every version update, compare changed commands, functions, and features
   with the built CLI. Check `tr300 --help`, `tr300 help`, `report --help`,
   `report help`, and generated `tr300(1)` and `report(1)` for consistent
   descriptions, defaults, and examples. Sync the affected README sections,
   user guides, and product homepage commands with the same behavior. Keep
   wording concise and verify the deployed site after publication.
3. Run checks:
   - `cargo fmt --all -- --check`
   - `cargo clippy --locked --all-targets --workspace -- -D warnings`
   - `cargo test --locked --workspace --all-targets`
   - `cargo package --locked --list`
   - `cargo publish --dry-run --locked`
   - `actionlint .github/workflows/*.yml` and `shellcheck` on changed shell scripts
   - after shared/Mac/release changes: native Apple Silicon + native Intel tests
     and smokes; after Apple-input changes, real archive, direct-PKG, and
     compatibility-DMG sign/notary/staple/install/checksum round-trips
   - both native Mac CI legs must assert system `/bin/bash` 3.2, syntax-check
     every affected signer/installer block, and execute the exact checkout-free
     signer-staging block before a release tag is eligible
4. Commit on a focused release branch, open a PR, resolve review threads, and
   wait for all required checks. Merge only the reviewed exact commit.
5. The `main` push starts `ci.yml` and `crates-publish.yml` together. Require the
   registry-uncredentialed crates validator to wait for and prove that exact SHA's green
   `CI gate` and `Full CI qualification` from the same current attempt, then
   require the new-version publisher's trusted-OIDC/public-byte provenance.
6. Tag the proven exact-main SHA with `git tag vX.Y.Z`.
7. Push tag: `git push origin vX.Y.Z` (do NOT use `git push --tags` for the
   workflow trigger; an explicit single-tag push is sufficient).
8. Wait for `.github/workflows/release.yml` to create the private exact 24-asset
   draft after both fresh Apple archive jobs report Developer ID signing and
   Apple `Accepted`.
9. Wait for `windows-installers.yml` to assemble the private 40-asset draft,
   then require the private `windows-installer-validation.yml` exact-byte
   transition matrix and proof to pass.
10. Wait for `macos-installer.yml`; require native Intel/Apple Silicon PKG/DMG
    gates and exact validation-proof custody. Its fresh finalizer alone may add
    four assets and publish the verified 44-asset release.
11. Require the public Windows updater smoke and published Linux/macOS smokes.
    Only after the deployed release is verified, update/test/push the TR-300
     homepage when a source change is needed, and record exact run IDs/evidence
     in `TESTING.md` and one handoff. Qualify one evidence/closure update; link
     its actual checks in the task receipt without a recursive record PR.

After changing `[workspace.metadata.dist]`, regenerate the workflow with:

```bash
dist init
```

The binary is `dist`, not `cargo dist`.

### Toolchain pinning (load-bearing — read before touching `rust-toolchain.toml`)

The repo pins the toolchain in two places that MUST move in lockstep when MSRV changes:

1. **`Cargo.toml` `rust-version = "1.95"`** — cargo-side declaration. Produces the user-facing `error: package tr300@X.Y.Z cannot be built because it requires rustc N.M ...` message for users on older toolchains.
2. **`rust-toolchain.toml`**:
   ```toml
   [toolchain]
   channel = "1.95"
   components = ["rustfmt", "clippy"]
   ```
   Rustup-side override. **Both fields are required.**

   **Why both fields:**
   - `channel = "1.95"` is the actual fix for the v3.10.0–v3.13.0 release.yml regression (task #54). The auto-generated cargo-dist v0.31.0 `release.yml` has no rustup setup step — it uses each runner image's pre-installed rustc. As of late April 2026, `ubuntu-22.04`, `ubuntu-22.04-arm`, and `windows-2022` runners ship rustc 1.94.1, below MSRV 1.95. The pin makes rustup auto-install 1.95 before cargo runs.
   - `components = ["rustfmt", "clippy"]` is non-obvious but load-bearing. When rustup honors a `rust-toolchain.toml` it installs only the default profile (rustc + cargo + rust-std) and **ignores any action-level `components:` field** passed to `dtolnay/rust-toolchain@stable` in `ci.yml`. Without the components list in the file, ci.yml's `Format` and `Clippy` jobs fail with `error: 'cargo-fmt' is not installed for the toolchain '1.95-x86_64-unknown-linux-gnu'`. v3.13.1 was published as two commits because the first attempt (`c2e6a65`) shipped only the `channel` pin and tripped this; `086ef0a` added the components.

   **Future MSRV bumps:** edit BOTH `Cargo.toml` `rust-version` AND `rust-toolchain.toml` `channel` in the same commit. The minor pin (e.g. `"1.95"`, not `"1.95.0"` and not `"stable"`) lets rustup install the latest patch in the line without churn for patch releases.

Reference: https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file

## Development Commands

```bash
# Build
cargo build
cargo build --release

# Test
cargo test --locked --workspace --all-targets
cargo test --lib
cargo test --test integration
cargo test <test_name>
cargo test --locked --target x86_64-apple-darwin --workspace --all-targets

# Lint/format
cargo clippy
cargo clippy --locked --all-targets --workspace -- -D warnings
cargo fmt
cargo fmt --all -- --check
cargo audit

# Run
cargo run
cargo run -- --fast
cargo run -- --ascii
cargo run -- --json
cargo run -- --title "MY TITLE"
cargo run -- --no-color
cargo run -- --report
cargo run -- -r
cargo run -- --save
cargo run -- -s
cargo run -- --update
cargo run -- update
cargo run -- --update --json
cargo run -- --json update
cargo run -- --install
cargo run -- install
cargo run -- --uninstall
cargo run -- uninstall
```

## Error Model

`src/error.rs` defines `AppError` variants:
- `SystemInfo { message }`
- `Platform { message }`
- `Io(std::io::Error)`
- `Config { message }`
- `Display { message }`
- Windows only: `Wmi(wmi::WMIError)`

Type alias:
- `Result<T> = std::result::Result<T, AppError>`

## Dependencies

Core:
- `sysinfo = "0.32"`
- `clap = "4.5"` (derive, env)
- `crossterm = "0.28"`
- `thiserror = "2.0"`
- `dirs = "5.0"`
- `chrono = "0.4"`
- `unicode-width = "0.2"`
- `ureq = "2"` (tls, json)
- `serde_json = "1"`
- `sha2 = "0.10"`
- `tempfile = "3"`

Build:
- `clap = "4.5"` (derive, env)
- `clap_mangen = "0.2"`

Platform-specific:
- Windows: `wmi = "0.14"`, `serde = "1"`, `winapi = "0.3"`,
  `winreg = "0.52"`
- Unix: `libc = "0.2"`, `uzers = "0.12"`

Dev:
- `assert_cmd = "2"`
- `predicates = "3"`
- `tempfile = "3"`

## Tests

`tests/integration.rs` currently validates:
- `--help`
- `--version`
- default output contains main title/subtitle
- ASCII mode output
- JSON mode output structure keys
- structured JSON parses, preserves schema v1, includes additive context, and
  keeps non-finite values valid
- custom title injection
- `--no-color`
- default/full/fast/JSON runs do not emit a save message or create a report file
- `-r`/`--report`/`-s`/`--save` invoke isolated manual persistence
- fast mode omits slow conditional rows and elevation footer
- exact 51-column ASCII table width
- expected key report fields

The library suite also covers bounded subprocess success/timeout/large-output/
overflow, save collisions/symlinks, zsh profile round-trip, macOS structured
parsers/privacy/Rosetta/boot/display/battery/FileVault/terminal/locale,
disk/root selection, memory parsing, session parsers, updater staging/checksum/
version/policy-block semantics, release signing/notary manifest behavior, and
cross-platform fallback helpers. Record exact final v4 counts/evidence in
`TESTING.md` rather than leaving stale counts here.

For markdown-only guide edits, Rust tests are not required. For source changes, run at least the affected test scope, and prefer `cargo test` before release work.

## Known Caveats / Drift Risks

- `Config` fields `show_network`, `show_disks`, `width`, and `compact` exist but are not fully wired into report rendering/section toggling.
- `use_colors` currently affects update-flow styling, not the normal table renderer.
- `zfs_health` is populated only on full-mode hosts where `zpool` is available.
- JSON report output is typed through `serde_json`, but schema changes still
  require compatibility review and integration test updates.
- Native `macos-15-intel` and `macos-15` coverage is blocking. A physical Mac
  is optional unless a GUI-only defect cannot be reproduced on hosted runners.
- Alienware evidence exists for the v4.1.0 work. AMD Linux/Pi 4 evidence remains
  open; hosted/cross-compiled evidence is not personal-hardware proof.
- `--install`, `--uninstall`, `--update`, and their positional equivalents have real user-environment side effects. Treat them carefully in tests and automation.
- Some historical docs/examples may mention older behaviors; source code is authoritative.
- PowerShell can be unavailable or restricted on some Windows environments; Windows collectors and installers should retain graceful fallbacks.

## Extension Patterns

### Add a new report field

1. Add field to `SystemInfo` in `src/collectors/mod.rs`.
2. Collect or derive the value in `SystemInfo::collect_with_mode()`.
3. Preserve `CollectMode::Fast` expectations and avoid slow commands in auto-run paths.
4. Add table row in `generate_table()` (`src/report.rs`) if user-visible.
5. Add JSON field in `generate_json()` (`src/report.rs`) if machine-readable output should expose it.
6. Add or adjust integration tests in `tests/integration.rs`.

### Add or change CLI behavior

1. Update `Cli` in `src/cli.rs`.
2. Keep comments in `src/cli.rs` compatible with `include!` from `build.rs`.
3. Update config/action dispatch in `src/main.rs`.
4. Update man page generation expectations if needed.
5. Add integration coverage for flag behavior.
6. Update README, CLAUDE.md, and AGENTS.md when user-visible behavior changes.

### Add platform-specific detail

1. Extend `PlatformInfo` in `src/collectors/platform/mod.rs`.
2. Implement graceful collection for Linux, macOS, and Windows.
3. Make fast-mode behavior explicit.
4. Surface in table/JSON only when the value is useful and reliable.
5. Prefer fallbacks over hard failures for optional enrichments.

### Change table rendering

1. Preserve fixed-width table layout unless the user explicitly requests a format change.
2. Use display-width-aware truncation/padding from `unicode-width`.
3. Keep ASCII mode equivalent to Unicode mode.
4. Test with long strings and non-ASCII text when alignment changes.

## Maintenance Rule

When editing this guide:
- update `AGENTS.md` and `CLAUDE.md` in the same change when both contain the affected fact
- keep statements tied to current source code, not older README wording
- update the "Last verified against source" date after source verification
- keep `.claude/settings.local.json` unchanged unless intentionally changing Claude Code local behavior
