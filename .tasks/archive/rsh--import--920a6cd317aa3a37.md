# Task #rsh

Imported from Completed

- [x] **Ship v4.1.3 through exact-SHA hosted gates** - preserve v4.1.0-v4.1.2, qualify supported Mac ownership proof and every Windows transition including Global live-image repair, then tag and publish without bypassing a gate (needs #c8r) (ms #v41) (owner codex) (done 2026-07-18) #rsh
  - [x] Publish v4.1.0 CI, crates, and signed archives and record the failed supplemental DMG gate
  - [x] Publish v4.1.1 CI/crates/archives/Windows assets and retain its failed DMG/partial Windows evidence
  - [x] Commit, push, tag, and publish the immutable v4.1.2 hosted distribution
  - [x] Commit and push the v4.1.3 Global updater fix-forward to main
  - [x] Wait for exact-SHA v4.1.3 CI and crates.io publication
  - [x] Push only tag v4.1.3 and watch every release workflow

TT;DR: Preserve v4.1.0-v4.1.2, fix the Global Windows live-image defect forward as v4.1.3, then publish and audit the complete immutable distribution.

## Why

Direct operator order to implement and release the approved plan. The repository release workflow requires main CI and crates publication from the same commit before tagging; Apple/archive or installer failures must fix forward rather than mutate a tag.

## Plan

#c8r is complete. v4.1.2 passed exact-SHA CI/crates, cargo-dist, Windows packaging, and native ARM/Intel PKG-in-DMG publication. Post-release run 29644024006 then proved immutable native installer clients can be killed with `0xC000013A` after launching their exact replacement, before final JSON. Keep v4.1.0-v4.1.2 immutable. Qualify the strict one-UAC elevated Global worker and narrow legacy recovery matrix, rerun clean local gates, push v4.1.3, verify exact-SHA CI/crates, then create/push only `v4.1.3`. Watch every cargo-dist, Windows, native Mac, and disposable Windows validation job.

## Impact

Publishes a new crate version and immutable release assets. Premature tagging or skipped gates could strand a broken public version, so order is load-bearing.

## Acceptance

The exact release commit passes CI/crates; the immutable tag points at that SHA; all release workflows succeed without unsigned or cross-channel fallbacks.

## Verification

- [x] Clean-tree local release gates pass without `--allow-dirty`
- [x] v4.1.0 release SHA passed CI/crates and its supplemental DMG failure was retained as immutable evidence
- [x] Exact v4.1.2 release SHA passed CI/crates and every packaging workflow
- [x] Exact v4.1.3 release SHA passes CI and crates publication
- [x] Tag `v4.1.3` points at that exact SHA and every release workflow succeeds

## Status

Done. Exact v4.1.3 source `c5a25617b8b6438b1e7589e7518a1c1bd305ed64` passed CI 29645549130 and crates 29645665879 before tagging. Cargo-dist 29645718537, Windows packaging 29645855695, native Intel/ARM DMG/PKG 29645855688, and ten-job Windows validation 29645963379 all passed. The public immutable release has 30 assets; #rau records the byte audit. The separate Alienware installed transition remains #w413 because it requires a user-approved UAC prompt, not more release publication.

## Activity

- 2026-07-18 00:00 — task created from the release skill's exact-SHA sequence; waiting on Installer credentials (agent: codex)
- 2026-07-18 03:18 — Apple credential preflight passed on native ARM and Intel; task unblocked for final candidate commit and exact-SHA gates (agent: codex)
- 2026-07-18 04:00 — final review added exact PKG file-ownership proof, same-version MSI fixtures, immutable supplemental uploads, and the portable ADR contract; fmt, Clippy, 150 unit + 19 integration tests, release build, audit, package/publish dry run, dist plan, actionlint, Bash syntax, and diff checks passed (agent: codex)
- 2026-07-18 04:10 — committed the reviewed candidate locally and passed `cargo package --locked --list` plus `cargo publish --locked --dry-run` from a clean tree with no `--allow-dirty` bypass (agent: codex)
- 2026-07-18 04:20 — pushed `eb5d212`; exact-SHA CI run 29638116741 failed before tagging on Unix/macOS dead-code warnings plus actionlint 1.7.7 runner-label/shell findings. Retained the full channel taxonomy with explicit lint boundaries, target-gated download constants, upgraded actionlint to 1.7.12, and locally passed actionlint 1.7.12 + ShellCheck 0.11.0 (agent: codex)
- 2026-07-18 04:30 — isolated the Windows pipe-drain test's busy-host PowerShell cold-start flake; gave only the test a 10-second custom budget while retaining all production budgets/caps. Three isolated repetitions and the full 150 + 19 suite passed (agent: codex)
- 2026-07-18 04:40 — fix-forward candidate passed release build, audit, cargo-dist plan, 39-file package list, and `cargo publish --locked --dry-run`; the clean-tree package/publish run used no dirty-tree bypass (agent: codex)
- 2026-07-18 04:50 — exact-SHA run 29638544600 confirmed current actionlint recognized native Intel, then failed on Linux checksum helpers whose tests were Windows-gated and an Ubuntu ShellCheck SC2015; cancelled the already-doomed run, made checksum tests cross-platform, and replaced the notary log boolean chain with explicit control flow (agent: codex)
- 2026-07-18 05:00 — second fix-forward passed fmt, warning-denying Clippy, 150 + 19 tests, release build, actionlint, ShellCheck, Bash syntax, audit, dist plan, and clean-tree package/publish dry runs (agent: codex)
- 2026-07-18 05:30 — v4.1.0 exact-SHA CI 29638735899, crates 29638873747, and signed archive Release 29638940801 succeeded; supplemental DMG run 29639135342 failed before packaging because checkout cleaned the downloaded `upstream/` inputs (agent: codex)
- 2026-07-18 05:35 — cross-project Xcode 16.4 hosted evidence exposed input-last `lipo -verify_arch`; v4.1.1 now places checkout before download and keeps input-first architecture checks in builder/validator lockstep (agent: codex)
- 2026-07-18 05:50 — v4.1.1 local gates passed: fmt, actionlint/ShellCheck/Bash syntax, warning-denying Clippy, 150 + 19 tests, release build/smokes, audit, dist plan, package list, and publish dry-run. Added a CI semantic guard for checkout/download and `lipo` order (agent: codex)
- 2026-07-18 05:55 — v4.1.0 Windows packaging run 29639135337 succeeded, but chained validation 29639224625 skipped because second-hop `workflow_run` exposed `head_branch=main`; v4.1.1 now resolves exactly one release from upstream `head_sha`, with the resolver replayed successfully against v4.1.0 (agent: codex)
- 2026-07-18 06:40 — v4.1.1 exact source `09afdc6` passed CI 29639632790, crates 29639731682, Release 29639767064, and Windows packaging 29639898355. Mac run 29639898362 completed universal build/sign/notary/staple/mount/install on both architectures, then both validators rejected unsupported `pkgutil --verify`; no DMG published (agent: codex)
- 2026-07-18 06:55 — Windows matrix 29639998787 proved exact-SHA resolution and five clean channels, then exposed PowerShell child-host inheritance, an already-current portable assertion, and Inno's `MsiEnumRelatedProductsW` Pascal `var` buffer failure. v4.1.2 codifies supported replacements and real prior-release transitions in source, workflow, ADR, testing, handoff, and board (agent: codex)
- 2026-07-18 07:20 — v4.1.2 local candidate passed fmt, actionlint 1.7.12, ShellCheck 0.11.0, Git Bash syntax, warning-denying Clippy, 151 + 19 tests, release build/smokes, RustSec audit, cargo-dist plan, 39-file package list, publish dry-run, diff checks, and credential-material scan (agent: codex)
- 2026-07-18 07:35 — exact-SHA CI 29640782264 stopped before tagging on ShellCheck SC2129 in the dynamic resolver; Windows replay 29640785777 passed older-portable recovery but proved non-`var` `MsiEnumRelatedProductsW` still access-violated and that update JSON/stderr needed explicit emission. Replaced the direct DLL call with supported exact ARP registry enumeration; Inno Setup 6.7.3 compiles both sources locally (agent: codex)
- 2026-07-18 08:15 — CI 29641305931 passed 18/19 and isolated a GitHub-expression semantic-guard defect; Windows replay 29641313782 correctly reproduced immutable v4.1.1 behavior. A private Cargo v4.1.0→v4.1.1 fixture proved the running-image access denial, safe old-binary retention, and exact fresh Cargo convergence to one registration. Added transactional user-scoped image rename/verify/rollback/delayed cleanup, authenticated hosted discovery, compiled-current takeover gates, and honest legacy recovery validation; updated the reusable ADR and handoff (agent: codex)
- 2026-07-18 08:30 — final pre-commit source passed fmt, warning-denying all-target/all-feature Clippy, 153 unit + 19 integration tests, release build/version/JSON/ASCII smokes, RustSec audit, cargo-dist plan, actionlint 1.7.12, ShellCheck 0.11.0, Bash syntax, both Inno 6.7.3 compiles, cleanup-helper allow/refuse fixtures, diff checks, and tracked credential-material scan. The clean-tree package/publish gates run immediately after this commit (agent: codex)
- 2026-07-18 08:40 — candidate `44e74ac` passed clean-tree package/publish dry runs and workflow semantic validation, then exact-SHA CI 29642491361 correctly stopped on two non-Windows warning denials: a Windows-only rollback helper and a binding mutable only inside `cfg(windows)`. Target-gated the helper and shadowed the mutable path only on Windows; no tag was created (agent: codex)
- 2026-07-18 08:45 — the same run's compiled-source gate proved MSI→EXE now succeeds, then isolated the reverse Global EXE→MSI failure. The MSI had an exact AppId registry search but its Type 34 action supplied only relative `unins000.exe`; switched both editions to the registered full `UninstallString`, neutral `TARGETDIR`, checked deferred execution, and added exact ARP failure diagnostics (agent: codex)
- 2026-07-18 08:55 — candidate `62e0982` passed every non-source job reached and proved both Global takeover directions after the Type 34 fix; the source gate then isolated Corporate MSI→EXE. Made the supported ARP enumerator inspect/deduplicate both HKCU registry views explicitly (and both HKLM views for old Global coverage), with exact prior-registration and Inno-log evidence on any recurrence (agent: codex)
- 2026-07-18 09:10 — controlled Alienware install found the no-UAC Corporate per-user MSI registered its exact ARP product in HKLM64 while keeping the payload in `%LocalAppData%`; restored the machine's natural Global MSI 4.0.1 state and legacy marker, then made fresh Inno takeover search both views of both ARP hives without treating hive as a scope oracle (agent: codex)
- 2026-07-18 09:20 — local Corporate MSI→EXE and EXE→MSI both converged to exactly one v4.1.2 registration and matching scoped marker; teardown proved zero Corporate registrations/binaries and restored the natural Global MSI v4.0.1 plus legacy `msi-global` marker (agent: codex)
- 2026-07-18 09:45 — exact source `a94645b9f61432c403c129ef055b8ad2d3876d35` passed CI 29643258539 and crates publication 29643384988; immutable tag `v4.1.2` points at that SHA, cargo-dist 29643419013 passed, Windows packaging 29643558226 passed, and native DMG/PKG run 29643558237 passed build/sign/notary/staple/install/validation/publication on both architectures (agent: codex)
- 2026-07-18 10:05 — Windows matrix 29643664099 resolved the complete release and passed fresh-format choice, but its channel jobs stopped before their intentional exit-2 recovery assertions because GitHub's `pwsh` host promoted native nonzero exits under stop-on-error. The validation step now disables only native-command promotion and still asserts the captured exit/JSON/retained binary before exact same-channel recovery; immutable v4.1.2 assets are unchanged (agent: codex)
- 2026-07-18 10:15 — replay 29643849174 proved disabling native-command promotion alone did not make direct `& tr300 update --json` observable: MSI jobs again ended before the first runtime diagnostic. The harness now starts each updater as an isolated child with redirected files and reads the process object's exit code/JSON/stderr, so Restart Manager or old-client termination cannot kill the assertion control flow (agent: codex)
- 2026-07-18 10:30 — isolated replay 29644024006 passed Cargo, PowerShell, and both fresh-format jobs; all four immutable native installer updaters downloaded/verified the exact channel asset, reached its launch diagnostic, then exited `-1073741510` (`0xC000013A`) with zero JSON. This is a product live-image defect, not a harness exception (agent: codex)
- 2026-07-18 11:00 — began immutable v4.1.3 fix-forward: Global MSI/EXE now use one native `ShellExecuteExW` runas worker, strict version/channel/sibling validation, elevated rename/install/verify/rollback/cleanup, and parent-owned final JSON. The matrix recognizes only the exact historical termination tuple and separately exercises current Global same-version repair/cleanup. ADR, testing, plan, handoff, and board record the reusable decision (agent: codex)
- 2026-07-18 12:00 — dirty-tree candidate passed fmt, 158 unit + 19 integration tests, warning-denying all-target/all-feature Clippy, release build/JSON/ASCII/update/save/code-page/performance smokes, WiX 3.14.1 and Inno 6.7.3 source compiles, RustSec audit, six-target dist plan, actionlint, ShellCheck, Bash syntax, PowerShell parser validation, diff checks, and credential-material scan. Clean-tree package/publish gates follow the release commit (agent: codex)
- 2026-07-18 12:10 — committed candidate `fb27147`; its clean tree passed the 39-file `cargo package --locked --list` gate and full `cargo publish --dry-run --locked` verification without `--allow-dirty`. Documentation-only evidence flush follows, then the exact final SHA repeats the clean-tree gate before push (agent: codex)
- 2026-07-18 13:20 — exact source `c5a2561` passed CI/crates before annotated v4.1.3; Release, Windows packaging, native Mac, and all ten Windows transition jobs passed. Mac attempt 1's ARM release-edge probe was repeated fully and passed before DMG publication; task complete with all older tags/assets unchanged (agent: codex)
