# CLAUDE.md

Published v4.4+ releases package a full-alias `report` command beside `tr300`,
with identical options and maintenance actions. Both Windows MSI editions embed the
shared `wix/License.rtf` rendering of `LICENSE`; EXEs already use `LICENSE`,
and the macOS component PKG/compatibility DMG has no EULA screen. Keep RTF
text in sync with the complete license and Required Notice. The CI MSI build
checks the actual LicenseAgreementDlg text in every compiled fixture.

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> **Companion file:** The canonical architecture decision ledger through
> 2026-11-11 (single-Rust/product/output semantics, v4 manual-save and
> origin-preserving update behavior, reusable installer contract, enforced Mac
> trust, `main` and Actions runtime, protected release/OIDC custody,
> toolchain/release policy, Windows accuracy/distribution/consolidation,
> thermal/battery/probe budgets, and install safety) lives in
> [`docs/architecture-decisions.md`](./docs/architecture-decisions.md) — the
> **why**: context, rejected alternatives, consequences, evidence, revalidation
> triggers, prior failure modes, and historical context.
>
> Forward-looking work tracking (what's shipped, what's pending, who picks up
> next session) is in [`MASTER_PLAN.md`](./MASTER_PLAN.md). Per-version
> verification logs are in [`TESTING.md`](./TESTING.md). Agent-facing
> repository tour and release checklist are in [`AGENTS.md`](./AGENTS.md).
> The current publication record is the
> [5.4.2 managed Windows update handoff](./docs/agents/handoff/2026-12-07-v5.4.2-managed-gpu-update.md).
> The July `001`/`002` handoffs remain historical Mac/shared and personal-fleet
> checkpoints.
>
> **How the edit-time rules are organized (read this).** The deep,
> subsystem-specific edit-time rules — Windows install, Windows accuracy
> collectors, Windows distribution/installers + self-update, the dev workflow,
> and the changelog contract — now live in **project skills** under
> [`.claude/skills/`](./.claude/skills/) so they load *on demand* instead of
> bloating this always-loaded file. Three layers, each with one job:
> **this file** keeps the tripwire index + short summaries (see
> [§ Edit-Time Rule Skills](#edit-time-rule-skills-load-before-touching-a-subsystem));
> the **skill** holds the full operational rules; the **decisions doc** holds
> the why. Project-original skills: `release`, `windows-install`,
> `windows-accuracy`, `windows-distribution-and-update`, `tr300-dev-workflow`,
> `tr300-changelog`. A `PreToolUse` hook
> ([`.claude/hooks/edit-time-reminder.ps1`](./.claude/hooks/edit-time-reminder.ps1),
> registered machine-local in `.claude/settings.local.json`) also injects the
> matching reminder when you edit a sensitive path — so the rule surfaces even
> if the skill didn't auto-trigger.
>
> **Vendored agent skills.** [`.claude/skills/`](./.claude/skills/) also bundles
> four Anthropic-distributed skills into the repo so every agent gets the
> same thinking toolkit regardless of plugin config: `brainstorming` (use
> before any feature work — explores intent before implementation),
> `critical-thinking` (four frameworks for decisions, design, problem-
> solving, and contemplating), `architecture` (create or evaluate an ADR),
> `system-design` (requirements → design → deep dive → scale → trade-offs).
> See [`.claude/skills/ATTRIBUTION.md`](./.claude/skills/ATTRIBUTION.md) for
> provenance and the upstream-sync rule.

Windows managed updates resolve Windows PowerShell through the native system-directory API, share its bounded absolute-path resolver with MSI, and launch from the trusted PowerShell directory. Never restore PATH-selected PowerShell launchers. API contract: https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemdirectoryw

Cargo-dist Apple runner policy: explicitly map aarch64 to `macos-15` and x86_64 to `macos-15-intel` in the global manifest table. Validate the actual JSON plan before tag-only builds; a parse-only plan missed retired `macos-14` in v4.4.1. Keep the customized trust-boundary workflow intact. See the dated runner-plan addendum in the architecture ledger.

Internal collector and maintenance OS helpers now use `src/trusted_process.rs`; preserve the public arbitrary-command helper API and the explicit user-selected Cargo toolchain contract. Pin the child helper environment as well as the first executable. Fresh PowerShell scripts reset `PSModulePath` before their first cmdlet because startup can add user module locations; see [Microsoft's module-path construction](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_psmodulepath).

Native update staging lives in `src/update/staging.rs`. Windows retains restrictive directory and read-only source handles through native-installer completion; Unix creates mode-0700 staging beneath the trusted system temporary base, with no same-UID custody claim. Managed Windows wrapper rendering also binds the prepared ZIP digest, and private frozen inputs must satisfy it before extraction. See the v4.4.3 architecture addendum and tests before changing either boundary.

Managed PowerShell native-version probes must collect the full native output and immediately read the automatic global LASTEXITCODE before selecting a line, so a caller-local status cannot shadow the real result. `Select-Object -First 1` inside the native pipeline can leave a prior status or abort the process. The pre-tag Windows source gate now requires actual paired-command verification under both PowerShell hosts after compilation, including a correct-looking native probe that exits nonzero. See [Select-Object optimization](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/select-object) and [native exit-status semantics](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_automatic_variables#lastexitcode).

CI may reuse the pinned cargo-audit binary from a cache written only by
protected `main`; it must still run a fresh advisory audit every time. The
v4.4.4 warm audit job took 20 seconds with a three-second scan. The actual
release payload's paired-command tests under both PowerShell hosts run before
tagging. Neither tool reuse nor diagnostic retries waive exact-source CI,
private Windows acceptance, native Intel/ARM proof, or public smoke gates.

## Project Overview

TR-300 is a cross-platform system information report tool written in Rust. It displays system information in a compact fixed-width table using Unicode box-drawing characters and bar graphs.

TR-300 **5.5.0** is the public GitHub release and unyanked crate at `cd3c58bfc26a429b0ca1be8cee67fbce7d00c98a`. GitHub release `480172932` has 44 assets. [5.5.0 publication record](docs/agents/handoff/2026-12-13-v5.5.0-performance.md)

The historical security distribution was **4.4.4**, immutable source/tag `9f5110a3e8665f5fa2eb2e1744778c8025dc241f`.
Release `441625880` published at `2026-11-11T12:29:18Z` with exactly 34 audited
assets. PR #39 head `ab014dfc81327ab7a2b3fc0051b2de129db07b70` passed CI
`43005013711` and plan `43005012888`. Exact-main CI `43006272757` and
trusted-OIDC crates run `43006272686` passed; crate checksum:
`bb22808f4434aadc6c70f19605619d7ecb6f74b75b4c1c182662c28d823d138f`.
Release `43007443270` attempt 3 passed 13/13, Windows assembly `43015387367`
passed 3/3, private validation `43015777726` passed 16/16, and native macOS
`43015387253` completed all 12 jobs through attempt 6. Post-public Windows
`43030855472` passed 9/9. Native macOS signature/notary proof and exact public
byte identity passed; a Windows audit does not itself run macOS `codesign`.
The full public asset, checksum, wrapper-binding, anonymous-latest, homepage,
and Windows runtime audits passed.

PR #40 remained diagnostic and was closed unmerged. Its quiet Intel probe
captured `NSURLErrorDomain -1005`/CloudKit connection loss while identical
files passed other calls; the unchanged original Intel job then passed.
No diagnostic change or further version was needed to complete v4.4.4.

Publication and process qualification are complete. PRs #42/#43 deployed the
reviewed CI changes and passed full main validation plus the read-only
existing-version proof. Record-only PR #44 then passed on the PR in 18 seconds
and on main in 25 seconds, with three jobs and no native builds or installer
tests. Registry follow-ups skipped package validation and OIDC publication.
The single receipt in [TESTING.md](TESTING.md) closes `#cif`, `#sec35`, `#q44`,
and milestone `#v44`. Public v4.4.4 bytes are unchanged. Personal hardware/UAC
acceptance remains open under `#hw4`; see the
[publication handoff](docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md).

See `TESTING.md` for the exact publication evidence.

Historical v4.4.0 source/tag `f49d50a256842ac6c677d1c743c553b3dd92717f`,
release `396235243`, and 34-asset audit remain the preceding complete
baseline. Exact CI/OIDC `36084969867`/`36084969841` attempt 2, Release
`36085847270`, Windows assembly `36086249950`, private validation
`36086484931` attempt 2, Mac `36086249996`, and post-public Windows
`36087344916` passed, including published MSI EULA readback. Preserve the
failed v4.4.1/v4.4.2/v4.4.3 tags/crates and the private v4.4.2/v4.4.3
drafts; they are historical evidence, not publication targets to reuse.

Historical v4.3 release ledger (previous complete baseline v4.3.12):
PR #14 merged as
`2f997d2e1a1dac764ca170abd0c227264858a8c9` after exact-head local, hosted,
security, review, and benchmark qualification; exact-main CI run `32766014047`
passed all 19 jobs. Publisher PR #17 merged as `c788029d`; exact-main CI
`32794371259` and automatic OIDC run `32794371283` published exact v4.3.0 with
`trustpub_only=true`. Its immutable tag stopped before draft creation in
Release `32795846831` on the official cargo-dist installer's normal hard-linked
alias. PR #18 head `4979636` passed 20/20 CI in `32799513518` and Release plan
`32799513464`, then merged/tagged at exact `07e0e3ae`. Exact-main CI
`32800131846` and automatic OIDC run `32800131893` published exact v4.3.1;
native preflight `32800830054` passed. Tagged Release `32800944635` passed all
six platform builds but stopped before signing/upload/draft when both native
Apple signers encountered Bash-4-only syntax under macOS system Bash 3.2. PR
#19 fixed that boundary and merged as `c246ded2`; exact-main CI `32809616793`,
automatic OIDC run `32809616807`, and native preflight `32810343902` passed.
Tagged Release `32810420213` built all targets, then both Apple signers rejected
cargo-dist's valid two-LF raw checksum form before credential use or draft.
PR #20 corrected that contract and merged as `cf1ac838`; exact-main CI
`32814328977`, automatic OIDC run `32814329178`, and native preflight
`32815263338` passed. Tagged Release `32815338720` built all six targets, then
both Apple signers rejected cargo-dist's safe full POSIX mode encoding before
credential use. PR #21 exact head `a631e971` passed CI `32819974330` and
Release plan `32819974234`, then merged as exact `ed22545e`. Exact-main CI
`32820725614`, automatic OIDC run `32820725583`, and native preflight
`32821497928` passed; crates.io serves exact unyanked v4.3.4 with checksum
`b74d1aec64b44f5f7f56d284dcb89dd44f1d6b2aa18400e49adb2acb27cbd304`.
Tagged Release `32821575317` passed its plan, all six builds, both Apple
signer/notary jobs, and global artifacts, then its uncredentialed release-asset
preparation failed closed when jq indexed a boolean as the manifest. Hosting
and every downstream workflow skipped, and no draft exists. PR #22 head
`f9aac4f7` passed CI `32823394621` and Release plan `32823394660`, then merged
as exact `42879b4a`. Exact-main CI `32823922777`, automatic OIDC run
`32823922726`, and native preflight `32824834401` passed; crates.io serves
exact unyanked v4.3.5 with checksum
`a5facb0b31419f128e85f74c8636bf134388212b68937bf795bf498924c99032`.
Tagged Release `32824925889` created correct private 24-asset draft
`376242296`, then host verification failed because GitHub's by-tag endpoint
returns 404 for draft releases. Downstream workflows skipped; the draft stays
private. PR #23 head `ebb4f76a` passed Release plan `32829236145` and CI
`32829236226`, then merged as exact `9ab392f4`. Exact-main CI `32830286853`,
automatic OIDC run `32830286932`, and native preflight `32830369613` passed;
crates.io serves exact unyanked v4.3.6 with checksum
`4ebfb22c54355c489f48f79aa5a6bd5a72f3fc0a7285201885957081ce1bd427`.
Tagged Release `32831292249` passed all six builds, both Apple signers, global
assembly, and exact preparation, then host job `97751759346` created private
24-asset draft `376283574` and failed because default `sha256sum` records the
managed installer as `tr300-installer.sh` while its lookup expected
`*tr300-installer.sh`. Downstream workflows skipped; both v4.3.5 and v4.3.6
drafts remain private. PR #24 head `eebce78c` passed Release plan
`32833632174` and 20/20 CI `32833632116`, then merged as exact
`b9aa12850720b49c120c6465cefd094a843c5fc4`.
Exact-main CI `32834399658`, automatic OIDC run `32834399800`, and native
preflight `32835377627` passed; crates.io serves exact unyanked v4.3.7 with
checksum `225ccf12c8b1d844f74ffe18ac8164ee4fc3cbe96214e3b864f9606ddbd5554c`.
Tagged Release `32835470143` passed all 13 jobs and created exact private
24-asset draft `376309349`. Windows run `32835918254` and macOS run
`32835918239` then failed before downstream build/publication because their
read-only workflow tokens lack push access and GitHub consequently omits
private drafts from the authenticated release collection; both deterministic
resolvers saw zero matches. The draft remains private. Exact main/tag v4.3.8
resolve to `0b726a854666ed73e42fda675645a097fa887824`; exact-main CI
`32842065507` passed 20/20, automatic trusted-OIDC run `32842065501`
published unyanked v4.3.8 with checksum
`f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`,
and native preflight `32842865442` passed. Release `32842969776` passed all 13
jobs and created exact private 24-asset draft `376357745`. macOS run
`32843468883` failed deterministically at uncredentialed prepare job
`97787965884` because its trusted six-file Apple/source artifact met a stale
four-file consumer inventory. Windows run `32843468892` failed in build job
`97787896541` because the pinned Inno Setup step's `gh release verify-asset` had
no `GH_TOKEN`. Both publishers skipped, the draft stayed private at exactly 24
assets, and nothing became public. v4.3.9 fixed those boundaries, published its
exact crate, created an exact 30-asset private draft, then stopped on a locale-
sensitive Mac checksum-name comparison and a private Windows test that asked
the production Global worker to fetch its still-private exact-tag asset.
v4.3.10 used an exact order-independent Mac parser, frozen private Windows
repair bytes, and the existing automatic post-public pass for the real Global
worker. Its exact crate and private 30-asset draft succeeded, while native Mac
validation stopped only because PackageKit did not repeat a script-owned human
message. PR #28 repaired that assertion without changing installer policy.
v4.3.11 then passed exact-main CI/OIDC, native preflight, Release, and Windows
assembly and reached exact private 30-asset draft `376514152`. Its signed and
notarized Mac package passed the managed-install rejection before both native
jobs stopped while removing a fixture from root-owned `/Users` without
privilege. v4.3.12 then completed the exact-main CI/OIDC, native preflight,
private 24-to-30 asset assembly, private Windows validation, native Intel/ARM
PKG lifecycles, exact 34-asset publication, and post-public validation chain at
source/tag `19246b76f39c53340e6be62a332cedca9bca766c`. All prior v4.3 tags stay
immutable. Exact v4.2.2 source
`db0f538c82961569a7118b105a20e967b15476f0`
passed exact-SHA CI/crates, all six release targets, Apple archive signing/
notarization, the native Intel/ARM direct-PKG plus compatibility-DMG lifecycle,
all Windows package/transition jobs, and the fresh 34-asset public audit.
The v4.1.0-v4.1.3
tags/assets are immutable. v4.1.3 completed exact-SHA CI/crates, supported
macOS receipt/file-owner/Developer ID validation, the hosted 30-asset release,
and every disposable Windows transition. Its strict elevated live-image worker
fixes the v4.1.2 finding that Restart Manager could terminate a Global native-
installer updater before final JSON. Alienware public-binary and installed
functionality/hardware validation is captured; the natural Global MSI completed
the v4.0.1 to v4.1.3 same-channel UAC transition with one Program Files
copy/registration/PATH. AMD64 Linux laptop and Raspberry
Pi 4 checks remain continuation work and must not be reported as completed.
Managed-work antivirus behavior is a separate endpoint-policy case, not
personal Windows field-accuracy proof.

The v4.2 series implements ADR MIC-1. Recommend the versionless managed PowerShell
wrapper on Windows and managed shell wrapper on macOS/Linux; keep MSI/EXE/PKG
as optional native choices and raw Cargo as advanced/unmanaged. `tr300 update`
preserves the proven channel. Fresh Windows installers and managed wrappers are
authoritative only inside their proven convergence transactions; beginning with
v4.3, a direct Mac PKG refuses standard managed ownership in `preinstall` and
requires a managed-installer refresh followed by receipt-aware Complete
  uninstall before switching channels. The fixed standard-path parent levels
  are enumerated non-recursively; dot-prefixed `/Users` residue is included and
  abnormal or unlistable intermediates fail closed. Its plist parser remains
  compatible with pre-macOS-12 systems and PackageKit may target only `/`. The direct
signed/notarized/stapled universal PKG
is the current Mac native artifact; the DMG remains only as an immutable-v4.1
updater bridge. v4.2.2 publishes 34 stable-name assets and passed its own
exact-SHA plus hosted package matrices. The Alienware's natural Global MSI
remains v4.1.3 only because the final v4.2.2 UAC prompt was cancelled safely;
do not represent that personal same-channel transition as passed yet.

Previous v4.3.12 distribution state: release source/tag
`19246b76f39c53340e6be62a332cedca9bca766c` passed exact-main CI, trusted-OIDC
crates publication, signed Apple artifacts, every Windows package/transition,
and native ARM/Intel direct-PKG/legacy-DMG publication. Public 34-asset, digest,
stable `latest` URL, and crates.io audits passed. The live homepage at
`https://reports.qubetx.com/` already uses versionless `releases/latest` links.
Exact run IDs, submissions, and hashes live in `TESTING.md` and the current
tracked handoff.

v4 is intentional: new public Rust record fields and changed public collector
helper signatures are source-breaking under SemVer even though the CLI and
existing schema-v1 JSON keys remain compatible. Changed public record types are
`#[non_exhaustive]`; preserve that future-proofing and include a Rust migration
note in the eventual release docs.

## Task management system

Write task descriptions, comments, results and local check-ins and checkouts in plain English. Use `agent evidence` for technical details. Comment on discoveries, setbacks and fixes. Finish with the problem, how you investigated, the solution, what changed and what passed. Before a requested commit, use `node .tasks/board-server.mjs agent handoff [ID]` and include related tracked records and archives. Leave unfinished tasks open with the next step.

Keep tasks and check-ins in the background. Without a project hook or account launcher, run `node .tasks/board-server.mjs session` once when work starts. Open once on request with `node .tasks/board-server.mjs ensure --open`. Use `node .tasks/board-server.mjs agent auto-open on|off` only when asked to change the local preference for this project (default off). Use `agent checkins [ID]` to read local updates. Use `node .tasks/setup.mjs` for updates. [Agent guide](https://github.com/RealEmmettS/shaughv-tasks/blob/main/AGENT-QUICKSTART.md)

This repo uses the SHAUGHV `tasks-*` system locally. `.tasks/TASKS.md` is the board source
of truth, `.tasks/MILESTONES.md` holds dated epics, and `.tasks/tasks/<id>.md` holds each
task's self-contained handoff, verification checklist, current status, and activity log.
Use proper indented checkbox subtasks for small board-visible requirements; use separate
top-level tasks with `(needs #id)` for work that needs independent status or sequencing.

Do not complete tasks over unchecked subtasks or open verification items, and do not close
milestones over open child tasks. Never store secrets in board or memory files; use the OS
keychain, environment variables, or `.tasks/secure/`. Resolve the live board from its own
`.tasks/.board-server.json` rather than assuming a port. Keep Active task status and activity
current as work proceeds. Relevant skills: `tasks-start`, `tasks-create`, `tasks-management`,
`tasks-update`, `tasks-memory`, `tasks-boards`, and `tasks-remove`.

The board, milestone/task details, and dashboard assets are tracked; only
runtime state, dependencies, and `.tasks/secure/` are gitignored. Before a
cross-machine push, update both the board and the exhaustive tracked handoff
under `docs/agents/handoff/`.

**Crate name:** `tr300` (lowercase, no hyphen — used by `cargo install tr300` and as the library import path `tr300`)
**Canonical binary:** `tr300` (no hyphen — set via `[[bin]] name = "tr300"`)
**Packaged full command alias:** `report` (`src/bin/report.rs`), installed beside
`tr300` by every v4.4+ distribution, including Cargo. It forwards every argument
to that exact sibling and preserves canonical help/version output, streams, and
exit status. Both names support all maintenance actions.

The crate exposes the canonical binary (`src/main.rs`), the forwarding binary,
and a library (`src/lib.rs` with public `generate_report()`, `format_bytes()`,
etc.) — keep all surfaces working when refactoring.

`tr300 install` and `report install` configure optional guarded shell auto-run;
neither is required to make `report` available on PATH. Current profile blocks
request the configured startup report. Fast fits the terminal and Full prints every row.
Auto chooses between them using the current session. Profile blocks contain no alias definition. Rewriting an owned
legacy TR-300 block retires its old alias, while foreign aliases/functions are
preserved and produce a shadowing warning when detected. Complete uninstall
removes both commands only with matching ownership evidence; an old
single-binary receipt never authorizes deleting a generic `report` sibling.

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

## Development Commands

```bash
cargo build                      # Debug build
cargo build --locked --release   # Release build
cargo test --locked --workspace --all-targets # Run all unit/integration targets
cargo test --locked --target x86_64-apple-darwin --workspace --all-targets # Rosetta/Intel target on Apple Silicon
cargo test --lib                 # Library tests only
cargo test --test integration    # Integration tests (assert_cmd-based, in tests/integration.rs)
cargo test <test_name>           # Single test by name
cargo clippy --locked --all-targets --workspace -- -D warnings # CI lint
cargo fmt --all -- --check       # Check formatting
cargo audit                      # Blocking RustSec dependency gate
cargo run -- --fast              # Quick run (skips slow collectors)
cargo run -- --json              # JSON output
cargo run -- --ascii             # ASCII fallback mode
cargo run -- --report            # Explicitly save a full Markdown report
cargo run -- -r                  # Same save action
cargo run -- --save              # Same save action
cargo run -- -s                  # Same save action
cargo run -- update              # Self-update from GitHub releases
cargo run -- --update            # Self-update from GitHub releases
cargo run -- install             # Configure optional shell profile auto-run
cargo run -- uninstall           # Interactive profile/binary cleanup
```

## Architecture

### Data Flow

1. **CLI parsing** (`src/cli.rs`) — `Cli` struct via clap derive macros
2. **Collection** (`src/collectors/mod.rs`) — `SystemInfo::collect_with_mode()` spawns 7 threads via `std::thread::scope` to gather data in parallel
3. **Rendering** (`src/report.rs`) — Converts `SystemInfo` → table or JSON string
4. **Output** (`src/render/table.rs`) — Draws Unicode/ASCII fixed-width tables

### Key Architectural Constraints

- **`src/cli.rs` must use `//` comments, not `//!`** — `build.rs` uses `include!("src/cli.rs")` to generate man pages via `clap_mangen`, and inner doc comments fail in that context.
- **Table rendering uses `unicode-width`** for display column calculation. Use `UnicodeWidthStr::width()` instead of `.chars().count()` in `render/table.rs`.
- **Fixed-width columns** are 12-char labels, 32-char data, 51 total width including borders.
- **Thread panics are caught** — collector threads use `.unwrap_or_else()` instead of `.unwrap()` on join handles, returning errors gracefully.
- **Shared utility** — `format_bytes()` lives in `src/lib.rs`; the per-module methods in `disk.rs`, `memory.rs`, `network.rs` delegate to it.
- **JSON generation is structured** — `report.rs` builds a typed
  `serde_json::Value` and serializes it once. The compatibility `escape_json()`
  helper delegates to `serde_json`; do not reintroduce hand-built JSON.
- **UTF-8 / ASCII auto-fallback** — `main.rs::is_utf8_locale()` checks `LC_ALL`/`LC_CTYPE`/`LANG` on Unix and force-applies `--ascii` if none indicate UTF-8. Windows is treated as UTF-8 because `enable_utf8_console()` calls `SetConsoleOutputCP(65001)` when stdout is a terminal. Don't add code that prints box-drawing chars before this auto-detection runs.
- **Markdown saving is explicit-only** — Ordinary full/fast/JSON runs never
  call the writer. `-r`/`--report`/`-s`/`--save` request a full-table save;
  clap rejects save with fast/JSON/action modes. `--no-save` is a hidden
  compatibility no-op. The writer still uses the OS Downloads directory,
  `create_new`, collision suffixes, sync/cleanup, and never follows/overwrites
  an existing symlink/path.
- **Collector subprocesses use bounded helpers** — optional platform probes
  go through `src/collectors/command.rs`, which concurrently drains both pipes,
  caps output at 8 MiB, enforces fast/normal/slow budgets, and terminates the
  Unix process group or a best-effort Windows Job Object on timeout. Never
  replace this with raw `Command::output()` plus polling.

### Platform-Specific Code

Uses `#[cfg(target_os = "...")]` conditional compilation. Platform collectors live in `src/collectors/platform/`:
- **linux.rs** — `/proc`, `lscpu`, ZFS commands
- **macos.rs** — quick `sysctl`/`sw_vers`/`scutil`/`pmset`/`ioreg` fallbacks
  plus one structured full-mode `system_profiler` snapshot. Rosetta requests
  the native arm64 profiler slice so model/display/battery facts describe the
  host, while architecture still names the translated process. Unique hardware
  identifiers are intentionally excluded.
- **windows.rs** — WMI queries via the `wmi` crate, Win32 API, registry

Windows-specific accuracy rules are extensive — load the **`windows-accuracy`** skill before editing `windows.rs`.

### Fast Mode (`CollectMode::Fast`)

`-f`, `--fast`, and `fast` skip slow optional probes and use the startup renderer
for interactive tables. `tr300` and `report` start with Full for manual runs and
Fast for auto-run. The account's `--config` screen controls both preferences and
auto-run enrollment. Settings use Ratatui with arrow keys, Enter and Esc and
restore the shell before printing reports or asking for uninstall confirmation.
What Fast skips varies by platform collector.

Thermal rows (`CPU TEMP` / `GPU TEMP`) render in both modes when trusted data
exists. Linux uses pure sysfs, chooses the hottest valid sensor deterministically
within the preferred class, honors hwmon fault state (unreadable/malformed fault
state rejects the channel), recognizes `soc_thermal`, and falls back to a
cpu/soc-labeled thermal zone. Windows probes `nvidia-smi` only after NVIDIA
adapter detection and uses `CommandTimeout::Fast` or `Normal` with the
collection mode; Windows CPU temperature stays `None`/JSON `null` because ACPI
zone identity does not prove CPU ownership. Per-adapter Windows temperatures
can also come from D3DKMT. The aggregate Windows GPU temperature retains its
NVIDIA source. macOS reports no thermals. Absence
omits the table/Markdown row; additive schema-v1 JSON keys are
`cpu.temperature_c` / `cpu.gpu_temperature_c`.

Linux battery selection rejects contradictory `scope=Device`/`present=0`
evidence, accepts well-formed `*_now` or `*_avg` measurements including valid
signed current/power values, cross-validates compatible capacity pairs, and is
deterministic. The historical Raspberry Pi "30%" source is not proven until
physical sysfs diagnostics are captured. The macOS `pmset` fallback requires
an `-InternalBattery-N` record and cannot fall back to a stray percentage.

Candidate benchmark contract: seven alternating Windows full-mode runs per
version yielded medians of 5146.9 ms before and 2120.2 ms after (~3026.6 ms,
58.8%, 2.43×). Eleven alternating fast-mode runs per version yielded 257.3 ms
and 260.4 ms medians; the measured +1.2% is background-level, so never claim a
fast-mode gain from this change. PR #14 exact head `8f5919b` passed the complete
local, hosted, security, review, and benchmark gates before merge as `2f997d2`;
exact-main CI run `32766014047` passed all 19 jobs. These results do not
establish AMD64 Linux/Raspberry Pi physical acceptance.

### Build Script (`build.rs`)

Auto-generates `man/tr300.1` man page at build time using `clap_mangen`. Reads CLI definition via `include!("src/cli.rs")`.

## GPU collection

Both executable names share the Rust GPU collector. Keep adapter identity with each reading and retain missing measurements as optional. Only the full report and GPU command may sample interval-based Windows counters. The adaptive startup renderer uses readings that fit the fast collection budget. See [Microsoft’s WDDM GPU counter definitions](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/) and [Linux amdgpu thermal and power interfaces](https://docs.kernel.org/gpu/amdgpu/thermal.html).

## Code Patterns

### Adding a New Collector Field
1. Add field to `SystemInfo` in `src/collectors/mod.rs`
2. Collect the value in the parallel thread scope in `SystemInfo::collect_with_mode()`
3. Add row in `generate_table()` in `src/report.rs`
4. Add field to JSON output in `generate_json()` in `src/report.rs`

### Error Handling
Custom error types in `src/error.rs` using `thiserror`:
- `AppError::SystemInfo` — Collection failures
- `AppError::Platform` — Platform-specific failures
- `AppError::Io` — File/IO errors
- `AppError::Config` — Configuration errors
- `AppError::Wmi` — WMI query failures (Windows only)

## Edit-Time Rule Skills (load before touching a subsystem)

The load-bearing "what to do / what not to undo" rules for each subsystem live in a
trigger-loaded skill. **Before editing one of these areas, load its skill** — it has the full
rules. The skills auto-load when their description matches your prompt, and a `PreToolUse` hook
([`.claude/hooks/edit-time-reminder.ps1`](./.claude/hooks/edit-time-reminder.ps1)) injects the
matching reminder when you edit one of the paths below, so the invariant surfaces even if the
skill didn't trigger. Deep rationale for every rule: [`docs/architecture-decisions.md`](./docs/architecture-decisions.md).

| If you're editing… | Load skill | Load-bearing tripwires (full rules in the skill) |
|---|---|---|
| `src/install/**` (auto-run / rc-file, exec-policy, uninstall) | `windows-install` | `atomic_write` never `std::fs::write` (and resolves a symlinked rc target so the link survives, E3); `check_marker_balance` before any mutation; exec-policy preflight before `$PROFILE`; `fail_install` for fs errors |
| `src/collectors/platform/windows.rs` (any Windows field) | `windows-accuracy` | WMI on a fresh worker thread (COM init); PSCore version by `(u64,u64,u64)` tuple, not string sort; Win11 = `CurrentBuild >= 22000`; no `net user` for last-login |
| `wix/**`, `wix-corporate/**`, `inno/**`, `windows-installers.yml`, `release.yml`, `src/update.rs`, `src/migrate.rs` | `windows-distribution-and-update` | the four product GUIDs are PERMANENT; registry `InstallSource` marker strings in lockstep (installer / `update.rs` / JSON); keep SHA256 + post-install verify; preserve both checked-in `release.yml` customizations (legacy aliases + fail-closed Apple trust) |
| `CHANGELOG.md`, `HUMAN_CHANGELOG.md` | `tr300-changelog` | update both in the **same commit** (strip technical noise from the human mirror) |
| `Cargo.toml` `rust-version`, `rust-toolchain.toml` | (§ MSRV policy below) | bump both in lockstep; keep `components = ["rustfmt", "clippy"]` |
| a change end-to-end | `tr300-dev-workflow` | scope the plan/tests/review to the risk; keep hooks/signing; a release needs exact-main full CI and proven crate bytes |
| cutting / shipping a release | `release` | full ordered release procedure + fix-forward loop |

### Summaries for the high-traffic Windows subsystems

These three are the most frequently touched; their full rules are in the matching skill.

**`windows-install`** — install/uninstall flow (`src/install/`):
- **Shell-profile write safety (v3.15.2+).** All rc-file mutations route through `atomic_write` / `backup_once` / `check_marker_balance` in `src/install/mod.rs` (write-temp-then-rename; check marker balance *before* mutating). Never `std::fs::write` — the non-atomicity is the bug that truncated `~/.bashrc`.
- **Alias-collision warning (v3.15.3+, F17).** Read-only scan of rc files / PATH for an existing `report` before writing; best-effort, non-blocking, no subprocess.
- **Windows exec-policy preflight (v3.14.4+).** Set `RemoteSigned` for `CurrentUser` only when `Restricted`/`Undefined`, *before* writing `$PROFILE`; never widen, never touch `AllSigned`/`LocalMachine`; non-fatal.
- **Windows install error advisor (v3.14.5+).** fs failures route through `fail_install()` — rich stderr guidance (OneDrive vs AD/Intune/AppLocker/AV), then a concise `AppError`; always close with "manual `tr300` still works from the prompt."
- **Uninstall is interactive** (`ProfileOnly` / `Complete` / `Cancel`) — don't bypass the prompt.

**`windows-accuracy`** — Windows collectors (`src/collectors/platform/windows.rs`):
- Many rules encode OS/microcode quirks that look like bugs but aren't (Intel hybrid CPUID leaf 16h → 0; VBS vs Hyper-V; Fast Startup uptime). Don't "fix" them.
- OS via registry (Win11 = `CurrentBuild >= 22000`); arch via `IsWow64Process2`; hypervisor via CPUID leaf `0x40000000`.
- **WMI batch runs on a fresh worker thread** (COM init) — don't move it to the caller's thread (F22). 8-state native battery; native socket count; registry-prefer GPU; PSCore version by semver tuple; terminal via parent-process walk (cap 10 levels).
- VPN-aware default route via `GetBestInterfaceEx`; Fast Startup uptime annotation (full-mode only).
- **Minimum Windows: 10 1511 (build 10586)** — `IsWow64Process2` is statically linked; Win7 fails to load (F21).

**`windows-distribution-and-update`** — installers + self-update (`wix/`, `wix-corporate/`, `inno/`, `windows-installers.yml`, `src/update.rs`):
- Four first-class installers per release (Global / Corporate × MSI / EXE). **The four product GUIDs are PERMANENT** — regenerating breaks in-place upgrades. Corporate MSI source lives at `wix-corporate/` (not `wix/`) and is built by bare `candle`+`light` in `windows-installers.yml`; `release.yml` is cargo-dist-generated with checked-in alias and fail-closed Apple signing/notary customizations (preserve both).
- Scoped `InstallSourceGlobal` / `InstallSourceCorporate` markers plus the
  legacy marker discriminate Windows MSI/EXE origin and are accepted only when
  scope matches the running path. A missing marker is recovered only from one
  unambiguous ARP registration. Cargo/cargo-dist/macOS PKG use their own
  metadata/receipt; the Mac package ID/version/scope, payload path, per-file
  owner, and Developer ID product identity must match the running binary. Path or
  receipt presence alone never authorizes a cross-format update.
- Fresh MSI launches use WiX `AllowDowngrades='yes'`, so v4.1.0-and-newer
  packages replace same-edition older, newer, or same-version MSI products.
  This is explicit-install intent only; the updater never resolves backward,
  and immutable pre-v4.1.0 installers may still block their own downgrade.
- Self-update preserves the detected channel: pinned Cargo (+ best-effort
  `rustup update stable`), exact-tag cargo-dist shell/PowerShell with the
  recorded prefix, registry-driven MSI/EXE, or verified macOS DMG/PKG. Unknown
  origins do not mutate. Bounded
  downloads land in a private randomized staging directory with explicit cleanup;
  **SHA256 sidecar verify + post-install `--version` check are load-bearing**
  (msiexec exit 0 does not prove binary replacement), while the checksum is
  described as corruption/mismatch detection rather than an independent
  signature; `is_newer` is semver-prerelease-aware. Public names are
  versionless, but all update bytes are pinned to the once-resolved exact tag.
- Windows user-scoped Cargo, PowerShell, Corporate MSI, and Corporate EXE
  updates must use the live-image transaction in `src/update.rs`: rename the
  running image to the strictly named private sibling, recreate and verify
  `tr300.exe`, roll back a failed strategy, and let only the verified new binary
  perform delayed cleanup. Do not replace this with Cargo `build.rs` mutation,
  a direct overwrite, an arbitrary elevated helper, or cross-channel fallback.
  Hosted release discovery may reuse `GITHUB_TOKEN`/`GH_TOKEN`, but the value
  must never enter output or persistent state.
- Windows Global MSI/EXE use the same transaction inside a strict elevated
  worker: the ordinary parent resolves the exact channel/version, then native
  [`ShellExecuteExW`](https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw)
  `runas` starts only `msi_global`/`exe_global` with one UAC
  prompt and a validated same-parent Program Files backup. The parent waits on
  the process handle and alone emits final JSON; the worker cannot rediscover
  or switch channels. Preserve its rename/verify/rollback/elevated-cleanup
  boundary and do not substitute PowerShell elevation or rely on
  [Restart Manager](https://learn.microsoft.com/windows/win32/rstmgr/about-restart-manager)
  to preserve the updater.
- Likely antivirus/Group Policy/filesystem blocks during staged create/write/
  sync/launch become `PolicyBlocked`: stop the channel, retain the current
  install, return exit 2 with official manual-release guidance, and never offer
  a force/direct binary replacement path. Cleanup failure is diagnostic; it
  does not turn a verified successful update into a false failure. Failed JSON
  includes `manual_install_url`; a known installer channel also includes
  `exact_installer_url`; blocked JSON additionally includes
  `official_releases_url`.
- **Cross-method convergence (`tr300 migrate-cleanup`):** hidden subcommand (`src/migrate.rs`; hidden flags in `cli.rs`) bounded to the allowlisted TR-300 binary and exact cargo-dist receipt. Legacy direct calls without `--strict` retain v3.17 advisory semantics; every current Windows native MSI/EXE passes `--strict`, exposes no checkbox/task opt-out, and must fail visibly when requested ownership cannot converge. Strict Cargo/receipt cleanup prevalidates the pair and quarantines/restores the prior binary transactionally. It never deletes cargo/rustup, the shared Cargo PATH entry, Downloads, unrelated receipts, or the running image. Registered or exact-path orphaned opposite-scope Windows products stop before mutation; the managed PowerShell wrapper is the supported cross-scope path. WiX uses deferred `Impersonate='yes'` `FileKey`, `Return='check'` actions. Inno extracts the candidate for a strict non-mutating `PrepareToInstall` preflight before MSI removal/files and reconfirms after registration; Global Inno uses `ExecAsOriginalUser`. The direct Mac PKG does not invoke this cleanup: its non-mutating `preinstall` checks the standard managed paths `~/.cargo/bin/tr300` and `~/.config/tr300/tr300-receipt.json` in every `/Users` home, including dot-prefixed unregistered residue, plus all eligible local Directory Service homes, independent of console or launch environment. It enumerates only those fixed parent levels and fails closed on abnormal or unlistable intermediates, uses pre-macOS-12-compatible plist parsing, and accepts only target volume `/`. Since 4.5 the separate `postinstall` registers terminal startup through a root-owned helper in `/Library/PrivilegedHelperTools`. Per-account Bash enrollment runs with the account’s identity. Unix Complete uninstall separately removes an exact running managed binary/receipt pair transactionally after the user refreshes through the receipt-aware managed installer and before the PKG is launched. **Edition paths, marker strings, product identities, and receipt paths stay in lockstep** with installers and `update.rs`.

## Output & Runtime Contracts

### Elevation Tier (v3.10.0+)

TR-300 detects whether the current process is elevated (Unix `geteuid() == 0` / Windows `IsUserAnAdmin()` from shell32 — declared as a manual `extern` since `winapi-rs` doesn't bind it) and surfaces this via `SystemInfo.is_elevated`, plus a dim footer hint below the table on platforms where elevation unlocks more data.

- `tr300::is_elevated()` (in `src/lib.rs`) — runtime detection.
- `tr300::platform_has_elevated_data()` — compile-time per-target constant:
  `true` only on Linux. Windows/macOS do not make a blanket promise because a
  missing BitLocker/FileVault result does not prove elevation would fix the
  optional probe.
- `report::should_render_elevation_footer(is_elevated, mode, no_elevation_hint)` — the gate. Returns `true` only when the user is unelevated, on a platform with elevated data, in `Full` mode (never in `Fast` — the auto-run prompt must stay free), and hasn't passed `--no-elevation-hint`.
- `report::render_elevation_footer(use_colors)` — emits the Linux line with
  ANSI dim (`\x1b[2m...\x1b[0m`) when colors are enabled, plain text otherwise.
  The current user-facing hint is `Run with sudo for SMBIOS RAM module details`.

When adding a new elevated-only collector (e.g. `dmidecode` on Linux), gate it on `info.is_elevated` and let the footer hint cover the unelevated case rather than rendering a stub or warning row inside the table.

### JSON Schema Versioning (v3.10.0+)

Top-level `schema_version` (currently `1`) and `collection_mode` are on every
report JSON output. Defined as `report::SCHEMA_VERSION`. Bump only on
**breaking** schema changes—renames, type changes, or removals. Additive keys do
not require a bump. Current additive context includes OS build/codename/session
uptime; boot/display; default-route/SSH scopes; explicit physical/logical CPU
counts; frequency provenance; raw and normalized load units; root mount/
filesystem; disk available/value definitions; memory available/swap/value
definitions; and exact uptime. Optional absence means the collector could not
establish the value reliably within its budget.

`cpu.cores` remains the logical processor count for compatibility.
`cpu.load_*` is normalized percent of logical capacity; Unix-only
`cpu.load_raw_*` is the runnable-queue average. `disk.used_bytes` means allocated
bytes while `disk.available_bytes` is caller-available capacity. Memory JSON
must preserve the collector's `usage_definition` and `availability_definition`.

Top-level `elevated: bool` and `elevation_unlocks_more: bool` are also emitted on every JSON output. The latter is `true` only when the platform has elevated-only data AND the user isn't currently elevated — i.e. `true` indicates "re-running with sudo/Administrator would give you more". On macOS this is always `false`.

### Disk and memory semantics — do not "simplify"

Choose one system/root volume: `/`, the normalized Windows system drive, then
one largest fixed volume, then a removable fallback only when no fixed volume
exists. Never sum mounts—APFS/BTRFS/ZFS/bind/container mounts may overlap, and
Windows drives can be independent resources.

Disk used = total minus all-free blocks; available = capacity available to the
current caller. Those values need not sum to total because of reservations and
quotas. On macOS, memory used = active + wired + compressed from `vm_stat`, and
available is its exact total-minus-used complement. Other OSes use OS available
memory and derive used as total-minus-available. Full rationale and rejected
alternatives are in `docs/architecture-decisions.md`.

## MSRV policy

MSRV is pinned in **two files that move in lockstep on every bump**:

1. **`Cargo.toml` `rust-version = "1.95"`** — cargo-side; produces the user-facing `error: package tr300@X.Y.Z cannot be built because it requires rustc N.M ...` for users on older toolchains.
2. **`rust-toolchain.toml`** at repo root — rustup-side override. **Both fields are required:**
   ```toml
   [toolchain]
   channel = "1.95"
   components = ["rustfmt", "clippy"]
   ```
   - `channel` — `release.yml` is cargo-dist-generated and has NO rustup setup step; without this, runners use their pre-installed rustc (<1.95) and the build fails with `error: rustc … is not supported`. This was the v3.13.1 fix.
   - `components` — when rustup honors a `rust-toolchain.toml` it installs only the default profile and **ignores any action-level `components:` field** in `ci.yml`, so the list must live here or the `fmt`/`clippy` jobs fail.

Use a **minor pin** (`"1.95"`, not `"1.95.0"` and not `"stable"`). **On every MSRV bump, edit both files in the same commit.** Full reasoning, the three rejected alternatives, and the v3.13.1 two-commit fix-forward narrative: [`docs/architecture-decisions.md` § "MSRV policy"](./docs/architecture-decisions.md#msrv-policy-v3111-addendum-v3131).

## Development Workflow

Use a focused plan when dependencies or uncertainty warrant it, implement the
change, run relevant checks, obtain proportionate review, and merge the
protected PR. [`tr300-dev-workflow`](./.claude/skills/tr300-dev-workflow/SKILL.md)
has the details. There is no mandatory runtime-specific seven-phase ceremony,
named review/commit agent, fixed number of PRs, per-PR documentation block,
automatic memory write, or automatic version bump.

Record-only Markdown gets fact/link/encoding review and `git diff --check`.
Code and operational policy changes get focused local tests plus full CI;
security/platform/installer/workflow changes get focused independent review.
Repeat affected or failed checks after a correction, reusing passed evidence
for identical inputs. New published package/artifact bytes require a release;
repository-only documentation, skills, CI, and evidence do not automatically
change the version. Keep paired changelogs aligned when actual release notes
change. Record one evidence/closure receipt and link its real checks, without
another PR solely to record the previous record PR's CI.

## CI

Six persistent GitHub Actions workflows guard release quality and publication.
The one-time Apple secret migration workflow was removed after the completed
environment-secret cutover. Full job-by-job detail and local-
repro commands are in the
[`tr300-dev-workflow`](./.claude/skills/tr300-dev-workflow/SKILL.md) skill):

- **`ci.yml`** — classify every main push and PR through
  `scripts/ci_policy.py`. The positive record-only allowlist is root
  `AGENTS.md`, `CLAUDE.md`, `CODEX_PROJECT.md`, `MASTER_PLAN.md`, `TESTING.md`,
  plus Markdown under `docs/` and `.tasks/`; other paths or ambiguous evidence
  select full. Full CI shares tests/release build/smokes on five runners:
  Linux x86_64/ARM64, native macOS ARM/Intel, and Windows. Linux x86_64,
  macOS ARM, and Windows retain warmup/five-run median below 1500 ms before
  native fixtures. Existing audit, dist-plan, workflow/provenance, Windows
  bootstrap/MSI/Inno, and native Mac fixtures remain. Stable `CI gate` first
  validates classifier/heavy-job results; then exactly one mode marker runs,
  `Full CI qualification` or `Documentation CI qualification`, with the other
  skipped. Release consumers require gate/full marker from the same current
  attempt; registry preflight additionally checks marker exclusivity. The
  designed allocation is 15 full jobs or three record-only jobs, not a hosted timing
  claim. Release consumers require full qualification, never docs qualification.
- **`release.yml`** — skips PR plans for the exact record-only path allowlist;
  real release inputs retain cargo-dist v0.31.0, exact stable-tag-triggered
  (`vX.Y.Z`); read-only builders with no persisted checkout/signing/publication
  credential plus fresh checkout-free Apple signers and
  publisher. It renders the MIC-1 wrappers and creates only a private exact
  24-asset draft.
- **`crates-publish.yml`** — its read-only preflight waits for the exact-main
  CI/current attempt and exclusive qualification marker. Documentation mode
  only proves an existing unyanked version using public metadata/bytes,
  immutable tag ancestry, and unchanged packaged Git inputs, without Cargo
  compilation/packaging/dry-run or OIDC. Full unchanged-package maintenance
  can use that same proof. Only full mode may reach new publication, where a
  read-only Cargo 1.95 validator proves the
  package bytes; a fresh protected
  `crates-io` runner executes no package code while a short-lived OIDC token is
  present, publishes with `--no-verify`, and verifies public hash/provenance.
- **`windows-installers.yml`** — after the private cargo-dist draft, uses the
  x64 and ARM64 release ZIPs to build both editions in MSI and EXE formats. A
  fresh publisher uploads the eight installers and their checksums to the
  private draft, bringing it to 40 assets.
- **`windows-installer-validation.yml`** — disposable Windows jobs validate
  the exact private 40-asset set before publication, attest fresh installs plus
  authenticated direct prior-to-candidate transitions/uninstall/takeover while
  public `latest` remains unchanged, and run the real updater-to-candidate
  matrix only after finalization.
- **`macos-installer.yml`** — binds exact Release-run inputs, uses fresh
  `apple-signing` jobs for credentials, validates native ARM/Intel scoped-home
  managed refusal, checksum-bound public-v4.2.2-managed refresh and
  receipt-aware preparation, PKG/DMG lifecycles, native upgrades, and
  PKG-to-managed takeover, consumes the exact Windows acceptance proof, and is the sole fresh
  publisher that may expose the exact 44-asset stable release.

Workflow sequencing is product logic. Apple-signing and contents-write jobs are
fresh boundaries: no checkout, repository script, or package/dependency code may
precede or run with Apple secrets or a Release write token. The fresh crates
publisher is the deliberate exception: it checks out only the exact SHA with
read-only GitHub authorization and no persisted checkout credential, then runs
no repository or package code while the short-lived OIDC token exists. Fresh
no-checkout draft resolvers/freezers may hold `contents: write` only because
GitHub requires push access for private-draft enumeration/download; checked-out
builders and candidate execution remain read-only. Provenance prep binds fixed
artifact IDs/digests, run attempts, repository, tag/current-main SHA, and byte
inventories. Keep Xcode 16.4 architecture checks input-first as
`lipo <file> -verify_arch arm64 x86_64` in builder and validator. A second-hop
`workflow_run` does not retain transitive tag identity; each resolver peels the
tag and validates the upstream workflow ID/path/event/repository/SHA/attempt and
Release target rather than parsing a title or assuming context propagates.

Every workflow job that checks out source uses `actions/checkout@v6` on Node
24. Keep the branch CI and crates workflow aligned with the release and
supplemental installer workflows; do not reintroduce the deprecated Node
20-based checkout v4 action.

Reproduce locally: `cargo fmt --all -- --check && cargo clippy --locked
--all-targets --workspace -- -D warnings && cargo test --locked --workspace
--all-targets && cargo build --locked --release --workspace && cargo audit`.

### Intel macOS coverage policy

**Current contract (v4.1.0):** native `macos-15` Apple Silicon and
`macos-15-intel` are blocking for shared/macOS release changes. The old
capacity-constrained `macos-13` exception and Rosetta-as-primary-Intel evidence
are retired. Rosetta may remain supplemental, but it never substitutes for the
native Intel build/install gate. A physical Intel Mac is optional unless the
hosted runner exposes a GUI-only defect.

### Enforced macOS trust path and Alienware freeze

`.github/workflows/release.yml` first builds unsigned Apple archives without
credentials, then passes fixed artifacts to fresh, checkout-free
`apple-signing` jobs. Inline system-tool logic imports each Developer ID
certificate into an ephemeral keychain, resolves the exact identity/fingerprint,
signs `tr300` with identifier `com.qubetx.tr300`, hardened runtime, and timestamp,
requires Apple Notary Service `Accepted`, verifies the leaf/authority/Team ID,
repackages the exact bytes, and emits a fixed signed artifact. Missing
credentials or any Apple failure blocks the private draft; never add an
unsigned fallback. The package workflow applies the same data-only-prep/fresh-
secret boundary to its Installer/Application/notary credentials.

The Apple cutover completed on 2026-08-24: secrets now exist only in the
protected `apple-signing` environment, repository copies and the temporary
migration token were removed, native Apple Silicon and Intel preflights passed,
and PR #16 removed `apple-secret-migration.yml`. Routine releases must use that
steady-state boundary without recreating repository-scoped Apple secrets or a
migration workflow. A future credential rotation still requires fresh native
preflight proof before a tag.

Native Apple signer and installer workflow blocks must parse under the hosted
system `/bin/bash` 3.2. Do not use associative arrays, `mapfile`, or `readarray`
in those jobs. Both native Mac CI legs syntax-check the affected inline blocks
and classified tag-only build-matrix Bash blocks, execute the exact
checkout-free signer staging, and run the exact installer inventories against
positive and fail-closed fixtures before a release tag is eligible. Exact
inventories use non-following Python standard-library file inspection rather
than requiring a newer shell.

The cargo-dist archives still contain a bare standalone CLI and therefore use
Apple acceptance plus `codesign --verify --strict`; a bare-binary
`spctl --type execute` message that the code is valid but not an app is expected.
The native installer path is a directly distributed signed PKG. It must be
notarized, stapled, and Gatekeeper-assessed. The compatibility DMG contains the
byte-identical PKG and must independently pass the same container trust gates.

Secret names (values never enter git/docs/logs/tasks/handoffs):
`APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`,
`APPLE_INSTALLER_CERTIFICATE_P12_BASE64`,
`APPLE_INSTALLER_CERTIFICATE_PASSWORD`,
`APPLE_API_KEY_P8_BASE64`, `APPLE_API_KEY_ID`, and
`APPLE_API_ISSUER_ID`. Repository variables are
`APPLE_SIGNING_IDENTITY`, the full Developer ID Installer common name in
`APPLE_INSTALLER_SIGNING_IDENTITY`, and `APPLE_TEAM_ID`. The API key is least-privilege
Developer role and the selected certificate expires in 2031.

Apple credential issuance may be driven from Windows with OpenSSL, the Apple
Developer portal, and authenticated GitHub CLI; Apple signing tools themselves
run only on native hosted macOS. The Installer portal requires RSA 2048. Upload
secret bytes with raw GitHub CLI stdin (omit `--body`; literal `--body -` is the
string `-`), and rerun the disposable-PKG preflight after any P12/password/
upload change. Any shared, macOS, dependency, workflow, or
Apple-artifact change invalidates older proof until native `macos-15` Apple
Silicon and `macos-15-intel` tests are green. Installer changes additionally
require signed/notarized/stapled direct-PKG and compatibility-DMG gates on both
architectures.
A physical Mac is optional unless CI exposes a GUI-only defect.

## Release Process

Uses **cargo-dist** (v0.31.0). For new package/artifact bytes, the procedure —
version decision →
reviewed PR → exact-main CI → automatic trusted-OIDC crate publication → tag →
private 24-asset draft → Windows 40-asset assembly/acceptance → macOS 44-asset
finalization → public smokes → fix-forward — is the
[`release`](./.claude/skills/release/SKILL.md) skill, with [`AGENTS.md`](./AGENTS.md)
§ "Release checklist" as the canonical doc list. Load-bearing invariants:

**Current scope:** Alienware Windows evidence is part of the release line. AMD
Linux/Pi 4 checks remain open. They never substitute for or waive native
Apple-Silicon/Intel, package/security, exact-SHA CI/crates, Apple notarization,
and release-asset gates.

- A new published version updates package/version records and affected docs
  in lockstep (including paired changelogs). Repository docs/CI/skills/evidence
  do not automatically create a product release.
- Commit `release: vX.Y.Z - <summary>` on a branch; merge the PR only after all
  required checks pass and review threads resolve.
- A same-repository push to `main` automatically triggers both CI and
  `crates-publish.yml`; the publisher waits without a registry credential for that exact SHA's
  successful CI result. Require its trusted
  OIDC/public-byte provenance; no manual publication dispatch belongs in the
  normal path.
- **Tag only after exact-main `CI gate` plus `Full CI qualification` and
  automatic crate publication are proven.** Documentation qualification has no
  authority to publish a new crate or native assets.
  Create `git tag vX.Y.Z` and push the single tag explicitly — never
  `git push --tags`.
- `release.yml` creates a private 24-asset draft. `windows-installers.yml` takes
  it to 40, private Windows validation attests those exact bytes, and only
  `macos-installer.yml` may add four native assets and publish the exact 44.
  Require post-public updater/Linux/macOS smokes before homepage/final closure.
- v5.5.0 is the current public GitHub distribution. The historical v5.4.1
  publication recorded the 5.3.0 managed updater failure on Windows ARM64.
  [5.4.1 publication record](docs/agents/handoff/2026-12-07-v5.4.1-gpu-publication.md)
  Historical complete baselines include v5.4.2, v5.3.0, v5.2.0, v5.1.0, v5.0.0, v4.5.1, v4.5.0, v4.4.4, v4.4.0 and v4.3.12. Preserve the failed v4.4.1/v4.4.2/v4.4.3
  tags and private v4.4.2/v4.4.3 drafts. The v4.3.0 through
  v4.3.11 crates/tags stay published and
  immutable; v4.3.5, v4.3.6, v4.3.7, and v4.3.8 each have one exact private 24-asset
  GitHub draft. A read-only downstream token cannot enumerate those drafts
  because GitHub requires push access for draft visibility; the automated
  chain must carry and rebind an exact release identity across that boundary
  without weakening the read-only builder scopes. Native Apple workflow blocks must parse
  under system `/bin/bash` 3.2; both Mac CI legs syntax-check the affected jobs
  and execute the exact checkout-free signer-staging block before tagging.

`Cargo.lock` is intentionally tracked; both local verification and the publish
workflow use locked Cargo publication. The fresh OIDC runner executes no
package code while credentialed: read-only validation without a registry
credential has already built the normalized package, and authenticated Cargo
uses `--no-verify` only after
reproducing the exact expected bytes in an empty/config-free boundary. The
crate enforces `trustpub_only=true`; the completed one-time bootstrap is not
part of the steady-state release workflow. A manual OIDC probe is recovery
diagnostics only and never substitutes for the automatic exact-main run.

`allow-dirty = ["ci", "msi"]` is
intentional for the checked-in release customization and WiX source. After
changing `[workspace.metadata.dist]`, regenerate with `dist init` (the binary is
`dist`, not `cargo dist`) and preserve the legacy installer-alias step, the
managed-wrapper rendering, private-draft publisher, exact artifact custody, and
fresh Apple signing/notarization boundaries.

## HUMAN_CHANGELOG.md (companion changelog)

`HUMAN_CHANGELOG.md` at the repo root is the plain-English mirror of `CHANGELOG.md` — same `## [X.Y.Z] - YYYY-MM-DD` headers and the same `### Added` / `### Changed` / `### Fixed` / `### Internal` groupings, with the technical noise stripped so a non-technical reader can answer "what shipped and why should I care?" in 30 seconds. `CHANGELOG.md` stays authoritative for agents and contributors. **When you add or amend a `CHANGELOG.md` entry, update `HUMAN_CHANGELOG.md` in the same commit — never let one drift ahead of the other.** The full strip list (CI run IDs, SHAs, error codes, API/function names, registry paths, GUIDs, LOC/memory deltas, task IDs, MSRV strings), the keep list (platform/edition names, installer types, user-typed commands and flags, the user-facing benefit), and the voice rules are the [`tr300-changelog`](./.claude/skills/tr300-changelog/SKILL.md) skill.
