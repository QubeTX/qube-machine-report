# TR-300 Master Plan

> Pickup-ready status and sequencing. Historical release detail belongs in
> `CHANGELOG.md` / `TESTING.md`; architectural rationale belongs in
> `docs/architecture-decisions.md`.

**Last updated:** 2026-12-13
**Public GitHub distribution / crates.io / working manifest:** 5.5.0 / 5.5.0 / 5.5.0

TR-300 **5.5.0** is the public GitHub release and unyanked crate at `cd3c58bfc26a429b0ca1be8cee67fbce7d00c98a`. GitHub release `480172932` has 44 assets. [5.5.0 publication record](docs/agents/handoff/2026-12-13-v5.5.0-performance.md)

The portable pair passed on the workstation. Windows still requires administrator consent to replace Global MSI 5.4.2. Keep the original install channel and verify both commands after elevation. See [measurements](TESTING.md#v550--2026-12-13) and task #perf55.

[5.4.2 publication record](docs/agents/handoff/2026-12-07-v5.4.2-managed-gpu-update.md)

Version 5.4.1 was the first public GitHub distribution with GPU reporting and native Windows ARM64 installers.
Its public ARM64 job stopped when the 5.3.0 managed updater restored the old
installation and returned an installer URL. [5.4.1 publication record](docs/agents/handoff/2026-12-07-v5.4.1-gpu-publication.md)

Version 5.2.0 introduced the interactive terminal settings screen. [5.2.0 release record](docs/agents/handoff/2026-12-01-v5.2.0-interactive-settings.md)

Historical security release: immutable `v4.4.4` at
`9f5110a3e8665f5fa2eb2e1744778c8025dc241f`. Public release `441625880`
became latest at `2026-11-11T12:29:18Z` with exactly 34 nonempty audited
assets. Product publication, process qualification, and documentation closure are complete.
Historical evidence is in
[`2026-11-11-v4.4.4-security-publication.md`](docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md)
and the v4.4.4 verification entry in `TESTING.md`.

PR #39 head `ab014dfc81327ab7a2b3fc0051b2de129db07b70` passed CI
`43005013711` and Release plan `43005012888`; exact-main CI `43006272757`
and automatic trusted-OIDC publication `43006272686` passed. The exact
unyanked crate checksum is
`bb22808f4434aadc6c70f19605619d7ecb6f74b75b4c1c182662c28d823d138f`.
Release `43007443270` attempt 3 passed all 13 jobs; Windows assembly
`43015387367` passed 3/3 and private Windows validation `43015777726`
passed 16/16. macOS `43015387253` completed all 12 jobs through attempt 6;
ARM legacy job `130545874243` passed in attempt 5, and Intel legacy job
`130556746408` passed in attempt 6. Native builds and lifecycle validations
had passed in attempt 3. Public Windows validation `43030855472` passed 9/9.

The public audit passed all 34 hashes/sizes, 13 sidecars, eight aggregate
checksum entries, six paired archives plus source, managed-wrapper bindings,
native proof/public-byte identity, anonymous latest wrapper URLs, homepage
HTTP 200, and Windows binary smokes. Native macOS CI verified signatures and
notarization; Windows checks bind those exact public bytes to the native
proof rather than claiming to execute macOS `codesign` on Windows.

v4.4.4 fixes the confirmed managed PowerShell native-version probe: collect
the complete native output and its actual exit status before selecting a
line. The release build now precedes real paired-command fixtures under both
PowerShell 7 and Windows PowerShell 5. The pinned audit tool is reused from
a protected-main-written cache while the advisory audit still runs every
time; the warm v4.4.4 job took 20 seconds, including a three-second scan.
These changes improve pre-tag feedback without waiving any acceptance gate.

Hosted ARM capacity initially prevented runner assignment. The first legacy
Intel validation later encountered stapler exit 68. Diagnostic PR #40 stayed
unmerged: its first native verbose probes passed on Intel and ARM; the quiet
Intel probe then captured `NSURLErrorDomain -1005` connection loss to Apple
CloudKit while identical-file calls returned success. The unchanged original
Intel job passed afterward. This completed the original immutable v4.4.4
source without merging probe-only code or cutting another version.

Publication and process qualification are complete. PRs #42/#43 deployed the
reviewed CI changes and passed full main validation plus the read-only
existing-version proof. Record-only PR #44 then passed on the PR in 18 seconds
and on main in 25 seconds, with three jobs and no native builds or installer
tests. Registry follow-ups skipped package validation and OIDC publication.
The single receipt in [TESTING.md](TESTING.md) closes `#cif`, `#sec35`, `#q44`,
and milestone `#v44`. Public v4.4.4 bytes are unchanged. Personal hardware/UAC
acceptance remains open under `#hw4`; see the
[publication handoff](docs/agents/handoff/2026-11-11-v4.4.4-security-publication.md).

Current process: `scripts/ci_policy.py` positively selects only the five root
record guides (`AGENTS.md`, `CLAUDE.md`, `CODEX_PROJECT.md`, `MASTER_PLAN.md`,
`TESTING.md`) and Markdown under `docs/`/`.tasks/` for lightweight mode.
Operational skills, scripts/workflows, package inputs, README/license/man/
changelogs, unknown paths, or ambiguous diff evidence require full mode.
Stable `CI gate` validates classifier/heavy-job results, then one of
`Full CI qualification`/`Documentation CI qualification` runs and the other
is skipped. Release consumers require gate/full marker from the same current
attempt; registry preflight checks exclusivity. Record-only PR paths also
skip the Release plan. Only full qualification authorizes release.
Full CI shares tests, release builds, smokes, and applicable speed checks on
five original platforms, preserving both native Macs and every installer/
security boundary. Actual full CI allocated 15 successful jobs; record-only
PR/main CI each allocated three and took 18/25 seconds. Full-run
elapsed speedup has not been established; see the timing audit.

Local tests and review match the changed boundary. Repository docs, skills,
CI, and evidence do not automatically create a new product version. New
published package/artifact bytes retain full gates. Documentation mode only
proves an existing unyanked package from immutable metadata/bytes and unchanged
packaged Git inputs, with no Cargo compilation/packaging/dry-run or OIDC.
Record evidence once and link its checks; diagnose capacity/service failures
before changing code or versions, and retry failed jobs/dependents on unchanged
qualified inputs when justified.

Tag status (2026-11-11):
- `v4.4.4` (`9f5110a3e8665f5fa2eb2e1744778c8025dc241f`): tagged/pushed after exact-main CI and OIDC; Release43007443270 created24 assets, Windows43015387367 assembled30, private43015777726 attested16/16, Mac43015387253 solely published34 and completed12/12, and publicWindows43030855472 passed9/9. Public bytes and latest entrypoints pass. Full/documentation process qualification, existing-version proofs, and the single closure receipt are complete; see TESTING.md.

Historical v4.4.0 baseline: immutable source/tag
`f49d50a256842ac6c677d1c743c553b3dd92717f`, public release `396235243`,
34 audited assets. PR #32 and publisher PR #33 completed its protected
CI/OIDC/private/native chain; post-public Windows `36087344916` passed all
nine jobs. Both aliases expose the full CLI, and both MSI editions embed the
complete PolyForm license. Its evidence remains in `TESTING.md` and
[`the v4.4.0 handoff`](docs/agents/handoff/2026-09-24-v4.4.0-publication-and-closure.md).
Failed v4.4.1/v4.4.2/v4.4.3 tags/crates remain immutable. Private v4.4.2 draft
`441328198` and v4.4.3 30-asset draft `441480713` remain historical/private;
v4.4.3 source/tag `452d60f33174b9c7f9e282fcafed0ee05072e8ea` passed both
native Mac lifecycles but stopped private Windows acceptance
`42998302219` on the native-version-probe defect fixed by v4.4.4.

Historical v4.3 distribution ledger (v4.3.12 is the prior complete baseline):
(v4.2.2 was its earlier complete GitHub distribution. Release-chain hardening merged
to `main` as `1ffb0cc`; PR #14 exact head `8f5919b` passed the complete local,
hosted, security, review, and benchmark gates before merge as `2f997d2`.
Exact-main CI run `32766014047` passed all 19 jobs. Release-automation PR #16
merged as `75e7092`; PR #17 then repaired the trigger and merged as `c788029d`.
Exact-main CI `32794371259` and automatic OIDC run `32794371283` published
v4.3.0 with `trustpub_only=true`. Immutable tag `v4.3.0` remains at that SHA,
but Release run `32795846831` failed before draft creation on a deterministic
Windows hard-link guard. PR #18 repaired that boundary and merged v4.3.1 as
`07e0e3ae`; exact-main CI `32800131846` and automatic OIDC run `32800131893`
published v4.3.1, and native preflight `32800830054` passed. Immutable tag
`v4.3.1` then triggered Release `32800944635`; all six builds passed, but both
fresh Apple signer jobs encountered Bash-4-only syntax under macOS system Bash
3.2 before signing, upload, hosting, or draft creation. PR #19 then merged
v4.3.2 as `c246ded2`; exact-main CI `32809616793`, automatic OIDC publication
`32809616807`, and native preflight `32810343902` passed. Immutable tag v4.3.2
built every target but Release `32810420213` stopped both Apple signers before
credential use because cargo-dist's raw checksum files end in two LF bytes,
  not the one modeled by the guard. PR #20 then merged v4.3.3 as `cf1ac838`;
  exact-main CI `32814328977`, automatic OIDC publication `32814329178`, and
  native preflight `32815263338` passed. Immutable tag v4.3.3 built every target,
  but Release `32815338720` stopped both Apple signers before credential use
  because cargo-dist archives preserve matching POSIX file-type bits in their
  mode fields. PR #21 exact head `a631e971` then passed CI `32819974330` and
  Release plan `32819974234` before merge as exact `ed22545e`; exact-main CI
  `32820725614`, automatic OIDC v4.3.4 publication `32820725583`, and native
  preflight `32821497928` passed. The unyanked crate checksum is
  `b74d1aec64b44f5f7f56d284dcb89dd44f1d6b2aa18400e49adb2acb27cbd304`.
  Immutable Release `32821575317` passed its plan, all six builds, both Apple
  signer/notary jobs, and global artifacts, then uncredentialed asset
  preparation failed closed when jq indexed a boolean as the plan manifest.
  Hosting and every downstream workflow skipped, and no draft exists. PR #22
  exact head `f9aac4f7` passed CI `32823394621` and Release plan `32823394660`
  before merge as exact `42879b4a`; exact-main CI `32823922777`, automatic
  OIDC v4.3.5 publication `32823922726`, and native preflight `32824834401`
  passed. Immutable Release `32824925889` created correct private 24-asset
  draft `376242296`, then host verification failed because GitHub's by-tag
  endpoint returns 404 for drafts. Downstream workflows skipped and the draft
  remains private. PR #23 exact head `ebb4f76a` passed CI `32829236226` and
  Release plan `32829236145`, then merged as exact `9ab392f4`; exact-main CI
  `32830286853`, automatic OIDC v4.3.6 publication `32830286932`, and native
  preflight `32830369613` passed. Release `32831292249` passed all builds,
  signers, global assembly, and preparation, then host job `97751759346`
  created exact private 24-asset draft `376283574` and failed because its
  managed-installer lookup expected `*tr300-installer.sh` while default
  `sha256sum` writes `tr300-installer.sh`. Downstream workflows skipped and the
  draft remains private. PR #24 exact head `eebce78c` passed Release plan
  `32833632174` and all 20 CI jobs in `32833632116`, then merged as exact
  `b9aa12850720b49c120c6465cefd094a843c5fc4`; exact-main CI `32834399658`,
  automatic OIDC v4.3.7 publication
  `32834399800`, and native preflight `32835377627` passed. Release
  `32835470143` passed all 13 jobs and created exact private 24-asset draft
  `376309349`. Windows `32835918254` and macOS `32835918239` then failed in
  their source resolvers: their read-only tokens lack push access, so GitHub's
  authenticated release collection omitted the private draft and both saw
  zero matches. Every downstream build/publication job skipped and the draft
  remains private. Exact main/tag v4.3.8 resolve to
  `0b726a854666ed73e42fda675645a097fa887824`; exact-main CI `32842065507`
  passed 20/20, automatic trusted-OIDC run `32842065501` published unyanked
  v4.3.8 with checksum
  `f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`,
  and native preflight `32842865442` passed. Release `32842969776` passed all
  13 jobs and created exact private 24-asset draft `376357745`. macOS run
  `32843468883` then failed in uncredentialed prepare job `97787965884` because
  its trusted six-file Apple/source inventory met a stale four-file consumer
  contract. Windows run `32843468892` failed in build job `97787896541` when
  the pinned Inno Setup step's `gh release verify-asset` had no `GH_TOKEN`.
  Both publishers skipped, the draft stayed private at exactly 24 assets, and
  nothing became public. v4.3.9 repaired those two contracts, passed exact-main
  CI/OIDC, native preflight, Release 13/13, and Windows assembly, and reached an
  exact private 30-asset draft. Its Mac finalizer then stopped before credential
  use on locale-sensitive checksum-name ordering, while private Windows
  validation asked the production Global worker to fetch an intentionally
  private exact-tag URL. v4.3.10 repaired those defects and reached a private
  30-asset draft, but native Mac validation stopped on an incorrect PackageKit
  message assertion. v4.3.11 repaired that assertion, passed through an exact
  private 30-asset draft, signing/notarization, and the real managed-install
  rejection, then its native test cleanup could not unlink its exact fixture
  from root-owned `/Users`. v4.3.12 fixed that cleanup and completed exact-main
  CI/OIDC, both native Apple lifecycles, private Windows validation, exact
  34-asset publication, and post-public validation at source/tag `19246b76`.
  No prior tag moved.)
**Release scope:** MIC-1 managed-install defaults, safe platform-specific
fresh-channel transitions, direct native macOS PKG distribution, the immutable-v4.1 DMG bridge,
hosted ARM/Intel Mac gates, Windows installer matrices, and continued Alienware
validation. AMD laptop and Pi evidence remain open.
**Shipped in v4.3.12:** Linux battery-selection hardening accepts
well-formed `*_now`/`*_avg` and signed current/power readings while rejecting
contradictory device/absence evidence; the historical Pi "30%" source remains
unproven. Linux thermals choose the hottest valid sensor deterministically,
honor hwmon fault state, and include `soc_thermal`. Windows reports NVIDIA GPU
temperature only through mode-bounded `nvidia-smi`; Windows CPU temperature
stays absent/JSON `null`. macOS requires an InternalBattery record for the
`pmset` fallback and reports no thermals. Seven alternating Windows full runs
per version produced medians of 5146.9 ms and 2120.2 ms (~3026.6 ms, 58.8%,
2.43×), while 11 alternating fast runs per version at 257.3 ms and 260.4 ms
(+1.2%) are background-level and support no gain claim. The explicit
`-f/--full` flag is also included.
PR #14 exact head `8f5919b` and merge `2f997d2` passed their hosted gates.
PR #16 exact head `57b2597` merged as `75e7092`, and exact-main CI
`32791121107` passed all 19 jobs. PR #17's supported `main`-push publisher then
proved the no-click OIDC path and public v4.3.0 crate. The v4.3.0 GitHub chain
failed closed before any draft because `.LinkType` also identifies the
official installer's intended hard-linked alias. The v4.3.1 patch shares one
pinned Windows bootstrap between release and a new Windows Server 2022 CI job,
accepts ordinary hard links, and still rejects reparse-point redirection.
That fix passed PR, exact-main, OIDC, and native credential gates, but its tag
exposed Bash-4-only staging constructs in the fresh Apple signers before a
draft existed. v4.3.2 removed those constructs and passed exact system-Bash
coverage on both Mac runners, then its immutable release exposed cargo-dist
  0.31.0's deterministic two-LF raw checksum format. v4.3.3 verifies that exact
  producer form and canonicalizes public checksum files only after full
  validation. v4.3.4 accepts only the producer's exact safe full POSIX or
  permission-only tar modes across both Apple extraction boundaries. v4.3.5
  preserves the validated cargo-dist plan object across release-metadata
  predicates rather than allowing boolean filter context to replace it. v4.3.6
  carries the created private draft's immutable release ID instead of relying
  on a public-only by-tag lookup. v4.3.7 fixes the checksum-record lookup used
  to export the managed installer digest after exact draft validation. v4.3.8
  isolates push-capable private-draft discovery/freezing in fresh no-checkout
  jobs while checked-out builders and candidate execution remain read-only,
  without adding a manual approval or weakening the automated chain. v4.3.9
  makes the downstream Apple consumer accept that freezer's intentional
  six-file inventory and restores read-only `github.token` only to the Windows
  Inno Setup attestation step, then removes and verifies removal of `GH_TOKEN`
  before the installer launch; it does not change product behavior. v4.3.10
  adds an order-independent exact Mac checksum-manifest parser, reuses frozen
  Global installer bytes for private same-version repair, and runs the real
  network-backed Global worker only in the automatic post-public pass.
Physical AMD64 Linux and Raspberry Pi verification is separate and remains open.
**Default branch:** `main` (atomically renamed from `master` on 2026-07-17)
**Repository:** `QubeTX/qube-machine-report`

The v4.3 GitHub-distribution campaign is complete. Its product code is
published on crates.io and GitHub as v4.3.12; the release carries
battery, thermal, and Windows full-mode improvements. A `main` push starts CI
and the crate-publication workflow together; the registry-uncredentialed
validator waits for that exact CI run to pass before the fresh protected OIDC
publisher can run. The v4.3.12 GitHub release began as a 24-asset draft.
Windows validation qualified the 30-asset candidate and the macOS workflow
published 34 assets. The Apple secrets are
in `apple-signing`; native ARM/Intel preflight passed, repository copies and the
temporary migration token are gone, and PR #16 removed the one-time workflow.
The crates.io publisher tuple, automatic exact-main publication, and
  `trustpub_only` probe passed for all thirteen published v4.3 crates. v4.3.12
repeated that automatic proof and native Bash-3.2 preflight before its immutable
tag entered and completed the native/public chain.
AMD64 Linux laptop and Raspberry Pi physical qualification remain separate open
acceptance gates.

Native Intel and Apple Silicon hardening runs exposed a further release
blocker: Apple Installer retained the new system payload after a deliberate
`postinstall` failure even though the managed binary/receipt restored exactly.
The v4.3 candidate therefore supersedes automatic managed-to-PKG takeover with
a non-mutating `preinstall` refusal of standard-path managed evidence across
ordinary and dot-prefixed `/Users` homes plus all eligible local Directory
Service homes, with fixed-depth parent enumeration that fails closed on
abnormal or unlistable intermediates, independent of
console or launch environment, with
pre-macOS-12 plist parsing, a `/`-only target-volume gate, and no
helper/postinstall. The supported switch is a refresh through the managed v4.3
installer, receipt-aware Complete uninstall, then PKG; native upgrade/repair
and PKG-to-managed remain supported.

The v4.0.1 branch migration/release baseline remains complete: commit
`41c30b1e43f8abc5208f0d94702ed12cd91fb7a7` passed all 13 hosted CI jobs on
`main` (run 29557626125), and downstream crates run 29557758673 succeeded by
skipping the already-published 4.0.1 package. Fresh-clone/default/redirect,
workflow activity, immutable tags, 28 release assets, public Mac signatures,
crates.io, and the production homepage/install wrappers were re-verified.
The branch CI and crates workflows also use `actions/checkout@v6` on its
supported Node 24 runtime, matching release and supplemental Windows packaging.
Commit `1714d1fc0b90475d5f0aa590b1ec7d93b24d2eee` passed all 13 jobs in CI
run 29559148638 with zero annotations and no checkout deprecation warning;
exact-SHA crates run 29559305341 safely skipped already-published 4.0.1.
The canonical ADR is also reconciled through this state: its coverage index and
expanded records preserve the one-Rust architecture, collection/output
contracts, v4 safety/trust/evidence boundaries, Windows consolidation, and the
full `main`/checkout-v6 decision for the next machine.
Substantive ledger commit `e38fe2abcffdf6f85d4dac1c12dd294f36604a59`
passed all 13 jobs in CI run 29560970377 with zero annotations; exact-SHA crates
run 29561137746 performed the expected existing-4.0.1 pre-token safe skip.

## 1. Read order for the next machine

1. `docs/agents/handoff/2026-07-14-002-v4-release-and-personal-fleet-continuation.md`
2. `AGENTS.md` and `CLAUDE.md`
3. this file
4. `TESTING.md`
5. `CHANGELOG.md` and `HUMAN_CHANGELOG.md`

The `.tasks/` board, milestones, task details, and dashboard assets are tracked;
only its runtime/secure state is gitignored. The board and tracked handoff are
both pickup-ready on a fresh clone.

## 2. v4.2.2 managed installation and direct-PKG release closure

The v4.2 implementation is complete. Exact source
`b61e8b8e5e5ac2c702625360f05b795a4d2b9006` passed v4.2.0 exact-SHA CI and
crates publication, and the tag workflow signed/notarized both Apple archives.
Release hosting then failed before GitHub Release creation because guards
expected fully expanded wrapper URLs even though both wrappers correctly
compose a pinned tag/base and asset suffix; the shell guard failed first. The
tag and crate remain immutable. v4.2.1 fixed the assertion and its exact source
`b45ec00b528c5707c9effd4f4407dacb2b6ae1b9` passed CI/crates, all release
targets, Apple archive trust, release hosting, and Windows packaging. Native
Intel/ARM validation then showed its malformed-receipt proof occurred after
the PKG payload landed, and the Windows transition resolver required a v4.2-
only internal script from its v4.1.3 baseline. The 30-asset release/tag/crate
remain immutable; v4.2.2 moves strict Mac proof into a signed preinstall dry
run and separates current/historical Windows asset contracts. The normative contract is
ADR **MIC-1**: public documentation recommends the stable managed CLI wrapper,
`tr300 update` preserves the one proven current channel, and a deliberately
launched fresh installer is the user's newest channel choice. The release gate
must prove observed final ownership rather than treating a child process exit
as sufficient.

### Released implementation

- Windows recommends the versionless `tr300-installer.ps1` `irm` command. The
  rendered wrapper pins one resolved tag, invokes the renamed raw cargo-dist
  installer, validates its receipt/binary, then removes only exact registered
  TR-300 MSI/Inno products. It requests UAC only for machine-wide products and
  succeeds only when the managed PowerShell channel is the sole recognized
  owner. Raw `cargo install` remains an explicit advanced/unmanaged choice
  because Cargo supplies no project post-install hook.
- macOS and Linux recommend the versionless `tr300-installer.sh` command. On
  macOS it validates an exact TR-300 package receipt, payload owner, install
  path, and Developer ID identity before removing that native owner and
  retaining the verified managed-shell install. This describes the shipped
  v4.2.2 baseline. v4.3 supersedes the reciprocal direction: the PKG refuses
  any standard managed binary/receipt before payload placement and users run
  receipt-aware Complete uninstall first. Linux retains the managed-shell
  channel without inventing a native package owner.
- A fresh Windows MSI/EXE still authoritatively changes format within the same
  edition. Opposite-edition or cross-scope native installers now detect the
  conflict before mutation and direct the user to the managed PowerShell path;
  that path is allowed to perform the exact elevated convergence. Automatic
  updates never cross a channel. Current native MSI/EXE packages expose no
  cleanup opt-out: their mandatory strict helper validates an exact managed
  receipt before quarantining its binary and restores the pair if convergence
  cannot commit. Legacy direct helper calls remain advisory for compatibility.
- The normal Mac artifact and v4.2 updater payload are the directly downloadable
  Developer ID Installer-signed, notarized, stapled
  `tr300-universal-apple-darwin.pkg` and sidecar. The DMG is retained only as a
  byte-identical compatibility carrier for immutable v4.1.x updaters. Native
  Intel and Apple Silicon gates validate both the direct package and the legacy
  bridge. A future v4.2.x release must supply the first real direct-PKG
  old-to-new updater proof.
- cargo-dist's raw scripts are published under stable internal names while the
  four public/legacy names are rendered MIC-1 wrappers. With the direct PKG,
  its sidecar, and the two internal raw scripts, the distribution is
  exactly 34 stable-name assets.
- Update stdout remains exactly one JSON object. The durable Mac channel string
  stays `macos-dmg-pkg` for existing consumers even though the current strategy
  is `mac_pkg`; changing a transport does not rewrite installation identity.

### Gate and publication evidence

Final source `db0f538c82961569a7118b105a20e967b15476f0` passed clean-tree
package/publish dry runs, exact-SHA CI 29664547910, crates 29664653519,
Release 29664688035, native Mac 29664824418, Windows packaging 29664824432,
and the 14-job Windows transition matrix 29664948031. crates.io checksum is
`1e2aff33305a7eb31ed8ef54691a69de3c101435d8c88a320729940bb9f2f5c1`.
Fresh downloads proved all 34 stable-name assets nonempty, every sidecar and
GitHub digest correct, both wrappers fully rendered, and every advertised
`latest/download` entrypoint byte-identical to its immutable v4.2.2 asset.
Native Intel and Apple Silicon jobs passed direct PKG install/ownership,
malformed-receipt rejection before payload, sign/notary/staple/Gatekeeper,
uninstall, and immutable-v4.1.3-DMG-client-to-v4.2.2 bridge checks. Homepage
commit `4829c4430ee917bcb1508c2ea7ac87988ba5e055` is deployed and advertises the
direct PKG; the compatibility DMG remains unadvertised.

## 3. v4.1.3 Global-updater fix-forward outcome

The implementation and immutable release are tracked in git and were completed
from the Alienware. A physical Mac is not a normal requirement: native GitHub
`macos-15` Apple Silicon and `macos-15-intel` runners are the required build,
sign, notarize, mount, install, update-strategy, report, and uninstall gates.
Use physical hardware only for an optional visual smoke or a CI-discovered
GUI-only defect.

v4.1.2 is a complete 30-asset hosted distribution, but post-publication
Windows transition run 29644024006 found one product defect rather than a
harness defect: every immutable v4.1.1 native MSI/EXE updater downloaded and
verified its exact same-channel installer, printed the matching launch
diagnostic, and was then terminated with Windows status `0xC000013A` before it
could return JSON. Cargo and PowerShell passed, and the clean Global/Corporate
format-choice jobs passed. v4.1.2 remains immutable. v4.1.3 fixes forward with
one native `ShellExecuteExW`/`runas` elevation for Global channels, a strict
same-channel worker, transactional Program Files image rename, rollback,
version verification, and elevated delayed cleanup. The release matrix accepts
the historical termination only from the exact status + zero stdout + matching
launch evidence, waits for the old installer, recovers with the exact tagged
same-channel asset only if needed, and independently exercises the new Global
worker as a same-version repair.

### Implemented locally

- The updater resolves latest once but pins every payload, checksum, installer
  script, and Cargo command to that exact tag/version. Public commands and
  filenames remain versionless; the release workflow also normalizes generated
  release-note links and copy-paste commands to `latest` before publication.
- MSI Global/Corporate, EXE Global/Corporate, cargo-dist PowerShell/shell,
  Cargo, and macOS PKG/DMG each retain their own channel. Unknown/conflicting
  origins do not mutate the host and receive fresh-installer recovery links.
- Update JSON remains one stdout object and adds `install_channel`,
  `recovery_url`, and `requires_user_action`; installer progress is stderr.
- Windows uses scoped Global/Corporate markers plus legacy compatibility,
  conservative ARP recovery, and same-edition MSI/Inno replacement for a fresh
  explicit installer choice. v4.1.0-and-newer MSI authoring also accepts a
  fresh older/same-version MSI as the user's newest instruction; automatic
  updates remain latest-only.
- Windows Cargo, PowerShell, Corporate MSI, and Corporate EXE updates perform a
  transactional live-image handoff: rename the executing binary, update and
  verify the same channel at the original path, restore on failure, and let the
  verified new binary delete the backup after the caller exits. Global MSI and
  EXE use the same transaction inside a one-UAC elevated worker because the
  non-elevated parent cannot rename Program Files. The parent stays alive to
  emit one JSON result. Immutable older clients may instead be terminated by
  Restart Manager after launch; that exact legacy boundary is recovered only
  with the matching tagged asset and must converge to one registration/binary
  before the current-version no-op is accepted.
- The universal macOS binary is packaged in a signed
  `com.qubetx.tr300.pkg` inside
  `tr300-universal-apple-darwin.dmg`. Both containers are notarized/stapled;
  future updates trust the PKG only when its identifier, version, payload,
  per-file owner, install path, and installed Developer ID product identity all
  match the running binary. This uses current `pkgutil` receipt/file-owner
  commands plus strict `codesign`, not the removed `pkgutil --verify` switch.
- CI includes native Apple Silicon, native Intel, Linux AMD64/ARM64, Windows,
  actionlint, and shellcheck. The DMG publishes only after native install gates.
- The Alienware's natural Global MSI v3.17.0 → v4.0.1 update preserved the
  Program Files path, Global marker, product registration, and PATH with no
  Corporate/Cargo duplicate. The Windows collector now reports the Core Ultra
  7 155H as `6P + 10E` with 16 physical / 22 logical cores.

### Credential ceremony — complete

- Apple issued the G2 **Developer ID Installer** certificate for Team
  `M9D5379H93`. Its RSA-2048 key, Installer EKU, official G2 chain, subject, and
  locally generated private-key match were verified on the Alienware.
- The certificate and key were converted into an encrypted `.p12` outside the
  repository and uploaded through authenticated GitHub CLI as
  `APPLE_INSTALLER_CERTIFICATE_P12_BASE64` and
  `APPLE_INSTALLER_CERTIFICATE_PASSWORD`; set
  `APPLE_INSTALLER_SIGNING_IDENTITY` to the certificate's full common name as
  a repository variable. No credential value entered git, docs, browser fields,
  or logs.
- Redundant key-generation material was removed after the GitHub upload. The
  retained off-repository backup is the encrypted PKCS#12, its Windows-user-
  encrypted password record, and public certificate copies.
- GitHub Actions run 29637224793 imported the Apple-keychain-compatible
  encrypted identity and signed/verified a disposable PKG on native Apple
  Silicon (job 88061567206) and Intel (job 88061567218). Credential issuance
  and hosted identity proof are complete; no physical Mac was required.

### Immutable release ledger and remaining hardware gates

v4.1.3 exact source `c5a25617b8b6438b1e7589e7518a1c1bd305ed64`
passed CI 29645549130 and crates publication 29645665879 before annotated tag
`v4.1.3` was pushed. Cargo-dist Release 29645718537 passed all six targets and
both protected Developer ID/notary archive jobs; Windows packaging 29645855695
published all four native installer families. macOS run 29645855688 built one
universal signed PKG-in-DMG, installed it on native Intel and Apple Silicon,
proved receipt/file ownership, signatures, notarization/staples, both
architectures, report modes, update selection, and uninstall, then published
the DMG and sidecar. Its first Apple Silicon attempt ended only at the newly
published release API probe while Intel passed seconds later; bounded attempt 2
repeated the complete ARM lifecycle and passed. Future probes authenticate with
the job token and expose captured JSON/exit evidence rather than hiding it
behind Bash `errexit`.

Disposable Windows validation 29645963379 passed all ten jobs: Global and
Corporate MSI/EXE prior-version updates, same-version worker repair where
applicable, no-op, marker recovery, uninstall, PowerShell, Cargo, portable safe
recovery, and both fresh-format choice directions. The public release is
non-draft/non-prerelease with exactly 30 nonempty stable-name assets. Twelve
asset sidecars and all eight `sha256.sum` entries matched; the DMG SHA-256 is
`a4a784a3e088aa30c1445a34846e53e5ffbce12a3520fb12d07c8547011c7d33`.
Nine representative versionless `latest/download` endpoints redirected to
v4.1.3 and matched the exact tagged bytes. crates.io serves unyanked 4.1.3 with
checksum `f6efa276105eb6ed869e733ca35ae1cb0e038a6c2169f54fa541039bff79f6eb`,
which matched a fresh crate download. Release notes contain versionless public
commands. Windows installers remain intentionally unsigned under the existing
documented Authenticode decision; their SHA sidecars detect mismatch but are
not represented as independent signatures.

On the Alienware, both the exact public ZIP and final installed Global MSI
passed table/ASCII/schema-v1 fast+full JSON, current no-op JSON, ordinary
no-write, manual save/cleanup, console code-page restoration, and performance
checks. The installed runs took 820–824 ms fast and 5,592–5,628 ms full.
Hardware remained plausible: Alienware m16 R2, BIOS 1.21.0, UEFI, Core Ultra 7
155H, `6P + 10E`, 16 physical/22 logical cores, Intel Arc + RTX 4070, Samsung
NVMe, 32 GiB RAM, battery/route/DNS/session data. BitLocker status requires
elevation and remains unclaimed. After safe 1602 cancellations and one transient
1618, the user-approved UAC retry let the immutable v4.0.1 client launch its
exact Global v4.1.3 MSI. Restart Manager ended that legacy parent before final
JSON, but the installer converged to one v4.1.3 Program Files binary and one
HKLM MSI registration with matching Global markers/machine PATH, no Corporate,
Cargo, user-PATH, or live-image-backup copy, and an exit-0 one-object current
no-op. One inert private staging MSI orphaned by the terminated old process was
inspected and removed with the exact test fixtures; it was never active or on
PATH. AMD64 laptop and Raspberry Pi hardware checks remain open.

v4.1.0 source SHA `5b4e18d5928e602452a0030a9f5b130dc611d3c9`
passed exact-SHA CI run 29638735899, crates run 29638873747, and signed archive
Release run 29638940801. The supplemental DMG run 29639135342 failed without
publishing either DMG asset because checkout cleaned already-downloaded inputs.
The independent ND-300 hosted path also exposed Xcode 16.4's required
`lipo <file> -verify_arch ...` order before TR-300 could reach that line.
Published v4.1.0 bytes and tag remain immutable; v4.1.1 fixed both lifecycle
defects. Windows packaging run
29639135337 succeeded, while downstream validation 29639224625 exposed a third
orchestration defect: a second-hop `workflow_run` reports `main` rather than the
original tag. v4.1.1 resolves one release from the upstream exact SHA and fails
closed on ambiguity.

v4.1.1 source SHA `09afdc6ae5cbff1a497e6cec07c4cf1b36d2557b`
passed exact-SHA CI 29639632790, crates 29639731682, signed archive Release
29639767064, and Windows packaging 29639898355. Supplemental Mac run
29639898362 successfully built, signed, notarized, stapled, mounted, and
installed the universal PKG-in-DMG on both native architectures, then failed
closed because current macOS rejects the obsolete `pkgutil --verify` option;
the DMG assets were not published. Windows validation 29639998787 proved the
exact-SHA second hop and five clean channel flows, while exposing a PowerShell
host mismatch, an incorrect already-current portable assertion, and an Inno
MSI-enumeration buffer declaration in the fresh-format transitions. Initial
v4.1.2 replay 29640785777 proved that changing the Pascal declaration did not
make the direct Windows Installer ABI safe: Inno still access-violated on both
MSI-to-EXE takeovers. It also passed older-portable recovery and showed that
recognized prior-version updates need their exact JSON/stderr preserved before
diagnosis. v4.1.2 removes the DLL bridge in favor of supported exact-scope ARP
registry evidence, emits strategy diagnostics, and adds real prior-version
same-channel updates and portable recovery to the disposable matrix, and is the
complete 30-asset distribution target. Pre-tag CI 29642491361 then proved the
supported MSI-to-EXE direction and isolated the reverse failure: the MSI
custom action supplied a relative Inno uninstaller name where Windows Installer
Type 34 requires a full executable path. Both MSIs now use the exact AppId
registration's full `UninstallString` from the matching registry scope before
writing MSI files. Follow-up 29642711477 proved both Global directions and
isolated Corporate MSI discovery. Controlled Alienware evidence then showed
the no-UAC Corporate per-user MSI registered under HKLM64 while its payload
remained under `%LocalAppData%`; ARP hive is not a scope oracle. The current
Inno source checks/deduplicates both views of both ARP hives and requires exact
same-edition MSI identity. The resulting local Corporate MSI→EXE→MSI
lifecycle converged to one registration/matching marker after both takeovers
and restored the Alienware's Global 4.0.1 baseline after cleanup. v4.1.0 and
v4.1.1 remain untouched. Exact source
`a94645b9f61432c403c129ef055b8ad2d3876d35` then passed CI 29643258539 and
crates 29643384988. Tag `v4.1.2` targets that SHA; cargo-dist 29643419013,
Windows packaging 29643558226, and native Intel/ARM DMG/PKG run 29643558237
are green. Windows replay 29643664099 exposed only a harness boundary before
the channel assertions: hosted `pwsh` promoted expected old-client exit 2 to a
terminating native error. The replay now captures native exit codes explicitly
and still requires safe JSON/retention/recovery before exact-channel takeover.
Replay 29643849174 proved a preference switch alone did not isolate direct
native invocation from old-client/Restart Manager termination, so the final
harness uses a separate `Start-Process` child plus redirected stdout/stderr and
the process object's exit code before applying the same assertions.

Release implementation, publication, public audit, and the v4.1.3 Alienware
Global-MSI transition are complete. The separately tracked AMD64 laptop,
Raspberry Pi, and v4.2.2 Alienware UAC checks remain personal-hardware
continuation. External task #nd372 is also complete: its operator-approved
ND-300 v3.7.2 Global MSI → v3.7.3 update finished exit 0 before the hold arrived,
with no live TR overlap, one native owner, matching public hashes, no duplicate
or staging residue, and zero remaining installer transactions. The owning ND
task accepts completed native Intel/ARM Apple gates and keeps physical-Mac GUI
acceptance optional/deferred; this repository changed no ND file or install.

## 4. v4.0.0 Mac and shared outcome (historical baseline)

macOS collection work is complete for v4.0.0. Shared report/update changes and
the new release-trust path passed comprehensive native arm64, Rosetta x86_64,
and real Apple signing/notarization validation on this Mac before the release
commit.

The version moved from the originally planned 3.18.0 to 4.0.0 during the final
API audit. Public Rust records gained fields and selected collector helpers
changed signature, which is source-breaking for direct struct literals and
exhaustive matches. CLI behavior and existing schema-v1 JSON keys remain
compatible. The affected records are now `#[non_exhaustive]` so future additive
information does not repeat this major-version event.

- Full mode collects one structured native `system_profiler -json` snapshot for
  model, GPU/display, battery, boot state, and positive virtualization evidence.
- Native Apple Silicon and translated Intel/Rosetta processes report the same
  host hardware facts. Rosetta is explicit in `os.architecture`; its compatibility
  CPU frequency is intentionally `null`.
- macOS memory is Activity Monitor-compatible (`active+wired+compressed`), and
  available bytes are the exact complement so used + available = total.
- APFS disk used and available values preserve distinct OS meanings and identify
  the root mount/filesystem in JSON.
- FileVault, Normal/Safe/Recovery boot state, current logical/native display,
  battery health/cycles, chip/P-E topology, terminal host, OS build/codename,
  locale, and login parsing are implemented with graceful absence.
- Mac JSON intentionally excludes serial numbers, UUIDs, UDIDs, and similar
  unique identifiers.
- Fresh-account `.zshrc` behavior and profile install/uninstall idempotency are
  covered with isolated filesystem tests; no real profile was mutated.
- CI's macOS test, build, and speed legs are blocking again. The RustSec audit is
  also blocking.

### Mac evidence captured locally

Host: MacBook Pro M2 (`Mac14,7`), macOS 26.3.1 build 25D2128.

- `cargo fmt --all -- --check`: pass
- locked all-target clippy with `-D warnings`: pass
- native Apple Silicon: 121 library + 19 integration tests pass
- Rosetta x86_64: 121 library + 19 integration tests pass
- release builds: arm64 and x86_64 Mach-O binaries pass
- native full JSON/table parity against `sw_vers`, `sysctl`, `pmset`, and
  `fdesetup`: pass
- Rosetta full JSON/table parity: pass
- fast JSON: pass; slow fields absent by contract
- non-UTF `C` locale: ASCII-only output, every line exactly 51 columns
- updater no-op against the previously published v3.17.0: pass natively and
  under Rosetta; final v4 behavior is covered by unit/JSON smokes
- RustSec audit: pass (221 locked dependencies; `crossbeam-epoch` 0.9.20)
- final five-run medians: native full 0.51s, native fast 0.23s, Rosetta full
  0.72s, Rosetta fast 0.36s; fast budget is 1.5s

## 5. Shared hardening already implemented

These changes are cross-platform Rust and compile-tested, but platform-specific
runtime claims remain gated by the hardware matrix below.

- Bounded subprocess helper drains stdout/stderr concurrently, caps output at
  8 MiB, kills Unix process groups on timeout, and assigns Windows probes to a
  best-effort Job Object.
- JSON is produced from a typed `serde_json::Value`, preserving schema version 1.
- Ordinary full/fast/JSON reports do not create report files. Manual
  `-r`/`--report`/`-s`/`--save` uses unique, create-new,
  symlink-resistant filenames and never overwrites an existing path.
- Root/system disk aggregation avoids summing overlapping or unrelated volumes.
- CPU load exposes raw Unix runnable-queue averages plus normalized percent of
  logical capacity; Windows leaves time-window loads absent instead of cloning an
  instantaneous sample.
- Unknown physical topology and virtualization remain unknown rather than being
  labeled as logical cores or Bare Metal.
- Update payloads use randomized private staging, response caps, explicit
  cleanup, strict version parsing, and post-install verification. Likely
  endpoint-policy create/write/sync/launch blocks stop the fallback chain,
  preserve the current install, and return actionable failure without a
  force/direct-overwrite path.
- Both Mac cargo-dist archives are fail-closed behind Developer ID signing,
  hardened runtime/timestamp, and Apple Notary Service acceptance. The exact
  signed bytes are repacked and the sidecar/manifest checksums regenerated
  before upload.
- Windows-specific code passes xwin clippy with `-D warnings`; v4.1.0 also has
  live Alienware validation described below.

## 6. Personal hardware continuation

### A. Personal Alienware / Windows

**v4.1.3 evidence complete; v4.2.2 UAC continuation open.** The natural Global MSI v3.17.0 → v4.0.1 → v4.1.3
path preserved the Program Files binary, Global markers, one MSI registration,
and machine PATH without a duplicate. Public and installed reports confirmed
16 physical, 22 logical, `6P + 10E`, both GPUs, and the remaining full/fast/
table/JSON/manual-save, code-page, failure/recovery, cleanup, and performance
rows. Three v4.1.3 → v4.2.2 attempts reached the exact pinned Global MSI and
cancelled safely at UAC; each left the sole v4.1.3 installation unchanged and
returned the versionless recovery path. Repeat only when the user is present
to approve UAC, then rerun the same one-copy/origin/PATH/functionality matrix.

- OS edition/build/architecture and model/motherboard/BIOS
- CPU model, physical/logical topology, socket count, frequency provenance, GPU
- system drive mount/filesystem/used/available semantics
- RAM/swap, battery/AC state, BitLocker, boot mode, uptime/session distinction
- default-route IP, DNS, SSH client IP, username, terminal, shell, locale/login
- installer-origin detection and the installed edition's `tr300 update --json`
- Console code-page restoration and full/fast runtime budget

Record command evidence and every discrepancy in `TESTING.md`; never include
serial numbers. The managed work machine's antivirus freeze remains a separate
endpoint-policy case.

### B. Linux AMD64 laptop

- Full/fast/table/JSON/Markdown parity
- default-route IP and resolver behavior
- CPU topology/frequency/load, GPU filtering, disk/memory definitions
- battery health/AC state, root encryption, boot mode, terminal/locale/login
- unelevated vs elevated `dmidecode`, ZFS/non-ZFS graceful paths

### C. Raspberry Pi 4 (64-bit aarch64 baseline)

- devicetree CPU/model names and nonzero rated frequency
- physical/logical cores, load, memory, root filesystem, network/DNS
- battery absence, missing desktop/tool fallbacks, fast runtime budget
- installer/update path on the actual distribution

## 7. v4.0.1 fix-forward release outcome — complete

The maintainer explicitly approved sections 4A–4C after release, accepting
forward patches. Every Mac/local/hosted gate still passed before publication.

The immutable `v4.0.0` tag points to
`c21d5981d4109199fa4bcba15ef8af6285a33d56`. CI run 29389974094 passed and
crates run 29390118811 published the source package, but release run
29390216481 failed closed before hosting: the clean Apple runners imported the
identity but `codesign` could not resolve it because the new keychain was not
on the user search list. Do not move or delete that tag. v4.0.1 is the required
patch fix-forward.

- Release source commit:
  `b67ad083503d0fff840af8467015d05c659268ea`.
- Clean-tree local package gate: 39 packaged files; locked publish dry-run
  compiled successfully.
- Exact-SHA CI: run 29391956665, success across all 13 blocking jobs.
- Exact-SHA crates workflow: run 29392101640, success; unyanked crate checksum
  `55086eb631a3b67c8ab0eaa53b9c3783097044ef77321ec8e6849c30e32275da`.
- Explicit tag `v4.0.1` resolves to the release SHA; `v4.0.0` remains unchanged.
- Cargo-dist run 29392185522 and Windows Installers run 29392382949 succeeded.
- Hosted Apple `Accepted` submissions: arm64
  `97b0c295-89d8-4758-a4c3-1dc345c28f0e`; x86_64
  `09cf1403-e546-4f5e-8de1-9bf92fd602e9`.
- The public GitHub Release is non-draft/non-prerelease with exactly 28 assets.
  Both downloaded Mac archives match sidecar/aggregate/manifest/GitHub digests,
  report 4.0.1, and pass strict Developer ID/team/identifier/runtime/timestamp/
  embedded-certificate checks. Canonical/legacy installer aliases match, and
  every supplemental Windows installer matches its sidecar.

## 8. Homepage deployment — complete

- Homepage commit `d77397479ad2b1189cce86b5402eaf1cc966abdf` is pushed to its
  default branch and production at `https://reports.qubetx.com/` serves its
  exact `index-DghJyecZ.js` bundle.
- Package 1.13.0 describes v4.0.1, all four manual save spellings, read-only
  default/startup output, native accuracy semantics, fail-safe managed-Windows
  updates, and enforced notarized Apple Silicon/Intel downloads.
- ESLint, Vite build, wrapper syntax/equality, canonical release/package/docs/
  installer links, and Chrome desktop/mobile checks pass. There is no horizontal
  overflow or site-origin console error; every sample row is exactly 51 columns.
- SD-300 and Shaughv OS remain intentionally WIP-delisted and must not be
  re-linked until their separate work is ready.

## 9. Non-negotiable contracts

- Keep one shared Rust architecture and preserve both binary and library APIs.
- Optional probe failure yields `None`/fallback, never a fabricated claim or a
  failed whole report.
- `--fast` remains prompt-safe and below the 1.5s CI budget.
- JSON schema version 1 permits additive keys only; breaking changes require a
  version bump and migration notes.
- Table output remains 51 display columns unless explicitly redesigned.
- Do not surface unique device identifiers.
- Keep `Cargo.toml` `rust-version` and `rust-toolchain.toml` channel in lockstep.
- Never tag before exact-current-main CI and its automatic trusted-OIDC crates
  publication settle.
- Never publish locally just because registry credentials are available.
- Windows installer GUIDs and `InstallSource` marker strings are permanent and
  must remain in lockstep across WiX, Inno, updater, and migration code.
- Shared/macOS/release changes require native Apple Silicon and native Intel
  hosted validation. Direct-PKG or compatibility-DMG changes also require
  sign/notary/staple/Gatekeeper, scoped-home managed refusal without payload or
  receipt mutation, clean/native install/update/uninstall, checksum-bound public
  v4.2.2 managed -> candidate refresh -> receipt-aware Complete -> PKG, and
  PKG-to-managed proof on both architectures.
  A physical Mac is optional unless those runners expose a GUI-only defect.

## 10. Completion state

The v4.0.1 **release is complete**. Observed evidence satisfies every condition:

- Mac evidence above remains green in hosted blocking CI.
- All local release gates pass from a clean tree.
- Crates.io and GitHub Release point to the exact tested commit/tag.
- Both Mac archives are Developer ID signed/Apple accepted and all expected
  release assets/self-update discovery are verified.
- The homepage accurately reflects the deployed release and is live.

The v4.2.2 release is complete. The v4.2.0 crate/tag and v4.2.1 30-asset
incomplete release/tag/crate remain immutable. The broader
personal-hardware milestone stays open for AMD Linux and Pi 4 evidence after
this release, plus the user-approved Alienware v4.1.3 → v4.2.2 UAC ceremony.

The v4.3 release campaign is **complete** at exact source/tag `19246b76`.
v4.3.12 passed exact-main CI, automatic trusted-OIDC crates publication,
native Apple preflight, private 24-to-30 asset assembly, private Windows proof,
macOS-only exact 34-asset publication, and every post-public smoke/validation
gate. Never move or reuse v4.3.0 through v4.3.11; the first five created no
draft, the exact v4.3.5 through v4.3.8 24-asset drafts and exact v4.3.9 through
v4.3.11 30-asset drafts remain private.
