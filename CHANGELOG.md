# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [5.5.0] - 2026-12-13

### Added

- Show whole-device GPU utilization on macOS when a driver reading identifies one adapter unambiguously. Preserve missing values and legacy GPU names. (#macm6)

### Changed

- Windows Fast reads CPU inventory without initializing usage counters. Both modes count active logical processors across processor groups and can recover the processor name from the registry. (#perf55)
- Windows Full overlaps the optional BitLocker query with GPU sampling. It waits up to one second from launch for ordinary users and two seconds when elevated, and accepts results already available after sampling. (#perf55)
- Linux checks up to eight ancestors in procfs, uses kernel exit notifications for short commands where available and skips redundant firmware lookups when sysfs already supplied the values. (#perf55)
- Batch Mac CPU topology keys and collect GPU activity alongside System Profiler. (#macm6)
- Refresh the locked `pin-project-lite` dependency to 0.2.19 to replace a withdrawn release.

## [5.4.2] - 2026-12-07

### Fixed

- Bind the Windows PowerShell installation to its receipt before staging either running command for replacement. Managed updates preserve the existing prefix, including when an emulated x64 installation selects native ARM64.
- Update `serde_json` to 1.0.157 to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## [5.4.1] - 2026-12-07

### Fixed

- Build every Windows installer from the command pair in its matching portable archive. This preserves the x64 Global MSI’s ability to run without a separately installed Visual C++ runtime.
- Recover the Corporate MSI or EXE update channel at a custom directory on Windows ARM64 using the registered Windows Installer product and destination.

## [5.4.0] - 2026-12-07

### Added

- Add `tr300 gpu` and `report gpu` with per-adapter text and schema-versioned JSON diagnostics. Standard and startup reports can include attributed activity and temperature within their collection and display budgets.
- Add native Windows ARM64 portable downloads and Global and Corporate MSI and EXE installers. Windows update selection accounts for the host architecture and existing installation channel.

## [5.3.0] - 2026-12-01

### Added

- Cycle the manual and startup report modes with Left/Right from the settings screen. Within a list, Left/Right wraps the highlight and Enter selects the choice.

## [5.2.0] - 2026-12-01

### Changed

- Open a full-screen, keyboard-driven account settings menu with `tr300 config` or `report --config`. Small terminals get a compact layout. Complete uninstall retains its separate path confirmation.

## [5.1.0] - 2026-11-30

### Added

- Add an Auto startup setting that chooses Full in recognized local graphical
  terminals and Fast over SSH, on text consoles, and in unknown sessions.

### Changed

- Full startup prints the complete report regardless of terminal height.

## [5.0.0] - 2026-11-28

### Added

- Open account settings with `tr300 --config`, `tr300 config`, or either
  form through `report`. Set the interactive default, enable or disable
  auto-run, and select the startup collection mode. The menu also opens
  the existing uninstall flow with a separate confirmation for complete removal.
- Both command names accept `help` and `--help`. The reference and the
  generated man pages include examples and v4 migration guidance.

### Changed

- `-f`, `--fast`, and `fast` select fast collection and fit table output to
  the interactive terminal. Fast JSON and redirected reports keep their
  existing layouts. Full remains the factory default.
- The `--full` option was removed. Use the default report or select
  **Show a full report** in settings. Long help includes migration guidance
  for users and in-place updates from prior releases.

### Fixed

- Update the locked `url` dependency to 2.5.9 to address RUSTSEC-2026-0592.

## [4.5.1] - 2026-11-21

### Changed

- The adaptive startup report budgets thin section dividers alongside its rows. Hardware, operating system, resource usage and session details stay together. Interactive SSH keeps connection details first, and short panes retain space for the prompt.

## [4.5.0] - 2026-11-20

### Added

- Add a viewport-aware startup report with local hardware and SSH identity, power and endpoint priorities. (#startup)
- Enable scoped shell integration during managed installs and Global native installs. Honor account-level opt-outs across repairs and upgrades.

## [4.4.4] - 2026-11-11

### Fixed
- Deliver the consolidated trusted-helper, managed-installer, archive-binding, staging, and dependency security hardening from the earlier candidates in the complete public v4.4.4 distribution. (#sec35)
- Capture complete native `--version` output and immediately save the real global exit status before selecting a line in the managed PowerShell wrapper. Early `Select-Object -First 1` pipeline termination or a caller's script-local status shadow could falsely reject successful fresh managed takeovers. Keep genuine nonzero exits and mismatched versions blocked. (#sec35)
- Update transitive `rustix` to 1.1.6 to clear the extended-attribute unsoundness warning RUSTSEC-2026-0486. (#sec35)

### Internal
- Run build-backed transaction fixtures after compiling both commands, under PowerShell 7 and Windows PowerShell 5. Cover unset/zero/nonzero prior status, repeated complete verification, wrong expected versions, and a compiled correct-looking version probe that actually exits 37 for either command. (#sec35)

## [4.4.3] - 2026-11-11

> Release status: exact unyanked crate/tag and signed archives passed; the private 30-asset draft stopped on managed PowerShell native-version verification. Preserve it unchanged; fix-forward v4.4.4.

### Fixed
- Bind implicit collector and maintenance helpers to protected operating-system locations, safe working directories, and a trusted child search environment across Windows, macOS, and Linux. Preserve collection budgets, optional-probe fallback, and the user's explicitly selected Cargo toolchain. (#sec35)
- Restrict fresh PowerShell module search and the complete managed-installer child chain; bind the Windows ZIP to its prepared release digest before extraction, including private frozen validation inputs. (#sec35)
- Strengthen native-installer staging permissions and Windows verified-payload custody through installer completion. Randomized exclusive creation remains required; Unix protection is against other users, not an already compromised account. (#sec35)

### Internal
- Reuse the pinned cargo-audit executable in read-only CI, with protected-main-only cache saves, version validation, and a fresh vulnerability audit on every run. Keep the complete platform and release gate inventory. (#sec35)

## [4.4.2] - 2026-11-11

> Release status: exact unyanked crate and immutable tag published; signed 24-asset draft remains private. Downstream publication was stopped for the consolidated v4.4.3 audit fixes.

### Fixed
- Pin cargo-dist 0.31.0's generated Apple release builders to native `macos-15` and `macos-15-intel`. GitHub retired the default ARM `macos-14` image, cancelling v4.4.1 before runner assignment or any signing/publication. Preserve that immutable tag and exact published crate; v4.4.2 carries all v4.4.1 security fixes through a new complete release. (#sec35)

### Internal
- Validate the actual generated release matrix in both pre-tag CI and the Release plan before exposing build inputs. Require one native job per Apple target, exact runner and host architecture, and no container. Positive and negative fixtures cover retired, swapped, missing, duplicate, and non-native plans. (#sec35)

## [4.4.1] - 2026-11-10

> Release status: exact unyanked crate published; immutable tag retained. GitHub distribution stopped before draft creation on a retired Apple ARM runner. Fix-forward: v4.4.2.

### Fixed
- **Windows managed self-updates no longer execute a `pwsh.exe` selected from
  `PATH`.** The updater now invokes Windows PowerShell only through the absolute
  system-directory path returned by Windows and does not fall back to a
  PATH-resolved PowerShell 7 executable, preventing a hostile working directory
  or `PATH` entry from supplying the updater process.

### Security
- Resolve the remaining PR #2 GPU-helper risk with fixed trusted Linux `lspci` paths and absolute macOS `ioreg`/`sysctl` paths. Windows already reads GPU registry data through native APIs. PR #1 is superseded by private randomized staging and exclusive file creation. (#sec35)
- Update locked rustls to 0.23.46, rustls-webpki to 0.103.16, and webpki-roots to 1.0.10, resolving all six advisories reported by the current dependency audit. (#sec35)

### Internal
- Bound retries of Linux `ETXTBSY` to one second when starting the copied `report` integration fixture, and reproduce the kernel error with a temporary writable handle before verifying the unchanged no-PATH-fallback assertions. Product launch behavior is unchanged. (#sec35)

## [4.4.0] - 2026-09-24

### Fixed
- Both Windows MSI editions now embed the complete PolyForm Noncommercial
  1.0.0 license, including the required copyright notice, instead of WiX's
  placeholder EULA. The EXE installers already use `LICENSE`; the macOS
  PKG/compatibility DMG has no license dialog to replace. (#eula)
- Installer and cleanup preflights require positive ownership of the new
  companion; older single-binary receipts cannot authorize deleting an
  unrelated `report`. Native installers reject collisions before payload
  mutation, and managed wrappers validate Cargo/receipt inventories.
- Concurrent Windows updates preserve recovery files belonging to active transactions.
- Windows updates stage both loaded executables and restore both on failure.
  Ambiguous partial rollback preserves unproven files and reports recovery
  paths instead of claiming complete restoration. Unix `report` replaces
  itself with the canonical process to preserve signals and avoid file locks.

### Added
- **Every supported distribution now installs a real `report` command beside
  `tr300`.** The new binary is included in cargo-dist archives/installers, both
  Windows MSI editions, both Inno Setup editions, the signed/notarized macOS
  PKG/DMG, Cargo installs, and the managed shell/PowerShell channels. Bare
  `report` produces the normal full report; `--fast`, `--full`, `--json`,
  `--ascii`, title/color/elevation controls, and explicit Markdown saving are
  supported.
- **`report` is a full alias for `tr300`.** Every argument, including install,
  update, and uninstall, is forwarded to the exact adjacent `tr300` payload
  without a shell or PATH lookup. Help, version, output, and exit status use
  the canonical CLI implementation.
- **Both commands now have generated command references.** `tr300(1)` covers
  the full reporting and lifecycle surface, while the new `report(1)` page
  contains the same reporting and maintenance options. The `-h` and `--help` forms for
  both commands are release-tested against their complete visible surfaces.

### Changed
- **Shell profiles no longer create a TR-300-owned `report` alias.** Rerunning
  `tr300 install` refreshes the owned auto-run block and retires the legacy
  alias. Foreign aliases, functions, and executables remain untouched and
  receive a shadowing warning.
- **Install, update, migration, rollback, and Complete uninstall treat
  `tr300` plus `report` as one product payload.** Transactions snapshot both
  commands, packages verify both versions and matching help output,
  and hosted Windows/macOS lifecycle gates require both files to install,
  update, and uninstall together. The public asset count remains 34 because
  the companion lives inside existing archives and packages.
- **`tr300 config` remains intentionally unsupported.** Runtime configuration
  is still CLI-driven, and the invalid positional word exits with clap's
  argument error rather than silently doing nothing.

### Security
- Update the locked rustls dependency to 0.23.45 (and rustls-webpki to
  0.103.15), resolving RUSTSEC-2026-0285. The release dependency audit passes.
- **Windows deferred self-uninstall now launches the OS-owned absolute
  `cmd.exe`.** It no longer relies on PATH to resolve the helper that removes
  the two exact packaged siblings after the running image exits.

## [4.3.12] - 2026-08-25

### Changed
- **This distribution-only fix-forward completed cross-platform publication;
  product behavior and installer policy are unchanged.** The v4.3.11 crate,
  tag, and exact private 30-asset draft remain immutable. Exact v4.3.12
  source/tag `19246b76f39c53340e6be62a332cedca9bca766c` passed trusted-OIDC
  crates publication, the private 24-to-30-to-validated-to-34 chain, native
  Intel/Apple Silicon package lifecycles, and post-public validation. The
  public GitHub release has exactly 34 nonempty digest-bearing assets and is
  the stable `latest` release.

### Fixed
- **Native Mac validation now removes its second-home fixture with the
  privilege required by the root-owned `/Users` parent.** Nested runner-owned
  directories are removed normally, then only the exact validated top-level
  fixture directory is removed with `sudo`. Executable provenance coverage
  rejects the former combined unprivileged cleanup.

### Security
- **The failed v4.3.11 GitHub distribution remains private and immutable.**
  Exact source/tag `c88ddc21d902ccf21158585dd60b89d37650424b` passed exact-main
  CI `32864501691`, trusted-OIDC crates publication `32864502146`, native
  Apple preflight `32865435959`, Release `32865635948`, and Windows Installers
  `32866237615`; private Windows validation `32866624445` also passed. Draft
  `376514152` reached exactly 30 assets. macOS run
  `32866237569` built, signed, and notarized both native artifacts; both native
  jobs proved the managed-install rejection and unchanged existing state, then
  failed while the harness removed its fixture from root-owned `/Users`
  without privilege. The publisher and public smokes skipped, so no GitHub
  release became public.

## [4.3.11] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward; the v4.3 report behavior is
  unchanged.** The v4.3.10 crate, tag, and exact private 30-asset draft remain
  immutable. v4.3.11 is the sole active candidate for complete cross-platform
  GitHub distribution.

### Fixed
- **Native Mac validation now proves the managed-install rejection at both
  observable boundaries.** It runs the exact `preinstall` extracted from the
  signed PKG to bind the human recovery diagnostic, then runs PackageKit and
  requires its generic preinstall failure (`PKInstallErrorDomain Code=112`
  with `NSFilePath=./preinstall`) while retaining the unchanged managed binary,
  unchanged managed receipt, absent native payload, and absent native receipt
  checks.

### Security
- **The failed v4.3.10 GitHub distribution remains private and immutable.**
  Exact source/tag `e8b0bb73f895f3c2b2d2f62fd39df5846db8f526` passed exact-main
  CI `32854836544`, trusted-OIDC crates publication `32854836651`, native
  Apple preflight `32855676983`, Release `32855768841`, Windows Installers
  `32856291489`, and private Windows validation `32856682126`. Draft
  `376446284` reached exactly 30 assets. macOS run `32856291645` signed and
  notarized both native artifacts, then both native validation jobs failed only
  because the harness searched PackageKit output for a script-owned human
  message. No GitHub release became public. PR #28 repaired that exact harness
  boundary and merged as `e55c71bd35d410cc0abda5419168c5384f92690a`
  after exact-head CI `32859056143`; exact-main CI `32859831814` passed. A
  recovery dispatch `32860673370` correctly refused the old tag because its
  source no longer equaled protected `main`, so the immutable-tag policy
  requires this patch release instead of moving or reusing v4.3.10.

## [4.3.10] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3
  report behavior.** The immutable v4.3.9 crate, tag, and exact 30-asset
  private draft remain preserved. v4.3.10 is the sole active candidate for the
  complete cross-platform GitHub download release.
- **Global Windows live-image repair is qualified at the boundary where its
  immutable download URL exists.** Private validation re-runs the already-
  frozen MSI/EXE bytes for same-version repair; the automatic post-public
  validation invokes the real Global update worker against the published exact
  tag. Production updater custody and channel selection are unchanged.

### Fixed
- **The final macOS signer accepts checksum-manifest rows in any producer
  order while still requiring the exact three names once each.** An exact
  parser rejects missing, extra, duplicate, renamed, malformed-hash, and
  malformed-delimiter records independently of runner locale or `sort`
  behavior. Executable fixtures cover every valid ordering and the fail-closed
  cases.
- **Private Windows acceptance no longer asks the production update worker to
  fetch an intentionally unpublished draft asset.** The private matrix retains
  frozen-byte install, repair, transition, rollback, registration, PATH, and
  uninstall checks. The public matrix retains the real Global MSI/EXE live-
  image transaction and now captures worker output when that proof fails.

### Security
- **The failed v4.3.9 GitHub distribution remains private and immutable.** Tag
  and main resolve to `a4a75e975ebceba90a585deeb4767a4546504a18`;
  exact-main CI `32848574652` passed 20/20, trusted-OIDC run `32848574607`
  published the exact unyanked crate, native Apple credential preflight
  `32849403638` passed, Release `32849508590` passed all 13 jobs, and Windows
  Installers `32850002419` assembled exact private draft `376401700` with 30
  assets. macOS run `32850002313` then stopped before Apple credential use on a
  locale-sensitive checksum-name comparison even though all three payload
  hashes passed. Private Windows validation `32850359079` passed every other
  case but correctly could not run the Global worker against anonymous v4.3.9
  URLs while the release was still private. The attestation and all macOS
  publication jobs skipped; no GitHub release or homepage change became public.

## [4.3.9] - 2026-08-25

### Changed
- **This is a narrow distribution-only fix-forward carrying the unchanged v4.3
  product behavior.** The immutable v4.3.8 crate, tag, and exact private draft
  remain preserved. v4.3.9 became the next complete-download candidate and is
  retained as immutable evidence of the later pre-public stops recorded above.

### Fixed
- **The macOS package input consumer now accepts the same exact six-file
  inventory produced by its trusted Release-artifact freezer.** The two
  checksum-bound shell installer sources are deliberate inputs alongside the
  two signed Apple archives and their sidecars; the downstream preparation job
  must validate that complete set instead of enforcing its obsolete four-file
  archive-only contract.
- **The Windows Inno Setup bootstrap receives read-only GitHub authorization
  only where its pinned-installer attestation verification requires it.** Build
  and packaging remain read-only; the repair restores `github.token` to the
  verification step without granting Release mutation access, then removes and
  verifies removal of `GH_TOKEN` before launching the third-party installer.

### Security
- **The failed v4.3.8 GitHub distribution remains private and immutable.** Its
  exact source and crate passed CI/OIDC, Release created the correct private
  24-asset draft, and the macOS workflow stopped in an uncredentialed input-
  preparation job before package build or publication. No public GitHub
  release was created. The parallel Windows build completed the Corporate MSI,
  then failed closed before both Inno EXE builds and before any Windows artifact
  upload or publication because its hardened job did not pass `GH_TOKEN` to
  `gh release verify-asset`.

## [4.3.8] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** The exact source and unyanked crate are published, and its exact
  24-asset GitHub draft remains private. The immutable tag is not moved or
  reused; v4.3.9 fixes forward the next packaging boundary.
- **The release ledger now records GitHub's draft-visibility contract
  explicitly.** Only callers with push access receive draft releases from the
  releases listing. The read-only downstream tokens used by v4.3.7 therefore
  received zero matching records even though the exact draft existed and was
  visible to the push-access publisher and maintainer.

### Fixed
- **The v4.3.8 private-draft visibility and custody repair passed its reviewed
  source gates.** Fresh no-checkout resolver/freezer jobs successfully bound
  the private Release while checked-out builders and candidate execution stayed
  read-only.
- **Private-draft access is isolated from checkout, build, and candidate
  execution.** Fresh no-checkout resolver/freezer jobs receive push-capable
  `contents` access only to enumerate, bind, and freeze the exact private
  Release. Checked-out builders and every job that executes installer or
  package bytes remain read-only; only fresh no-checkout publisher steps perform
  mutations on the already-bound draft.

### Security
- **The v4.3.8 chain created no public GitHub release.** Tag and main resolve to
  `0b726a854666ed73e42fda675645a097fa887824`. Exact-main CI `32842065507`
  passed 20/20; trusted-OIDC run `32842065501` published unyanked v4.3.8 with
  checksum `f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`;
  native preflight `32842865442` passed. Release `32842969776` passed all 13
  jobs and created exact private 24-asset draft `376357745`. macOS run
  `32843468883` then failed deterministically in prepare job `97787965884`:
  the trusted freezer produced its intended six-file Apple/source inventory,
  while the consumer still required only four archive files. All macOS build,
  publish, and smoke jobs skipped. Windows Installers `32843468892` also failed
  deterministically in build job `97787896541` at `Install the pinned official
  Inno Setup 6.7.3`: `gh release verify-asset` had no `GH_TOKEN` after build-job
  hardening. Windows publication skipped, the draft stayed private at exactly
  24 assets, and nothing became public.
- **The failed v4.3.7 GitHub distribution remains private and immutable.**
  Crates.io serves unyanked `tr300` v4.3.7 with checksum
  `225ccf12c8b1d844f74ffe18ac8164ee4fc3cbe96214e3b864f9606ddbd5554c`.
  Tag and main both resolve to
  `b9aa12850720b49c120c6465cefd094a843c5fc4`. Release run `32835470143`
  passed all 13 jobs and created exact private draft `376309349` with 24
  nonempty assets. Windows Installers `32835918254` and macOS Universal Package
  `32835918239` then failed in their initial read-only draft resolvers after
  receiving zero matching records; Windows validation skipped. No downstream
  build or mutation occurred, no asset was added, and nothing became public.

## [4.3.7] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** The immutable v4.3.6 crate and tag remain published, and its
  correct 24-asset GitHub draft remains private. v4.3.7 repaired the checksum
  handoff, reached its own exact private 24-asset draft, and is now immutable;
  v4.3.8 later repaired the downstream draft-visibility boundary before the
  Apple/Windows stops recorded above.

### Fixed
- **The fresh release publisher now reads the managed shell-installer digest
  from the checksum manifest using the filename format actually written by
  `sha256sum`.** GNU text-mode records place `tr300-installer.sh`, without a
  literal `*`, in field two. The corrected exact-field match propagates the
  verified 64-hex digest to the downstream Windows and macOS workflows.
- **The executable release-host fixture now runs through the checksum handoff.**
  It supplies the real two-space checksum record, executes the production
  post-create list/by-ID/digest/output tail, and requires the exact managed
  installer digest in `GITHUB_OUTPUT`, so the v4.3.6 typo fails locally.

### Security
- **The v4.3.7 chain created no public release.** Its exact source and unyanked
  crate published successfully, and tagged Release `32835470143` passed all 13
  jobs before creating exact private draft `376309349`. Both immediate
  read-only downstream resolvers received zero draft records and failed before
  build, credential, or mutation work; validation skipped and the 24-asset
  draft remains private.
- **The failed v4.3.6 chain created no public release.** Exact-main CI,
  trusted-OIDC crate publication, native Apple credential preflight, every
  platform build, both Apple signing/notarization jobs, global assembly, and
  fixed 24-asset preparation passed. Hosting created and revalidated the exact
  private draft, then stopped while extracting the already-verified managed
  installer digest. All downstream workflows skipped; the private draft and
  immutable tag remain untouched.

## [4.3.6] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** Its immutable crate and tag remain published. Its correctly
  assembled 24-asset GitHub draft remains private after the host checksum
  handoff failed. v4.3.7 later repaired that handoff but exposed the downstream
  draft-visibility boundary; v4.3.8 later repaired that boundary before the
  subsequent deterministic stops recorded above.

### Fixed
- **Every pre-public workflow now identifies private drafts through the
  authenticated, fully paginated releases collection.** Release hosting first
  proves the exact tag is absent, then binds the created draft URL to exactly
  one tag/target/title/asset record and its positive numeric release ID.
  Windows packaging, private Windows validation, native Mac validation, and the
  final Mac publisher carry that ID forward and re-read `/releases/{id}` before
  any privileged mutation. Public and post-public tag lookups are unchanged.
- **Executable release-host regression coverage now models GitHub's real draft
  visibility.** The extracted production list/create/list sequence runs against
  a stateful mock where the by-tag endpoint remains 404 for drafts. It accepts
  one exact draft and rejects a page-two pre-existing release before mutation,
  duplicates, wrong targets, public/prerelease records, missing or extra assets,
  and zero-byte assets.

### Security
- **The failed v4.3.6 chain created no public release.** Its tagged Release run
  completed every build, both Apple signing/notarization jobs, global assembly,
  and exact 24-asset preparation. Hosting created and revalidated the correct
  private draft by numeric ID, then searched a GNU `sha256sum` record for a
  literal-star filename that the record does not contain. The run failed,
  downstream workflows skipped, and the draft remains private and immutable
  evidence.

## [4.3.5] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** Its immutable crate and tag remain published. Its correct
  24-asset GitHub draft remains private after the host assertion failed;
  v4.3.6 was its immediate immutable fix-forward, and later immutable repairs
  and their results are recorded in the newer entries above.

### Fixed
- **Release metadata validation now preserves the complete cargo-dist manifest.**
  The uncredentialed 24-asset preparation step validates the stable title, body,
  and prerelease fields with an explicit `jq` branch that returns the original
  object on success and errors on malformed input. An executable regression
  extracts the production validation/projection chain, proves unrelated
  manifest fields survive unchanged, verifies the projected release metadata,
  and rejects prerelease, missing, empty, non-string, boolean, and null inputs.

### Security
- **The failed v4.3.5 tag stopped with a correct private draft and no public
  release.** Exact-main CI, trusted-OIDC crates publication, native preflight,
  all six platform builds, both Apple signing/notarization jobs, global
  assembly, and 24-asset preparation succeeded. Hosting created the exact
  private draft, then its release-by-tag REST assertion returned 404 because
  GitHub does not expose drafts through that endpoint. Downstream workflows
  skipped; the private draft and immutable tag are not moved or reused.

## [4.3.4] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** The immutable v4.3.3 crate and tag remain published. v4.3.4
  reached crates.io and proved the repaired Apple archive/signing path, but its
  tagged GitHub packaging run stopped in read-only metadata preparation before
  draft creation; v4.3.5 is the next complete-download candidate.

### Fixed
- **Apple archive staging now accepts cargo-dist's exact safe Unix mode
  encoding.** The pinned producer stores matching POSIX file-type bits together
  with `0755`/`0644` permissions. Both the fresh signer and downstream universal
  installer preparation accept only that representation or the equivalent
  permission-only form, while continuing to reject mismatched types, special
  permission bits, links, traversal, unexpected members, and oversized output.
  Extracted-workflow fixtures reproduce the real raw tar headers and exercise
  both accepted forms plus type-confusion and setuid rejection.

### Security
- **The failed v4.3.3 tag stopped before credential use or partial release
  creation.** Exact-main CI, trusted-OIDC crates publication, native preflight,
  and all six tagged platform builds succeeded. Both Apple signers then rejected
  the safe producer mode encoding before signing or notarization. No GitHub
  draft exists for v4.3.3, and its immutable tag is not moved or reused.

## [4.3.3] - 2026-08-25

### Changed
- **This is a distribution-only fix-forward carrying the unchanged v4.3 product
  behavior.** The immutable v4.3.2 crate and tag remain published. v4.3.3
  reached crates.io, but its tagged GitHub packaging run failed closed before
  credential use; v4.3.4 is the next complete-download candidate.

### Fixed
- **Release custody now models cargo-dist 0.31.0 checksum bytes exactly.** Raw
  cargo-dist sidecars and its aggregate checksum end with one blank line after
  the final checksum record. Fresh Apple signers require that exact two-LF
  producer form before staging, while the 24-asset preparation step verifies
  all raw source/Linux/Windows sidecars plus `sha256.sum` before rewriting them
  to a canonical one-LF public form. Regression fixtures execute the extracted
  workflow code against the observed producer bytes and reject missing, extra,
  CRLF, same-length trailing-garbage, signed-sidecar, and aggregate mutations
  without changing any fixture file.

### Security
- **The failed v4.3.2 tag stopped before credential use or partial release
  creation.** Exact-main CI and trusted-OIDC crates publication succeeded, then
  all six platform archives built; both Apple signers rejected the valid raw
  two-LF sidecars before signing or notarization. No GitHub draft exists for
  v4.3.2, and its immutable tag is not moved or reused.

## [4.3.2] - 2026-08-24

### Added
- **This version carries the complete v4.3 product and distribution change
  set.** Reports can include deterministic, fault-aware Linux CPU/GPU
  temperatures (including `soc_thermal`) and mode-bounded NVIDIA GPU
  temperature on Windows. Windows CPU temperature stays absent/JSON `null`
  because ACPI zones do not establish CPU identity; macOS thermals remain
  unavailable. Schema-v1 JSON adds nullable `cpu.temperature_c` and
  `cpu.gpu_temperature_c`, and `-f/--full` explicitly selects the existing
  default full collection mode.

### Changed
- **Distribution status:** exact v4.3.2 passed main CI and published to
  crates.io through trusted OIDC. Its immutable tag built all six platform
  archives, but both Apple signer jobs rejected cargo-dist 0.31.0's valid
  two-LF checksum-sidecar ending before signing, notarization, upload, or draft
  creation. Version 4.3.3 fixes forward without moving or reusing the tag.
- **Windows full-mode collection is materially faster on the controlled
  Alienware benchmark.** Seven alternating runs per version measured medians
  of 5146.9 ms and 2120.2 ms: 58.8% less elapsed time and a 2.43× runtime
  ratio. Eleven fast-mode runs measured 257.3 ms and 260.4 ms (+1.2%), which is
  background-level and supports no fast-mode performance-gain claim.
- **Managed-to-PKG switching on macOS is an explicit safe sequence:** refresh
  through the managed installer, choose receipt-aware Complete uninstall, then
  run the direct PKG. Its preinstall refuses standard managed evidence across
  `/Users` and eligible local Directory Service homes before payload placement;
  clean/native upgrades and PKG-to-managed remain supported.

### Fixed
- **Linux battery selection and macOS fallback parsing are stricter.** Linux
  accepts well-formed `*_now`/`*_avg` readings, signed/zero current and power,
  rejects explicit Device/absent/malformed supplies, and selects
  deterministically. macOS accepts only a recognizable `InternalBattery`
  record. The historical Raspberry Pi "30%" source remains unverified pending
  physical sysfs evidence.
- **The Windows cargo-dist bootstrap accepts the official installer's ordinary
  NTFS hard-linked alias while still rejecting reparse-point redirection.** The
  exact shared bootstrap now runs in ordinary Windows CI before a release tag
  can be qualified.
- **Every native Apple release path is compatible with macOS system Bash
  3.2.** Exact input inventories use non-following Python standard-library
  inspection instead of Bash-4-only associative arrays or `mapfile`; both
  native Mac CI legs syntax-check every affected inline workflow and tag-only
  build-matrix block, execute the exact checkout-free signer staging, and run
  all three exact installer inventories against positive and fail-closed
  fixtures. Immutable `v4.3.0` and `v4.3.1` stopped before draft
  creation on the superseded Windows and Apple packaging defects respectively.

### Security
- **Crate and installer publication use the automatic exact-source custody
  chain.** Accepted `main` pushes publish crates only through short-lived
  trusted OIDC after exact CI/package proof. One qualified stable tag then
  drives the private 24-base → 30-Windows → validated → 34-asset native-Apple
  chain and post-public smokes without recurring approval clicks or a
  long-lived crates token. Apple credentialed signers remain fresh and
  checkout-free.

## [4.3.1] - 2026-08-24

### Added
- **This crate carries the v4.3 product changes, although its immutable tag did
  not produce a GitHub download release.** Reports can include deterministic,
  fault-aware Linux CPU/GPU
  temperatures (including `soc_thermal`) and mode-bounded NVIDIA GPU
  temperature on Windows. Windows CPU temperature stays absent/JSON `null`
  because ACPI zones do not establish CPU identity; macOS thermals remain
  unavailable. Schema-v1 JSON adds nullable `cpu.temperature_c` and
  `cpu.gpu_temperature_c`, and `-f/--full` explicitly selects the existing
  default full collection mode.

### Changed
- **Distribution status:** exact v4.3.1 passed main CI and published to
  crates.io through trusted OIDC. All six tagged platform builds then passed,
  but both fresh Apple signing jobs stopped before signing, upload, or draft
  creation because macOS system Bash 3.2 rejected Bash-4-only workflow syntax.
  The tag remains immutable and v4.3.2 fixes forward.
- **Windows full-mode collection is materially faster on the controlled
  Alienware benchmark.** Seven alternating runs per version measured medians
  of 5146.9 ms and 2120.2 ms: 58.8% less elapsed time and a 2.43× runtime
  ratio. Eleven fast-mode runs measured 257.3 ms and 260.4 ms (+1.2%), which is
  background-level and supports no fast-mode performance-gain claim.
- **Managed-to-PKG switching on macOS is now an explicit safe sequence:**
  refresh through the managed installer, choose receipt-aware Complete
  uninstall, then run the direct PKG. Its preinstall refuses standard managed
  evidence across `/Users` and eligible local Directory Service homes before
  payload placement; clean/native upgrades and PKG-to-managed remain supported.

### Fixed
- **Linux battery selection and macOS fallback parsing are stricter.** Linux
  accepts well-formed `*_now`/`*_avg` readings, signed/zero current and power,
  rejects explicit Device/absent/malformed supplies, and selects
  deterministically. macOS accepts only a recognizable `InternalBattery`
  record. The historical Raspberry Pi "30%" source remains unverified pending
  physical sysfs evidence.
- **Windows release packaging now accepts the verified cargo-dist executable
  created by the official installer's normal hard-linked alias.** The v4.3.0
  tag stopped safely before creating a GitHub Release because a new path guard
  mistook that NTFS hard link for a symbolic redirect. The shared bootstrap now
  rejects actual reparse-point redirection while accepting the regular file, and
  ordinary pull-request/main CI executes that exact Windows bootstrap before a
  release tag can be qualified.

### Security
- **Crate and installer publication now use the completed v4.3 custody chain.**
  Accepted `main` pushes publish crates only through short-lived trusted OIDC
  after exact CI/package proof. GitHub Releases stay private through the exact
  24-base → 30-Windows → validated → 34-asset native-Apple chain; only the
  finalizer can publish, and post-public updater/Linux/macOS smokes remain
  mandatory. Normal releases require no approval click or long-lived crates
  token.

## [4.3.0] - 2026-08-24

### Added
- **Thermal reporting (`CPU TEMP` / `GPU TEMP` rows).** Linux reads CPU
  package/SoC temperature from hwmon devices (coretemp `Package id`,
  k10temp/zenpower `Tctl`/`Tdie`, ARM SBC `cpu_thermal`/`soc_thermal`) with a
  cpu/soc-labeled thermal-zone fallback, and GPU temperature from
  amdgpu/nouveau/nvidia hwmon devices. The pure-sysfs scan runs in both modes,
  rejects faulted, malformed, non-finite, and implausible channels, and chooses
  the hottest valid sensor deterministically within the preferred class.
  Windows reports only discrete NVIDIA GPU temperature via `nvidia-smi` when
  an NVIDIA adapter was detected, using the timeout budget for the active
  collection mode; Windows CPU temperature intentionally remains unavailable
  because an ACPI thermal-zone instance cannot be trusted to identify the CPU.
  macOS intentionally reports no thermal data this release (SMC access requires
  unsafe IOKit or sudo). JSON gains additive schema-v1 keys
  `cpu.temperature_c` / `cpu.gpu_temperature_c` (null when no trusted sensor
  answered); saved Markdown mirrors the CPU-section rows.
- **Explicit `-f/--full` flag** as the symmetric counterpart to `--fast`.
  Full collection remains the default; the flag conflicts with `--fast`.

### Changed
- **Windows full-mode report is materially faster on the benchmark machine.**
  Seven alternating Alienware m16 R2 runs per version produced
  baseline/candidate medians of 5146.9 ms and 2120.2 ms: about 3026.6 ms
  (58.8%) less elapsed time, a 2.43× runtime ratio.
  The BitLocker security-namespace probe now starts concurrently with the main
  WMI batch under a dedicated 2-second, launch-relative deadline instead of
  serially consuming the shared timeout. Duplicate WMI/process lookups and
  unnecessary registry subprocesses are also consolidated. Eleven alternating
  fast-mode runs per version produced medians of 257.3 ms and 260.4 ms; the
  measured 1.2% difference is background-level, so this release makes no
  fast-mode performance-gain claim.
- **Managed-to-PKG switching is now an explicit, receipt-aware sequence.** A
  managed user updates or reinstalls v4.3, chooses Complete uninstall, and then
  runs the PKG. On Unix, Complete validates an exact cargo-dist provider, app,
  and install prefix before changing profiles, then removes the running binary
  and receipt as one fail-closed transaction. Raw Cargo remains binary-only;
  malformed, foreign, linked, or concurrently changed receipt evidence is
  preserved.

### Fixed
- **Linux system-battery selection is hardened against phantom supplies.**
  Selection rejects explicit `scope=Device` and `present=0` evidence, requires
  a well-formed live `*_now` or `*_avg` measurement (including valid signed
  current/power readings), cross-validates capacity when a compatible energy
  or charge pair is available, and uses deterministic BAT*-first ordering. A
  missing status renders a bare percentage instead of fabricating
  "(Unknown)". These rules address plausible misattribution paths, but the
  source of the historical Raspberry Pi "30%" reading is not yet proven and
  still requires physical sysfs diagnostics.
- **macOS `pmset` battery parsing requires an `-InternalBattery-N` record**, so
  a stray percentage elsewhere in `pmset -g batt` output cannot be
  misattributed to the system battery.

### Security
- **Privileged supplemental release workflows now bind every build to one
  trusted stable release commit.** Automatic Windows and macOS packaging runs
  require a successful same-repository tag push, resolve lightweight and
  annotated tags to a commit, and require the GitHub Release target and
  upstream workflow SHA to match before checkout, Apple credential use, or
  release writes. Manual tagged recovery uses the same binding; executable
  fixtures exercise the checked-in resolver blocks against fork, event, tag,
  API-failure, and SHA-mismatch cases.
- **A stable GitHub Release remains private until Windows installer acceptance
  proves the exact candidate bytes.** The release host creates a fixed 24-asset
  draft, the isolated Windows publisher raises it to 30, and the Windows matrix
  consumes one immutable snapshot that binds every Release asset ID, size, and
  digest to the exact Windows builder artifact. Only the isolated macOS
  finalizer can add the four Apple assets and publish, and only after it
  revalidates the successful Windows validation run, attempt, proof artifact,
  current protected `main`, tag, CI, and all 30 accepted bytes. The real public
  updater matrix runs only after publication.
- **Crates.io publication uses automatic protected-environment OIDC instead of
  exposing a reusable token to a build runner.** Every same-repository `main`
  push starts the publication workflow, whose registry-uncredentialed validator waits
  for that exact commit's successful CI run before continuing.
  Locked/default-verifying package checks run with read-only GitHub authorization
  and no registry credential; a fresh runner rejects unsafe source, config, and
  archive shapes, deterministically matches the candidate crate, and mints a
  short-lived token only for the absolute `cargo publish --no-verify` command.
  Post-publication adjudication, after that token is removed, requires the
  crates.io checksum and trusted-publisher provenance for the exact repository,
  run, and source SHA. An already-published matching version exits successfully.
- **Apple release credentials live behind the `apple-signing` environment and
  fresh no-checkout runners.** Native Apple Silicon and Intel preflights prove
  both Developer ID identities plus read-only notary authentication. Release
  signing jobs receive only fixed data artifacts, never a source checkout or
  repository script while credentials are present.
- **Windows release builds use one pinned official Inno Setup toolchain.** CI
  and the installer builder share `install-pinned-inno-setup.ps1`, which fetches
  JRSoftware 6.7.3 and requires its exact size/SHA-256, GitHub attestation,
  valid Pyrsys B.V. Authenticode signature, ProductVersion, absolute ISCC path,
  and installed compiler version. Chocolatey is no longer a trusted installer
  source.
- **Atomic Unix shell-profile updates preserve an existing file's privacy
  mode.** A profile intentionally restricted to its owner is copied to a
  same-mode temporary file before any content is written, so replacement can
  no longer widen a private profile to the process's ordinary create mode.
- **Privileged Windows package launches no longer trust the current directory
  or `PATH`.** The updater, managed PowerShell takeover, Inno MSI bridge, and
  hosted transition fixtures resolve the OS-owned absolute
  `System32\msiexec.exe` and pin its working directory to `System32`. The UAC
  worker and Inno installers/uninstallers likewise run from their validated
  executable parent or private staging directory. Existing Global elevation
  and Corporate user-scope behavior remains intact; regression tests plant
  hostile executable names and caller directories and verify the actual
  process boundaries.
- **The direct macOS PKG now refuses managed ownership before payload
  installation and never mutates user homes as root.** Native Intel and Apple
  Silicon runs proved that Apple Installer can retain a new payload after a
  failing `postinstall`, so even exact descriptor-bound restoration of the old
  managed state could not make the overall operation atomic. The PKG now ships
  only a non-mutating `preinstall`, rejects standard-path managed binary or
  receipt evidence (`~/.cargo/bin/tr300` or
  `~/.config/tr300/tr300-receipt.json`) in every `/Users` home plus every
  eligible local Directory Service home (including broken links), and contains
  no migration probe, rollback helper, or `postinstall`. Clean/native upgrades
  remain supported, as does exact PKG-to-managed takeover.

## [4.2.2] - 2026-07-18

### Fixed
- **Native Mac takeover now rejects conflicting managed ownership before the
  PKG payload is installed.** v4.2.1 correctly failed a malformed managed
  receipt, but its strict probe ran from `postinstall`, after Installer had
  already copied `/usr/local/bin/tr300`; hosted Intel and Apple Silicon jobs
  proved that a failed package script is not sufficient evidence of payload
  rollback. The PKG now embeds the exact signed universal binary as a
  `preinstall` dry-run probe. Ambiguous state fails before payload mutation,
  while the existing postinstall transaction performs actual convergence only
  after that proof. Failure assertions name any changed binary, receipt,
  payload, or package registration. (task #pkg42)
- **Windows transition validation uses distinct current and legacy asset
  contracts.** The v4.2 managed channel adds the internal
  `tr300-dist-installer.ps1`, but an older update baseline cannot be required to
  contain a future-only asset. Current releases still require every v4.2
  Windows family; prior-version selection requires the complete historical
  family it could actually publish. (task #mic1)
- **Generated PKG lifecycle scripts are linted as executable scripts before
  tagging.** Their quoted builder heredocs no longer hide shell diagnostics;
  the trap-only rollback callback carries a narrowly scoped SC2317/SC2329
  annotation because supported ShellCheck versions classify that same indirect
  invocation differently, while the rollback fixture still executes it.
  (tasks #mic1, #pkg42)

## [4.2.1] - 2026-07-18

### Fixed
- **Managed wrapper rendering is now proven before tagging and validates both
  URLs in the form each wrapper actually uses.** v4.2.0 passed exact-
  SHA CI, published to crates.io, and built all six release targets; both Apple
  archives were signed and notarized. The cargo-dist host then failed closed
  before creating a GitHub Release because its assertions expected fully
  expanded URLs even though each wrapper stores a pinned tag/base separately
  from the asset suffix; the shell assertion failed first. v4.2.1 renders both wrappers
  during branch CI, rejects remaining placeholders, and checks the immutable
  pinned tag, tag-bearing base, and exact internal asset reference independently. The
  v4.2.0 tag, crate, and failed release remain immutable. (task #mic1)

## [4.2.0] - 2026-07-18

### Changed
- **Managed CLI installers are now the recommended cross-platform entrypoint.**
  Stable public `tr300-installer.ps1` / `.sh` wrappers are rendered with one
  immutable release tag and delegate cargo-dist's checksum/atomic-copy/PATH/
  receipt transaction to stable internal `tr300-dist-installer.*` assets.
  Windows fresh IRM installs verify the new PowerShell binary/receipt and then
  retire exact MSI/Inno products through their real uninstallers; macOS shell
  installs require exact PKG receipt/file/signature evidence before removing
  the system package, and the PKG postinstall performs the reverse allowlisted
  Cargo-path/receipt cleanup. CLI updates remain latest-only and preserve the
  proven channel; fresh wrappers support explicit same-version/downgrade
  intent. Raw `cargo install` remains advanced/unmanaged because Cargo has no
  post-install hook. Both wrappers snapshot the prior managed/Cargo binary and
  receipt and restore it when native convergence is cancelled or fails, so a
  failed fresh takeover does not strand its newly written managed copy beside
  the preserved native owner. Once a real native uninstall or Mac receipt
  retirement commits and has no supported inverse, recovery instead retains
  the already-verified managed owner—never zero copies—and reports the partial
  native state. Hosted Windows and native ARM/Intel Mac
  transitions plus a published Linux wrapper smoke are release gates. (task
  #mic1)
- **Fresh native cleanup is now mandatory and transactional.** v4.2+ MSI, EXE,
  and PKG packages invoke the bounded cleanup helper with `--strict` and no
  task/checkbox opt-out. A present cargo-dist receipt is validated before its
  binary moves; the exact pair is quarantined and restored if cleanup cannot
  commit. WiX uses a checked transaction; Inno extracts the candidate for a
  strict non-mutating `PrepareToInstall` ownership preflight before any native
  change and reconfirms at `ssPostInstall`; PKG postinstall snapshots/restores
  the managed pair inside Apple's package transaction. Package-level malformed-
  receipt gates require the prior bytes/receipt to remain exact and no native
  registration or payload to survive a rejected takeover. Legacy helper calls
  without `--strict` retain the historical v3.17 advisory contract. (task #mic1)
- **macOS fresh installs and current self-updates now open the universal PKG
  directly.** The stable, versionless public artifact is
  `tr300-universal-apple-darwin.pkg`; an update resolves GitHub latest once,
  pins that exact tag, verifies the PKG sidecar, Developer ID Installer Team ID,
  stapled notarization ticket, and Gatekeeper install policy, then opens the
  package with Apple Installer and verifies the receipt/on-disk version before
  reporting success. The durable `com.qubetx.tr300.pkg` receipt and legacy
  `macos-dmg-pkg` channel ID remain unchanged; successful new transactions use
  the precise `mac_pkg` strategy. (task #pkg42)
- **The DMG is now a compatibility bridge, not the primary Mac installer.**
  Immutable v4.1.x clients require the exact-tag DMG filename, so each release
  temporarily retains a signed/notarized/stapled DMG containing the byte-exact
  direct PKG. Public documentation links only to the PKG. Releases therefore
  contain 34 assets (including the two internal managed-installer transactions)
  while this old-updater guarantee is supported. Native Intel
  and Apple Silicon gates validate the direct package and replay a real v4.1.3
  update through the bridge before release closure. (task #pkg42)

### Fixed
- **Cross-edition Windows native installs no longer leave an orphaned product
  registration.** MSI UpgradeCode, Inno AppId/ARP, and exact opposite-scope
  binary checks stop before mutation when the other Global/Corporate scope is
  still present, explain the exact recovery path, and preserve its bytes and
  registration. Both MSI and Inno also run a non-mutating strict managed-
  ownership preflight before removing a same-edition native format. The
  recommended managed PowerShell installer can perform the authorized UAC
  takeover when a direct package transaction cannot. Same-edition MSI/EXE
  format switches remain automatic. (task #mic1)
- **Hosted macOS updater probes are authenticated and diagnosable.** Native Mac
  jobs reuse their read-only Actions token for release discovery and log the
  captured one-object updater result and exit status to stderr before asserting
  success, so Bash `errexit` cannot hide the recovery evidence.

## [4.1.3] - 2026-07-18

### Fixed
- **Global Windows updates preserve the updater process before native installer
  replacement.** Hosted v4.1.2 validation proved that Windows Installer Restart
  Manager and Inno Setup could terminate an older Global updater with
  `STATUS_CONTROL_C_EXIT` (`0xC000013A`) after it downloaded, verified, and
  launched the exact matching installer, leaving no final JSON result. Global
  MSI and Global EXE updates now request one UAC elevation through native
  `ShellExecuteExW`, restrict the hidden worker to the detected format and exact
  numeric release, rename the locked Program Files image to a private sibling,
  install and verify at the original path, restore the prior image on failure,
  and let the verified replacement remove the backup after both old processes
  exit. User-scoped channels retain their existing no-UAC transaction.
- **Windows release validation distinguishes immutable legacy termination from
  safe current behavior.** Only the exact native-installer status, zero stdout,
  and same-channel launch diagnostic permit the harness to wait for the already
  launched transaction and, if needed, retry the exact tagged candidate. It
  then requires one target registration/copy, current-version no-op JSON, and a
  same-version Global worker repair with backup cleanup. Other failures still
  fail closed. v4.1.2 remains immutable; v4.1.3 is the fix-forward. (task #rsh)

## [4.1.2] - 2026-07-18

### Fixed
- **macOS package ownership uses supported current APIs.** macOS 15 no longer
  accepts the historical `pkgutil --verify` command, so v4.1.1 built, signed,
  notarized, and installed its universal package but failed both native
  validators before publication. PKG update-origin detection now combines the
  exact receipt ID/version/root scope/payload/per-file ownership with strict
  Developer ID verification of the installed `com.qubetx.tr300` binary and
  Team ID. It also accepts macOS 15's empty receipt `location:` as the root
  location. The workflow performs the same signature checks before exercising
  updater selection. v4.1.1 remains immutable; v4.1.2 is the fix-forward.
- **Windows fresh-format takeover no longer crosses an unstable installer ABI.**
  Hosted Inno Setup proved that direct `MsiEnumRelatedProductsW` calls from
  Pascal Script could access-violate Setup with or without a `var` output
  buffer. The shared takeover code now uses Inno's supported registry APIs and
  requires exact scope, edition display name, publisher, `WindowsInstaller=1`,
  and GUID product-code evidence before a bounded synchronous uninstall. Any
  ambiguity or removal error stops before new files are written. In the reverse
  direction, each MSI uses the exact Inno AppId registration's full
  `UninstallString`; Windows Installer Type 34 cannot safely launch the prior
  relative `unins000.exe` assumption.
- **PowerShell installer validation uses a compatible host.** The cargo-dist
  script runs in the current `pwsh` process instead of launching legacy Windows
  PowerShell with PowerShell 7's inherited module path. Runtime updates prefer
  `pwsh` and retain Windows PowerShell as a same-channel fallback.
- **Hosted Windows validation exercises real version transitions.** Each
  recognized channel installs the most recent lower complete stable release,
  attempts the same-channel update, and accepts only verified success or a
  safe exit-2 recovery followed by an exact fresh same-channel install. It then
  verifies a current-version no-op and clean uninstall. The older portable case
  proves recovery without mutation; freshly compiled MSI/EXE sources are also
  tested bidirectionally before any tag.
- **Windows user-scoped updates hand off the live executable transactionally.**
  Cargo, PowerShell, Corporate MSI, and Corporate EXE updates rename the
  executing image to a private sibling, run and verify the preserved channel at
  the original path, then spawn the new binary to remove the backup after the
  updater exits. Strategy failure restores the old image before exit 2. GitHub
  API checks also reuse an existing `GITHUB_TOKEN`/`GH_TOKEN` without logging it,
  avoiding shared-runner rate-limit false failures.

## [4.1.1] - 2026-07-18

### Fixed
- **Universal Mac packaging now survives checkout and Xcode 16.4.** The hosted
  PKG-in-DMG job checks out the immutable release tag before downloading the
  signed architecture archives, so checkout cannot clean those inputs from the
  workspace. Universal-architecture verification now uses Xcode 16.4's
  required `lipo <file> -verify_arch ...` operand order in both the builder and
  post-install validation. v4.1.0 remains immutable: its signed per-architecture
  archives are valid, but its supplemental DMG workflow failed before building
  the DMG; v4.1.1 is the fix-forward complete installer release.
- **Chained Windows installer validation retains exact release identity.** A
  second-hop `workflow_run` executes from `main` rather than retaining the
  original release tag. Validation now resolves exactly one immutable release
  from the successful packaging run's exact source SHA and fails closed on
  missing or ambiguous matches instead of silently skipping every channel job.

## [4.1.0] - 2026-07-18

### Added
- **Native universal macOS installer distribution.** Releases now add the
  versionless `tr300-universal-apple-darwin.dmg` and SHA-256 sidecar after
  combining the signed ARM64 and Intel binaries. The DMG contains a separately
  Developer ID Installer-signed `tr300.pkg` with identifier
  `com.qubetx.tr300.pkg`, installs `/usr/local/bin/tr300`, and is notarized,
  stapled, mounted, Gatekeeper-checked, installed, and exercised on native
  Apple Silicon and Intel GitHub runners before publication. A physical Mac is
  optional visual evidence, not a release dependency.
- **Windows hybrid-core reporting.** The native
  `GetLogicalProcessorInformationEx(RelationProcessorCore)` path now reports
  physical performance/efficiency topology such as `6P + 10E` in fast and full
  reports without WMI or PowerShell.

### Changed
- **Self-update preserves the recognized installation channel.** MSI and Inno
  Global/Corporate, Cargo, cargo-dist PowerShell/shell, and macOS DMG/PKG
  installs select only their own update family. Unknown, conflicting, and
  portable origins do not mutate the system and receive recovery links.
  Cargo is pinned to the resolved version with `--version --force --locked`;
  downloaded assets use the immutable resolved tag internally while public
  filenames, release-note links, and install commands remain versionless
  `latest` URLs.
- **Installer intent is explicit and recoverable.** Windows installers write
  separate Global/Corporate origin markers while preserving the legacy value,
  and recover a missing marker only from one unambiguous registered product.
  Explicit MSI/Inno channel switches remove the same-edition competing product
  before writing shared files. MSI major upgrades intentionally accept older
  and same-version packages too, so a fresh launch always replaces the existing
  same-channel product instead of blocking the user's latest explicit choice.
  Cargo-dist receipts preserve the same install prefix for script updates; when
  Cargo and cargo-dist share one bin directory, the newer metadata timestamp
  represents the last explicit install intent and tied/conflicting evidence
  remains unknown. The macOS PKG receipt selects the DMG channel only when its
  identifier/version/scope, payload path, per-file owner, running path, and
  `pkgutil --verify` result all agree; stale receipt presence fails closed.
- **Update JSON remains one stdout object.** It adds `install_channel`,
  `recovery_url`, and `requires_user_action` without removing existing fields
  or Windows `install_origin`. Progress and child output cannot contaminate
  JSON stdout. Failures leave the previous install in place, return exit 2,
  and expose both `exact_installer_url` for the matching immutable asset (when
  known) and the versionless latest release recovery page.
- **Release CI covers both Apple architectures and both Linux architectures.**
  Native Apple Silicon/Intel and AMD64/ARM64 Linux test/build jobs are blocking;
  workflow and shell validation are also first-class CI gates.
- **Repository development now uses `main` as the actual GitHub default
  branch.** GitHub's atomic branch rename preserved the existing history while
  the CI and crates-publishing filters, release skills, agent guidance, project
  status, testing ledger, and handoff were aligned to `main`. Version tags,
  crates.io packages, notarized macOS artifacts, Windows installers, and the
  production homepage are unchanged.
- **Branch CI now uses `actions/checkout@v6`.** The CI and crates-publishing
  workflows now run checkout on its supported Node 24 runtime, matching the
  already-proven release and supplemental Windows workflows and removing the
  hosted Node 20 deprecation annotation.
- **The architecture decision ledger is reconciled through the v4.0.1 and
  `main` migration sessions.** The canonical ADR now includes a status/coverage
  index; the one-Rust-product, fast/full-budget, output/locale/privacy, and
  Windows one-install decisions; and an exhaustive default-branch/checkout-v6
  record with context, workflow topology, immutable distribution boundaries,
  rejected alternatives, consequences, evidence, and revalidation triggers.

### Fixed
- **Windows installer restart and legacy-origin handling are safer.** MSI exit
  1641 and 3010 and Inno's explicit restart exit code are never reported as a
  verified success; scoped markers avoid a coexisting edition's stale legacy
  marker, and update verification still requires the installed binary to report
  the resolved version.

### Internal
- CI compiles both WiX and both Inno sources before tagging and installs a
  synthetic newer MSI before the release-candidate MSI for both editions to
  prove explicit downgrade replacement. A separate
  post-release Windows workflow uses disposable jobs for all four first-class
  installers, PowerShell, Cargo, and portable mode; it checks channel JSON,
  duplicate copies/registrations, same-edition format replacement, report
  smokes, failure recovery, and uninstall cleanup.
- The Apple G2 Developer ID Installer identity is independently preflighted on
  native Apple Silicon and Intel by importing the encrypted PKCS#12 into an
  ephemeral keychain and signing/verifying a disposable package before release
  packaging can run.

## [4.0.1] - 2026-07-15

### Fixed
- **Hosted macOS signing now makes the ephemeral keychain discoverable to
  `codesign`.** The first v4.0.0 tag correctly failed closed before artifact
  upload because clean GitHub macOS runners could enumerate the imported
  Developer ID identity but could not resolve its certificate fingerprint
  outside the user keychain search list. The release script now adds only its
  private keychain for the signing operation, restores the runner's original
  search list immediately and from the cleanup trap, and verifies the embedded
  leaf-certificate fingerprint in addition to authority, Team ID, identifier,
  hardened runtime, timestamp, checksum, and Apple notarization acceptance.

### Internal
- v4.0.0 remains the immutable historical failed binary-release tag and the
  published crates.io source package. No GitHub Release assets were hosted from
  its failed workflow. v4.0.1 is the required patch-version fix-forward.

## [4.0.0] - 2026-07-14

### Added
- **Explicit report persistence.** Normal `tr300`/`report` runs are now
  read-only. Markdown is written only when requested with `-r`, `--report`,
  `-s`, or `--save`. The existing collision-safe, symlink-resistant writer and
  Downloads/cwd fallback remain unchanged for those manual invocations.
- **More precise additive schema-v1 context.** JSON now includes
  `collection_mode`; OS build/codename; physical and logical CPU counts;
  frequency provenance; raw Unix load averages alongside normalized capacity;
  root mount/filesystem; disk available bytes and value definitions; memory
  available bytes, swap, and value definitions; display/boot details; and exact
  uptime seconds. Existing keys and `schema_version: 1` remain intact.
- **macOS full-mode facts.** One structured `system_profiler -json` snapshot now
  supplies model, GPU, current logical/native display resolution, battery
  health/capacity/cycles, actual Normal/Safe/Recovery boot state, and positive
  virtualization evidence. FileVault status, OS build, current codenames,
  terminal host, and Apple Silicon performance/efficiency topology are also
  surfaced when available.
- **Enforced macOS release trust.** Both Apple cargo-dist archives are signed
  with a Developer ID Application certificate, hardened runtime, and a trusted
  timestamp, then submitted to Apple Notary Service before upload. A missing
  credential, signing error, or non-`Accepted` response fails the release job;
  no unsigned fallback can reach the GitHub Release.

### Changed
- **This release is v4.0.0 for Rust-library SemVer honesty.** The CLI,
  existing JSON keys, and schema version remain compatible, but the public
  `SystemInfo`, `Config`, and collector records gained fields and a small number
  of public collector helpers changed signature. Code that constructs those
  records directly or exhaustively matches them must be updated. Changed public
  data records and extensible enums are now `#[non_exhaustive]` so later
  additive information or action variants do not require another major release.
- **Endpoint-policy update failures now stop safely.** If antivirus, Group
  Policy, or filesystem policy appears to block installer staging, writes, or
  launch, the updater records a `blocked` attempt, stops trying additional
  write-heavy strategies, retains the current installation, prints official
  manual-download guidance (including stable URL fields in JSON), and exits 2.
  It never falls back to an unsafe direct binary overwrite or claims success
  without re-running `tr300 --version`.
- **Report JSON is built as a typed `serde_json::Value`.** `serde_json` now owns
  escaping, punctuation, optional values, and non-finite-number handling instead
  of a hand-assembled format string, while preserving schema v1.
- **Optional subprocesses are bounded end to end.** stdout and stderr are drained
  concurrently, output is capped at 8 MiB, Unix process groups are terminated on
  timeout, and Windows probes use a best-effort Job Object so verbose or hung
  tools cannot deadlock the report.
- **Disk and memory numbers now name their semantics.** Root-volume selection no
  longer sums overlapping or unrelated filesystems. Disk used bytes mean
  allocated blocks while available bytes mean capacity available to the caller.
  macOS RAM uses Activity Monitor-compatible active + wired + compressed pages,
  with availability derived as the exact complement.
- **Updater downloads use private randomized staging directories** with bounded
  response sizes, explicit cleanup, cleanup diagnostics, and post-install
  verification. Checksum language correctly describes corruption/mismatch
  detection rather than independent authenticity.

### Fixed
- **macOS no longer reports zero available RAM while showing partial use.** The
  prior sysinfo compressor accounting could produce contradictory values; used
  and available now share one explicit definition and sum to total memory.
- **Rosetta reports the host and process architecture honestly.** Full mode asks
  the native arm64 `system_profiler` slice for model/display/battery facts and
  labels the process `arm64 host / x86_64 (Rosetta 2)`. The translated 2.4 GHz
  compatibility value is omitted instead of being presented as hardware data.
- **macOS boot, battery, display, terminal, and login values are normalized.** An
  Apple Silicon CPU is no longer mislabeled as a boot mode; offline displays and
  duplicate GPUs are removed; raw `pmset` device prefixes are not shown; Codex,
  Terminal, iTerm2, VS Code, Warp, WezTerm, and Ghostty hosts are recognized; and
  `last` weekdays cannot be mistaken for remote addresses.
- **Optional absence no longer becomes a false claim.** Missing virtualization
  evidence stays unknown rather than `Bare Metal`; Windows no longer fabricates
  1m/5m/15m load averages from one instantaneous sample; unknown physical cores
  remain unknown; and sub-minute uptime retains seconds.

### Security
- Ordinary report execution no longer touches a report file. Manual creation
  uses `create_new`, collision suffixes, and a symlink-resistant flow so an
  existing path is never overwritten or followed.
- The exact Developer ID-signed executable bytes accepted by Apple are repacked
  into each hosted Mac archive; the archive sidecar and cargo-dist manifest are
  regenerated from those bytes before upload. The ephemeral keychain identity
  is selected by certificate fingerprint and checked for the expected
  authority, Team ID, identifier, hardened runtime, and timestamp. The
  standalone CLI has no staplable `.app`/`.pkg` container, so acceptance is
  verified through Apple's online notarization record plus the code signature.
- Structured macOS parsing deliberately excludes serial numbers, hardware UUIDs,
  and other unique device identifiers; native and Rosetta privacy assertions
  verify those keys never enter report JSON.
- `Cargo.lock` now resolves `crossbeam-epoch` 0.9.20, clearing
  RUSTSEC-2026-0204; the full `cargo audit` gate passes.

### Internal
- macOS test/build/speed jobs and RustSec audit are blocking CI gates again; the
  obsolete macOS `continue-on-error` exceptions have been removed.
- Local macOS validation covers the complete native Apple Silicon and Rosetta
  test suites, release builds, full/fast table and JSON parity, ASCII fallback,
  manual-save/no-write behavior, privacy, updater behavior, zsh profile edits,
  and a real cargo-dist Developer ID/notary/repack round-trip on a MacBook Pro M2
  running macOS 26.3.1 (build 25D2128).
- Windows source continues to pass MSVC cross-check/clippy. By explicit
  maintainer decision, live checks on the personal Alienware, AMD64 Linux laptop,
  and Raspberry Pi 4 are post-release evidence for forward patches rather than
  v4.0.0 blockers. Managed-work antivirus behavior is tracked separately from
  personal Windows field-accuracy validation.

## [3.17.0] - 2026-06-08

Cross-method install cleanup — consolidate to a single tr300 install (one version,
one edition). Mirrors ND-300's `nd300 migrate-cleanup` (same flags, same JSON
contract, same safety guarantees). Windows-only behavior; macOS/Linux already
overwrite the single `~/.cargo/bin` copy and are unaffected.

### Added
- **Hidden `tr300 migrate-cleanup` subcommand** (`src/migrate.rs`; a
  `#[value(hide = true)]` `Action::MigrateCleanup` variant + hidden option flags in
  `src/cli.rs`). Detects and removes duplicate installs left by a *different* install
  method:
  - The shadowing older `cargo install` / cargo-dist copy in `~\.cargo\bin` (which
    usually wins on PATH), and the *other* Windows edition (Global perMachine
    `C:\Program Files\tr300\bin` ↔ Corporate perUser `%LocalAppData%\Programs\tr300\bin`).
  - **Flags:** `--cargo-copy`, `--other-edition`, `--quiet`, `--dry-run`, `--json`,
    `--user-profile <path>`, `--cargo-home <path>`. With no target flag, defaults to
    `--cargo-copy` only.
  - **Hard safety guarantees (unit-tested):** only ever deletes `tr300.exe` (allowlist);
    never `cargo.exe`/`rustup.exe`/non-allowlisted files; never touches the `.cargo\bin`
    PATH entry (it never edits PATH); never touches `~/Downloads`; never deletes the
    running install (`same_path` guard); never escalates privileges (a target needing
    admin we lack is reported `needs admin: <path>` and **continues** — exit 0).
  - **Exit 0 on partial/empty/needs-admin** — consolidation is advisory and must never
    fail an installer. Only a true internal error is nonzero. Reuses `update.rs`'s
    `detect_install_origin`/`InstallOrigin` (now `pub(crate)`) to identify the running
    edition.
- **Installer consolidation UX on all four Windows installers; both options default ON,
  so a SILENT install (the self-updater) consolidates too:**
  - **WiX** (`wix/main.wxs` Global, `wix-corporate/corporate.wxs` Corporate):
    `CLEANCARGO`/`CLEANOTHEREDITION` properties (default `1`, `Secure='yes'`) + a
    `ConsolidateDlg` dialog (two pre-checked checkboxes between WelcomeDlg and
    CustomizeDlg) + two **deferred, `Impersonate='yes'`, `Return='ignore'`** custom
    actions (`FileKey='exe0'` + `ExeCommand`, so no `WixUtilExtension` is needed)
    conditioned `NOT Installed AND CLEAN…="1"`. `Impersonate='yes'` makes the perMachine
    MSI resolve the invoking user's `.cargo`/`%LocalAppData%`.
  - **Inno** (`inno/global.iss`, `inno/corporate.iss`): two default-checked `[Tasks]`
    + a `[Run]` postinstall calling `tr300 migrate-cleanup --quiet <flag>` (fires under
    `/SILENT`), plus `AppMutex` + `CloseApplications`. The Global EXE does **not** pass
    `--user-profile` (Inno has no reliable pre-elevation user-profile constant);
    `migrate-cleanup` falls back to the process env (`CARGO_HOME`, then
    `%USERPROFILE%`/`%LocalAppData%`) — correct for an admin self-elevating, fail-safe
    otherwise.

### Changed
- `update.rs`: `InstallOrigin` and `detect_install_origin()` are now `pub(crate)` so the
  new `migrate` module can reuse the marker/path edition detection.

## [3.16.0] - 2026-06-03

> **Stability & cross-platform hardening pass.** A fresh three-agent audit of
> the whole tree (core data flow, platform collectors, install/update/CI),
> shipped as seven reviewed, CI-green pull requests, surfaced and fixed a set of
> correctness, robustness, and packaging issues across all six deployment
> targets (Windows / macOS / Linux × ARM + x86_64) — plus a focused self-update
> reliability review. Two audit findings were verified as non-issues after code
> review (the macOS host-vs-process architecture case is physically
> unreachable; the macOS battery-wording case was mis-framed); both are recorded
> in `MASTER_PLAN.md`.

### Added
- **Windows now shows the machine `MODEL` row** (e.g. "Alienware m16 R2"),
  matching the macOS and Linux reports. The manufacturer + model come from the
  existing WMI batch (previously fetched only for virtualization detection and
  then discarded), composed with de-duplication and placeholder-OEM filtering.
  (D2)

### Changed
- **`session.last_login` is now JSON `null` (and the LAST LOGIN row is omitted)
  when login tracking is genuinely unavailable**, instead of the literal string
  `"Login tracking unavailable"`. Consumers can now distinguish a real failure
  from an absent value; `"Never logged in"` remains a genuine reported value.
  (C2)
- **Markdown auto-save now reports the concrete failure cause.** A failed save
  surfaces the underlying OS error (permissions, full disk, missing directory)
  on stderr instead of a generic "Could not save" warning, and notes when no
  Downloads folder was found and the report was written to the current
  directory instead. (C3)

### Fixed
- **JSON output can never emit invalid `NaN`/`Infinity` tokens.** `frequency_ghz`,
  `disk.percent`, `memory.percent`, and the load averages now serialize as
  `null` if a non-finite `f64` ever reaches them, so the document always parses.
  (C1)
- **`build.rs` no longer fails the build on a read-only source tree.** The
  generated man page is written authoritatively to `OUT_DIR`; the mirror copy
  into the project-root `man/` directory is now best-effort, so `cargo install
  tr300` from a locked-down registry cache (or any read-only/sandboxed source
  checkout) builds instead of panicking, and a normal build no longer dirties
  the working tree. (B1)
- **Linux load average no longer fabricates `0%` on a parse failure.** A
  malformed `/proc/loadavg` now falls through to the libc `getloadavg` fallback
  rather than reporting `0.0` (indistinguishable from a genuinely idle machine);
  only a total failure of both sources reports the rows as unavailable. (D7)
- **macOS shows the correct version codename on current releases.** The codename
  map now includes macOS 26 "Tahoe" (and any future major renders a generic
  `macOS <n>` label instead of nothing), and the 10.x era is keyed off the minor
  version. Previously the map stopped at macOS 15 (Sequoia), so current Macs
  showed no codename at all. (A1)
- **ARM Linux now reports CPU frequency instead of `0.00 GHz`.** On ARM SoCs that
  expose no CPUID leaf 16h and report 0 MHz through sysinfo, the frequency now
  falls back to the kernel's rated maximum from sysfs cpufreq
  (`/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq`). (A2)
- **Windows GPU list no longer leaks software adapters on the fallback path.**
  "Microsoft Basic Render Driver" / "Hyper-V Video" are now filtered in the rare
  PowerShell-fallback branch too, matching the primary path. (D1)
- **Windows boot mode no longer guesses "Legacy BIOS".** When `bcdedit` names no
  recognizable boot loader, the `BOOT` row is omitted rather than positively (and
  possibly wrongly) reporting Legacy on a UEFI machine. (D6)
- **Windows socket count is correct on single-processor machines with older
  PowerShell.** The CPU-count fallback query is wrapped in `@(...)` so a scalar
  result still yields 1 instead of an empty, unparseable string. (D9)
- **Linux battery health is computed from matching units.** The health
  percentage now requires the full-charge and design-capacity readings to come
  from the same unit family (both µWh `energy_*` or both µAh `charge_*`), so a
  system exposing only one of each no longer produces a nonsensical figure. (D3)
- **Linux GPU detection no longer misreads an audio device as a GPU.** The PCI
  class field is matched (rather than the whole `lspci` line), so a controller
  whose name merely contains "Display" (e.g. HDMI "Display Audio") is no longer
  listed as a graphics adapter. (D5)
- **ZFS health severity ranking is more accurate.** A `SUSPENDED` pool (I/O
  halted) is now ranked as the most severe state, and an unrecognized state no
  longer masquerades as `DEGRADED` when choosing the worst-of pool health. (D8)
- **`tr300 install` preserves a symlinked shell profile.** When `~/.bashrc` /
  `~/.zshrc` is a symlink into a dotfiles repo, the atomic write now resolves to
  and updates the real backing file, keeping the symlink — instead of replacing
  the link with a regular file. (E3)
- **Self-update no longer leaves installer files in `%TEMP%`.** On Windows, the
  downloaded MSI/EXE is removed after the install finishes (success or failure),
  always *after* the SHA256 and post-install version checks. (G1)
- **Self-update via `cargo install` now confirms the new version actually
  landed.** `cargo install tr300 --force` reports success even when crates.io
  still serves the previous version (publish lag, or a failed publish), which
  previously made `tr300 update` claim "Updated to vX" while the binary was
  unchanged — and loop on the next run. The cargo path now re-checks
  `tr300 --version` and, on a mismatch, falls through to the prebuilt
  GitHub-release installer (which always carries the latest). Verification was
  previously only on the Windows MSI/EXE paths. (U1)
- **Clearer message when GitHub's API rate limit is hit during an update
  check.** An unauthenticated rate-limit (60 requests/hour per IP) now reports
  "GitHub API rate limit exceeded … wait for the limit to reset" instead of an
  opaque "Request failed". (U2)

### Internal
- **CI build/test/clippy/speed jobs run with `--locked`**, matching the
  `crates-publish` gate so CI can no longer resolve a newer transitive
  dependency than `Cargo.lock` pins and let an MSRV-incompatible bump slip
  through to a tagged release. (F1)
- Extracted the post-install version comparison into a pure, platform-
  independent `post_install_version_ok` helper with a unit test, so the
  self-update success check is verifiable on every target rather than only on
  the Windows runner. (E2)
- Corrected a stale comment claiming PowerShell 7 version selection used string
  comparison; the code correctly compares numeric `(major, minor, patch)`
  tuples (a string compare would rank `7.9.0` above `7.10.0`). (D10)
- **Added a Unicode table-width regression test** asserting every rendered line
  is exactly 51 display columns with wide (CJK), zero-width/combining, and emoji
  values — the existing integration test only covered single-column ASCII. (E1)
- **Extracted `checksum_verdict` and unit-tested the SHA256 mismatch refusal**,
  so the load-bearing self-update integrity check (previously only its parsing
  and hashing halves were tested) now has the refusal-on-mismatch pinned. (E2)

## [3.15.3] - 2026-05-23

> **Deferred-audit-findings follow-up release.** Resolves the three
> findings that the v3.15.2 cross-platform audit explicitly deferred
> (F17 alias-collision warning, F20 windows-installers.yml pre-flight,
> F22 COM init mode conflict for library consumers). All audit work
> from the May 2026 cycle is now landed.

### Fixed
- **Library consumers no longer silently degrade to the PowerShell
  fallback when their thread has initialized COM as
  `COINIT_APARTMENTTHREADED`.** Prior to this release the main `collect()`
  body called `COMLibrary::new()` (which internally calls
  `CoInitializeEx(NULL, COINIT_MULTITHREADED)`) on whatever thread
  invoked `SystemInfo::collect()`. A Tauri / Slint / winit GUI host
  that had already initialized COM as `COINIT_APARTMENTTHREADED` for
  its own UI thread would cause our call to fail with
  `RPC_E_CHANGED_MODE`, dropping all WMI-sourced fields (Windows
  edition, virtualization, GPU list, battery) to the PowerShell
  fallback path — which works but is ~10× slower. The WMI batch now
  runs inside a `with_timeout(WMI_BATCH_TIMEOUT, ...)` closure on a
  fresh worker thread (same pattern as the BitLocker, socket-count,
  network-info, and cold-boot lookups already use). The new thread
  has no prior COM init, so `MULTITHREADED` always succeeds regardless
  of the caller's COM state. The cheap main-thread probes
  (`get_gpus_fast` from the registry, `get_battery_native` via
  `GetSystemPowerStatus`) still run first so we can skip the
  corresponding WMI queries when the faster paths already worked —
  preserving the pre-F22 happy-path latency. (audit finding F22)
- **`windows-installers.yml` now refuses to build add-on installers
  for a torn upstream release.** The `workflow_run` trigger fires when
  cargo-dist's `release.yml` reports `conclusion == success`, but
  cargo-dist's host-job gate tolerates skipped matrix entries — a
  partially-failed release can still report success. A new pre-flight
  step probes the published GitHub Release for two sentinel assets
  (`dist-manifest.json`, cargo-dist's own "all phases done" signal;
  and `tr300-x86_64-pc-windows-msvc.msi`, the Global MSI our add-ons
  ship adjacent to). If either is missing, the workflow fails fast
  with an actionable message rather than spending ~5 minutes building
  installers against an incomplete release. (audit finding F20)
- **`tr300 install` warns when `report` is already defined in the
  user's shell environment.** A best-effort heuristic (read-only file
  scan, no subprocess) checks the standard rc files (`~/.bashrc`,
  `~/.bash_profile`, `~/.bash_aliases`, `~/.zshrc`, `~/.zprofile`,
  `~/.profile` on Unix; each detected `$PROFILE` on Windows) for
  `alias report=`, `function report`, `Set-Alias`, `New-Alias`
  declarations, plus probes standard `bin` directories for an
  executable named `report`. If anything is found, install prints a
  one-time stderr note showing the file:line of each conflict so the
  user knows the install is about to shadow their existing `report`.
  The install still proceeds — the user opted in, and a warning
  preserves their agency over how to resolve the conflict. (audit
  finding F17)

### Internal
- **`.claude/skills/` vendoring.** Four Anthropic-distributed agent
  skills (`brainstorming`, `critical-thinking`, `architecture`,
  `system-design`) are now bundled into the repo so every Claude Code
  agent working on TR-300 gets the same thinking toolkit regardless
  of the contributor's local plugin configuration. See
  `.claude/skills/ATTRIBUTION.md` for provenance and upstream-sync
  rules. No effect on the binary.

## [3.15.2] - 2026-05-18

> **Cross-platform audit + remediation release.** A three-agent
> read-only audit (`Explore` agents, Opus 4.7 1M context) of the
> install / update / runtime paths across macOS, Linux, and Windows
> surfaced 22 real findings — 3 critical (data-loss / security), 4
> high (reliable UX break), 9 medium (reliability / polish), 6
> low / informational. This release ships fixes for 19 of them
> across the install, update, collector, and Inno-Setup paths;
> the remaining 3 (CI hardening, COMLibrary caching, alias-
> collision warning) are filed for future PRs.

### Security
- **`tr300 update` verifies SHA256 of downloaded MSI / EXE
  installers before launching them.** Previously the update flow
  trusted only TLS to `github.com` and immediately handed the
  downloaded bytes to `msiexec /i` or ran the Inno Setup EXE.
  Corporate TLS-interception proxies with a trusted root CA,
  hostile public WiFi, captive portals, and CDN tampering could
  substitute a trojaned installer — worst case the Global EXE,
  which requests `PrivilegesRequired=admin` at launch, so one
  UAC click gave the attacker SYSTEM-equivalent code execution.
  The update flow now fetches `{url}.sha256` in a separate
  request, parses the cargo-dist `<lowercase-hex>  *<filename>`
  format (`.github/workflows/windows-installers.yml:213-220`
  writes the same form), computes SHA-256 via the `sha2` crate,
  and refuses to launch on mismatch with a clear error. (audit
  finding F3)

### Fixed
- **Atomic rc-file writes prevent data loss on partial-write
  failures.** `update_shell_profile` / `remove_from_profile` and
  the Windows `install` / `uninstall` flows previously used
  `std::fs::write`, which opens the target with `O_TRUNC` /
  `CREATE_ALWAYS` and then writes — a Ctrl-C, power loss, or AV
  quarantine between those two steps would leave the user's
  `~/.bashrc` / `~/.zshrc` / `$PROFILE` truncated or empty. All
  four sites now route through `install::atomic_write` (writes
  to a sibling `.<filename>.tr300-tmp`, fsyncs, atomic rename via
  `std::fs::rename` — atomic on POSIX, atomic on NTFS within a
  volume which the helper enforces). End result: the rc file is
  either fully replaced or completely untouched, never partial.
  First install also writes a one-time `<path>.tr300-backup`
  copy of the original profile via `install::backup_once`
  (idempotent — subsequent installs preserve the pre-TR-300
  backup). (audit finding F1)
- **Marker-block sanity check refuses to mutate a mutilated
  profile.** The `remove_delimited_block` parser opens a block
  on any line containing `# TR-300 Machine Report` and closes it
  on any line containing `# End TR-300`. If a user hand-edited
  the `# End TR-300` line out of their rc file (plausible when
  tidying shell config), the next `tr300 install` would have
  silently dropped every line from `# TR-300 Machine Report` to
  EOF. All four call sites now run a marker-balance check first
  and refuse the write on imbalance with an actionable error.
  (audit finding F2)
- **Auto-run snippet no longer spams every new shell when
  `tr300` is missing.** The injected snippet previously invoked
  `tr300 --fast` unconditionally — once the binary was moved,
  deleted, or `cargo uninstall`'d, every new interactive shell
  printed `bash: tr300: command not found` / PowerShell `The
  term 'tr300' is not recognized…` until the user found the
  snippet. The snippet now guards with `command -v tr300`
  (POSIX) / `Get-Command tr300 -ErrorAction SilentlyContinue`
  (Windows). Reinstalls overwrite the old unguarded block via
  the existing marker-based cleanup. (audit finding F4)
- **Recursion sentinel breaks nested-shell render loops.** A
  `TR300_AUTORUN_RAN` env var is set on first auto-run; nested
  shells (`bash -i -c …`, vim's `:term`, `pwsh -Command …`,
  Windows Terminal's nested PowerShell tab) inherit it and the
  guard short-circuits. Prior to this release nested invocations
  re-rendered the table once per level into CI logs and editor
  terminals. (audit finding F4)
- **Windows snippet now uses `[Environment]::UserInteractive`
  instead of `$Host.Name -eq 'ConsoleHost'`.** The prior check
  passed for `pwsh -Command "..."` invocations from CI / VS Code
  / scheduled tasks (all of which report `ConsoleHost` as their
  host name), causing the table to render into non-interactive
  log streams. `UserInteractive` is the documented check for a
  real user session. (audit finding F4)
- **`tr300 install` writes to BOTH Windows PowerShell 5.1 AND
  PowerShell 7 (`pwsh`) profiles when both shells are present.**
  The two shell flavors have different `$PROFILE` paths
  (`Documents\WindowsPowerShell\…` vs `Documents\PowerShell\…`)
  and don't cross-source each other. PowerShell 7-only users
  previously got a silent no-op install — the snippet went to a
  profile their actual shell never read. `get_powershell_profiles()`
  probes both launchers, deduplicates, and `install()` /
  `uninstall()` iterate over all discovered profiles. (audit
  finding F5)
- **`is_utf8_locale()` honors POSIX precedence symmetrically.**
  Pre-fix the function had an asymmetric skip: `LC_ALL=C` /
  `LC_ALL=POSIX` fell through to the next category, while
  `LC_ALL=de_DE.ISO-8859-1` short-circuited to `false`. The new
  implementation reads POSIX's precedence rules straight: any
  non-empty value in `LC_ALL` / `LC_CTYPE` / `LANG` wins
  outright. Users who set `LC_ALL=C, LANG=en_US.UTF-8` now
  correctly get ASCII output (they explicitly asked for the C
  locale). (audit finding F6)
- **`is_newer()` semver parser handles prereleases correctly.**
  The hand-rolled comparator used `filter_map(|s|
  s.parse::<u64>().ok())` which silently dropped non-numeric
  segments. `"3.15.2-rc.1".split('.')` produced
  `["3","15","2-rc","1"]`, the `2-rc` segment failed to parse
  and was dropped, the trailing `1` survived — leaving
  `[3, 15, 1]`, byte-identical to `"3.15.1"`. Users on
  manually-installed prereleases were stuck. A new
  `strip_prerelease_metadata` helper truncates at the first
  non-`[0-9.]` character, and the comparator now treats a
  stable release as newer than a prerelease of the same triple
  (semver §11). Build metadata (`+nightly.42`) is correctly
  ignored per semver §10. (audit finding F7)
- **`try_msi_install` / `try_exe_install` no longer claim
  success when the installer exited 0 but the on-disk binary
  didn't actually change.** After the installer returns, the
  update flow re-execs `env::current_exe() --version` and
  compares against the expected `latest`. msiexec exit code
  `3010` (REBOOT_REQUIRED) now produces a dedicated "Reboot,
  then verify with `tr300 --version`" message. (audit finding
  F8)
- **Inno Setup `EnvRemovePath` no longer strands the first PATH
  entry on uninstall.** Both `inno/global.iss` (HKLM) and
  `inno/corporate.iss` (HKCU) used `Delete(Paths, P - 1, ...)`
  to consume the leading `;` separator. When the target was the
  FIRST entry in PATH, `P` was 1 and `P - 1 = 0` —
  `Delete(s, 0, n)` is undefined behavior in Inno Setup's
  Pascal Script (treated as no-op), leaving the entry stranded.
  Both `.iss` files now branch on `P == 1` and delete from
  position 1 directly. (audit finding F9)
- **`enable_utf8_console()` on Windows restores the prior
  console code page on normal exit.** Pre-fix the function
  called `SetConsoleOutputCP(65001)` and never put it back —
  the change survived `tr300` exit, leaving every subsequent
  program in the same console seeing UTF-8 output, which
  occasionally broke legacy CP-437 batch scripts. The function
  now captures the prior CP via `GetConsoleOutputCP()` and
  returns a `ConsoleCpGuard` whose `Drop` impl restores it.
  Update / install / uninstall paths that call
  `std::process::exit` deliberately skip Drop (one-shot output,
  no meaningful restoration story). The gate now also runs
  when either stdout OR stderr is a terminal. (audit finding
  F10)
- **`tr300 install` on Unix refuses to run as root.**
  `dirs::home_dir()` consults `$HOME` first, but sudoers configs
  frequently reset `$HOME` to `/root` non-deterministically —
  `sudo tr300 install` could end up modifying `/root/.bashrc`
  or writing root-owned files into the user's home (subsequent
  non-sudo invocations fail with `EACCES`). `install()` now
  checks `libc::geteuid() == 0` and refuses with an actionable
  message pointing at `cargo install tr300` and the MSI/EXE
  installers. (audit finding F11)
- **`tr300 install` on macOS prefers `.zshrc` when neither rc
  file exists.** macOS has defaulted to zsh since 10.15
  (Catalina, 2019); pre-fix the install would create `.bashrc`
  on a fresh-account machine, leaving the auto-run silently
  dormant. `cfg(target_os = "macos")` branches now write
  `.zshrc` instead. Linux defaults remain `.bashrc`. (audit
  finding F12)
- **`tr300 uninstall` -> Complete on Windows handles the
  self-EXE delete case.** Pre-fix `uninstall_complete` called
  `fs::remove_file` synchronously on the currently-running
  binary, which Windows refuses with raw OS error 5 — the user
  was left with profile cleaned but binary still on disk.
  `is_running_binary()` now canonicalizes both paths and
  detects when the target IS the running EXE; in that case
  `schedule_self_cleanup` spawns a detached `cmd.exe` job
  (`DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP`) that waits 2
  seconds, then `del`s the binary and `rd /q`s the empty
  parent dir. (audit finding F13)
- **WMI queries in the Windows collector now have a hard
  5-second Rust-side timeout.** Pre-fix the WMI-touching
  collectors (`get_bitlocker_status`, `get_socket_count_wmi`,
  `get_network_info_wmi`, `last_cold_boot_seconds`) had no
  escape hatch — a deadlocked WMI provider (post-Windows-update
  misconfig, GPO lockdown, antivirus interfering with the
  `Win32_EncryptableVolume` security namespace, broken
  `Winmgmt`) could block `wmi.query()` for tens of seconds. A
  new module-level `with_timeout` (thread +
  `mpsc::channel.recv_timeout`) caps each WMI call at
  `WMI_TIMEOUT = 5s` and returns a conservative fallback on
  timeout. (audit finding F14)
- **`escape_json()` now delegates to `serde_json::to_string`.**
  The hand-rolled implementation was correct for the documented
  cases but easy to break with future maintenance. The
  delegated version is spec-compliant by construction across
  the full Unicode range. (audit finding F15)
- **`aggregate_disk_usage` no longer over-matches
  junction-mounted paths on Windows.** Tightened
  `d.mount_point.starts_with("C:")` to an exact case-insensitive
  comparison against `C:\` and `C:` so a directory-mount at
  `C:\mnt\D` doesn't wrongly match as if it were the C: root.
  (audit finding F18)
- **Linux locale-sensitive subprocesses run with `LC_ALL=C`.**
  `lscpu`'s `Socket(s):` label and `lastlog`'s `Never logged in`
  literal are localized — German users saw `Sockel:` and `Nie
  eingeloggt`, silently breaking the parsers. New
  `run_stdout_c_locale` and `run_output_with_env` helpers force
  the C locale; the `lscpu` socket-count call and
  `lastlog`/`lastlog2`/`last` invocations are switched over.
  (audit finding F19)

### Changed
- **New build-time dependency: `sha2 = "0.10"` (Windows-only).**
  Added under `[target.'cfg(windows)'.dependencies]` so
  non-Windows builds are unchanged. Pulls in `digest`,
  `block-buffer`, `crypto-common`, `cpufeatures` (~150 KB
  compiled). `sha2` is a RustCrypto member and the de-facto
  standard SHA-2 implementation in the Rust ecosystem.
- **Shared marker constants and block-removal parser extracted
  to `src/install/shared.rs`.** The `MARKER_START` /
  `MARKER_END` constants and the `remove_delimited_block`
  function were previously duplicated byte-for-byte across
  `unix.rs` and `windows.rs`. Both modules now reference
  `super::shared::{...}` so a future rename touches one file.
  Snippet contents in each platform module are pinned by unit
  tests (`shell_additions_contains_shared_markers`,
  `powershell_additions_contains_shared_markers`). (audit
  finding F16)

### Documentation
- CLAUDE.md now documents the **Windows 10 1511+ minimum**. The
  statically-linked `IsWow64Process2` call in `get_architecture`
  doesn't exist on older Windows; Rust's own minimum already
  drops Windows 7 (since rustc 1.78) so the bound is moot in
  practice. Documenting prevents an accidental Win7 backport
  attempt later. (audit finding F21)

### Tests
- **26 new unit tests** across `install`, `update`, and `report`:
  atomic-write success/failure, backup-once-only semantics,
  marker-balance check (well-formed / two-block /
  missing-end / missing-start), snippet content pinning
  (Unix + Windows), `strip_prerelease_metadata`,
  `is_newer` (prerelease ordering, build-metadata,
  equal-prereleases), `parse_sha256_sidecar` (cargo-dist
  format + variants), `compute_sha256` (RFC empty-input test
  vector), and `escape_json` round-trips (backslash + quote
  pairs, control chars, supplementary-plane Unicode, empty,
  plain ASCII). Total lib test count 72 → 98.

### Deferred to future releases
- The `windows-installers.yml` pre-flight asset-list check
  (audit finding F20) — small CI hardening, not user-facing.
- `OnceLock<COMLibrary>` caching for graphical-host library
  consumers (audit finding F22) — invasive refactor of
  `src/collectors/platform/windows.rs`.
- Pre-existing alias collision warning on install (audit
  finding F17) — marginal value, cosmetic only.

## [3.15.1] - 2026-05-15

> **Release status: COMPLETE.** All five workflow runs green:
> - master CI run 25902114185 (commit `b37e783`)
> - crates-publish run 25902206318 (`tr300 3.15.1` to crates.io @ 05:35:19 UTC)
> - release.yml run 25902253637 (GitHub Release published @ 05:41:10 UTC)
> - workflow_dispatch run 25902740025 of `windows-installers.yml`
>   (commit `5883627` after CI-infra fix-forwards `7715b93` + `5883627`)
>
> **Final GitHub Release v3.15.1: 28 assets** — verified via
> `gh release view v3.15.1`. Contains all four first-class Windows
> installers (Global MSI, Corporate MSI, Global EXE setup, Corporate
> EXE setup), 6 platform binary archives, cargo-dist installer
> scripts (canonical + legacy `tr-300-*` aliases), source tarball,
> and dist-manifest.
>
> Two CI-infra fix-forwards on master after the release commit
> were needed to attach the 3 additional installer assets:
> - `7715b93` switched `windows-installers.yml` trigger from
>   `release: published` to `workflow_run` (the former event doesn't
>   fire from GITHUB_TOKEN-authenticated `gh release create`).
> - `5883627` quoted PowerShell `-D` define args (the bareword
>   tokenizer split `-dVersion=3.15.1` at the dots).
> Future v3.15.2+ releases will fire `windows-installers.yml`
> automatically — no `workflow_dispatch` retry needed.

### Fixed
- **2026-05-15 — Patch release: v3.15.0 release.yml WiX build failure.**
  v3.15.0 was published to crates.io (master CI run 25901108698 +
  crates-publish run 25901198519) but `release.yml` run 25901237669 failed
  at `build-local-artifacts(x86_64-pc-windows-msvc)` with WiX candle exit
  code 6. No GitHub Release artifacts (no Global MSI, no installer scripts)
  were published for v3.15.0, and `windows-installers.yml` never fired
  because it triggers on `release: published`. Two distinct root causes
  were diagnosed by reproducing the failure locally with portable
  [WiX 3.11 binaries](https://github.com/wixtoolset/wix3/releases/tag/wix3112rtm):

  1. `wix/corporate.wxs` declared `<Property Id='ALLUSERS' Value=''/>`
     which WiX 3.11 candle rejects with `CNDL0006` ("Property/@Value
     attribute's value cannot be an empty string"). Fixed by removing
     both that Property and the redundant `MSIINSTALLPERUSER=1` Property
     — `InstallScope='perUser'` on the Package element is sufficient on
     WiX 3.11+ to declare a per-user MSI per the WiX 3 schema docs.

  2. cargo-wix's default behavior compiles ALL `.wxs` files in `wix/` and
     links them into a SINGLE MSI. Putting `corporate.wxs` alongside
     `main.wxs` hits link-stage errors LGHT0089 (Multiple entry sections),
     LGHT0091/0092 (Duplicate Property/Component/Media/Directory
     symbols). Even with cargo-dist's `allow-dirty = ["msi"]` config
     preserving the customized templates, cargo-wix still bundles both
     into one MSI. Fixed by moving the Corporate template to a NEW
     directory `wix-corporate/corporate.wxs` so cargo-wix's default scan
     of `wix/` produces only the Global MSI cleanly. The Corporate MSI is
     built separately by `.github/workflows/windows-installers.yml` using
     bare WiX `candle.exe` + `light.exe` directly (NOT through cargo-wix)
     with `-sice:ICE38 -sice:ICE64 -sice:ICE91` flags suppressing
     per-user-MSI convention violations (cosmetic for our single-binary
     install; install/uninstall both work; only consequence is empty
     `%LocalAppData%\Programs\tr300\bin\` after uninstall).

  Local verification on Windows 11 with WiX 3.11.2.4516 portable
  binaries: Global MSI builds via `cargo wix --no-build --nocapture` →
  1.9 MB output. Corporate MSI builds via bare `candle.exe -arch x64 ...`
  + `light.exe -sice:ICE38 -sice:ICE64 -sice:ICE91 ...` → 1.9 MB output.
  Both `light.exe` exit codes 0.

### Internal
- **2026-05-15 — v3.15.0 → v3.15.1 fix-forward follows the same pattern
  as v3.13.0 → v3.13.1** documented in MASTER_PLAN.md: a tagged release
  fails downstream of ci.yml/crates-publish; the tag stays in git as a
  historic record of the failure (immutable per /release § 13.2); a
  fresh patch release carries the fix. v3.15.0 crate is still on
  crates.io but has no GitHub Release artifacts; users on `cargo install
  tr300` get v3.15.1 automatically. Users tracking GitHub Releases see
  v3.15.1 as the first published release of the four-installer model.
- **2026-05-15 — `InstallSourceMarker` Components in both `wix/main.wxs`
  and `wix-corporate/corporate.wxs` are unchanged** between v3.15.0 and
  v3.15.1. An interim diagnosis attempt speculated they were the cause
  (ICE57 misattribution) and removed them; that was wrong and was
  reverted before this commit. Net change to those Components from
  v3.15.0 to v3.15.1: zero. Both MSIs still write
  `HKCU\Software\TR300\InstallSource`.
- **2026-05-15 — `Cargo.toml` `include` list** picks up the new
  `wix-corporate/**` directory so the published crate ships with the
  Corporate WiX source. cargo-dist's `allow-dirty = ["ci", "msi"]`
  flag, added in `8e98db4`, stays in place — still required for the
  customized `wix/main.wxs` Component additions.
- **2026-05-15 — Non-Windows `dead_code` lint suppression** on the
  `UpdateStrategy` enum (`cfg_attr(not(windows), allow(dead_code))`,
  added in commit `8e98db4`) stays. It's still required because the
  four MSI/EXE strategy variants are only constructed in a
  `cfg(windows)` block.
- **2026-05-15 — `windows-installers.yml` trigger-mechanism gap.** The
  v3.15.1 GitHub Release published successfully (release.yml run
  25902253637, 22 cargo-dist assets) but `windows-installers.yml` did
  NOT fire, so the three additional installer assets (Corporate MSI +
  Global EXE + Corporate EXE + sidecars = 6 files) didn't get
  attached. Root cause: the workflow's `on: release: types: [published]`
  trigger doesn't fire when the release was created via `gh release
  create` using the default `GITHUB_TOKEN`. GitHub
  [intentionally suppresses this](https://docs.github.com/en/actions/security-for-github-actions/security-guides/automatic-token-authentication#using-the-github_token-in-a-workflow)
  ("events triggered by the GITHUB_TOKEN, with the exception of
  workflow_dispatch and repository_dispatch, will not create a new
  workflow run") as loop-prevention. cargo-dist's release.yml uses
  GITHUB_TOKEN. **Fix:** change the trigger to `workflow_run` on the
  Release workflow's completion (the same pattern `crates-publish.yml`
  already uses to chain off `CI`). Also add a `workflow_dispatch`
  trigger with a `tag` input so the workflow can be manually fired
  for past releases that missed the automatic firing — this is what
  attached the three v3.15.1 installer assets retroactively after
  the trigger fix was committed. Future releases (v3.15.2+) will
  fire `windows-installers.yml` automatically off the workflow_run
  event without needing manual intervention.
- **2026-05-15 — PowerShell `-D` argument quoting in
  `windows-installers.yml`.** The first `workflow_dispatch` run of the
  fixed-trigger workflow (run 25902607841) failed with
  `candle.exe : error CNDL0103 : The system cannot find the file
  '.15.1' with type 'Source'`. Root cause: PowerShell's bareword
  tokenizer treats `-dVersion=3.15.1` as two tokens
  (`-dVersion=3` + `.15.1`) because the dots break argument
  boundaries — candle then sees `.15.1` as a positional source
  filename. Fix (commit `5883627`): quote each `-D` / `/D` preprocessor
  define as a single string literal so PowerShell passes the assignment
  as one arg. Three sites updated: candle's `-dVersion=...` and
  `-dCargoTargetBinDir=...`, iscc's `/DMyAppVersion=...` for both
  global.iss and corporate.iss. Run 25902740025 is the retry on this
  fix — that's the run that produces the final 6 assets.

## [3.15.0] - 2026-05-14

> **Release status:** `tr300` 3.15.0 IS on crates.io (crates-publish run
> 25901198519 from commit `8e98db4`) and is installable via
> `cargo install tr300`. The matching GitHub Release was NEVER created
> because `release.yml` run 25901237669 failed at
> `build-local-artifacts(x86_64-pc-windows-msvc)` with WiX candle exit
> code 6 (root cause analysis under [3.15.1] below). No `.msi`, no
> `.exe` installer, no zipped binaries were published for v3.15.0.
> The `v3.15.0` git tag remains as an immutable record of the failed
> release attempt. Use **v3.15.1** for the full four-installer
> distribution; this entry documents what was DESIGNED for v3.15.0,
> all of which shipped via v3.15.1.
>
> v3.15.0 reached the tag via two commits:
> - `92456a9` — initial squash-merge of the four-installer feature branch
> - `8e98db4` — CI fix-forward addressing two distinct issues caught by
>   the first `master` CI run on `92456a9`: (a) the non-Windows
>   `dead_code` lint on the four new `UpdateStrategy` variants
>   (Linux/macOS see them as never-constructed because the only
>   construction site is inside `cfg(windows)`); fixed by
>   `cfg_attr(not(windows), allow(dead_code))` on the enum. (b)
>   cargo-dist's `dist plan` job rejecting `wix/main.wxs` as "out of
>   date" because the customized `InstallSourceMarker` Component
>   diverged from the canonical cargo-dist template; fixed by
>   extending `[workspace.metadata.dist] allow-dirty` from `["ci"]` to
>   `["ci", "msi"]`. Both fixes were preserved in v3.15.1.

### Added
- **2026-05-14 — Corporate Edition MSI installer (perUser, no admin).** New
  `tr300-x86_64-pc-windows-msvc-corporate.msi` release artifact built from
  `wix/corporate.wxs`. Installs to `%LocalAppData%\Programs\tr300\bin\`,
  modifies user PATH only, no UAC prompt. Targets users on locked-down work
  machines who can't install software to `C:\Program Files`. Different WiX
  `UpgradeCode` from the Global MSI (`93F465CB-7F66-4930-A773-FDA017E8FD64`)
  so both editions can coexist as distinct Add/Remove Programs entries
  (though README documents picking only one).
- **2026-05-14 — Global EXE installer (Inno Setup, perMachine, requires admin).**
  New `tr300-x86_64-pc-windows-msvc-setup.exe` release artifact built from
  `inno/global.iss`. Installs to the same `C:\Program Files\tr300\bin\` path
  as the Global MSI; same outcome, different format for users who prefer a
  familiar `setup.exe`. AppId `AB14223F-2693-4EC2-824F-BF53CC32D061`.
- **2026-05-14 — Corporate EXE installer (Inno Setup, perUser, no admin).**
  New `tr300-x86_64-pc-windows-msvc-corporate-setup.exe` release artifact
  built from `inno/corporate.iss`. Installs to `%LocalAppData%\Programs\tr300\bin\`,
  no UAC prompt, modifies user PATH only. AppId
  `76A253EB-3A17-4730-9C54-5BE755A9BC4C`. With this, every release now ships
  four Windows installer formats: 2 MSIs × 2 EXE installers, each in Global
  (perMachine) and Corporate (perUser) editions.
- **2026-05-14 — Hand-authored `.github/workflows/windows-installers.yml`.**
  Triggers on `release: types: [published]` (fires after `release.yml`
  finishes creating the GitHub Release) and uploads 6 additional assets
  (the Corporate MSI + both EXE installers + their `.sha256` sidecars).
  Total release asset count: 28 (was 22). Does NOT touch the auto-generated
  `release.yml`. Installs Inno Setup via `choco install innosetup` and
  cargo-wix via `cargo install`.
- **2026-05-14 — Install-source registry marker (`HKCU\Software\TR300\
  InstallSource`).** All four first-class installers write a literal string
  value (`msi-global`, `msi-corporate`, `exe-global`, `exe-corporate`) on
  install. `tr300 update` reads this to choose the matching installer to
  download and re-run for in-place upgrades. Six new GUIDs total — all
  permanent (renaming any of them breaks user upgrade paths).

### Changed
- **2026-05-14 — `tr300 update` is now MSI/EXE-aware on Windows.**
  `src/update.rs::detect_install_origin()` reads the registry marker (or
  falls back to path-based detection for legacy installs) and dispatches to
  one of four new `UpdateStrategy` variants (`MsiGlobal`, `MsiCorporate`,
  `ExeGlobal`, `ExeCorporate`). MSI strategies run `msiexec /i /passive
  /norestart`; EXE strategies run `setup.exe /SILENT /SUPPRESSMSGBOXES
  /NORESTART`. No cross-fallback between installer types — re-running a
  different product would create coexistence problems. The legacy probe-
  and-retry chain (`cargo install` → PowerShell installer) still runs for
  the `CargoOrInstaller` / `Unknown` install origins, so users on the
  legacy install paths see unchanged behavior. macOS / Linux flow unchanged.
- **2026-05-14 — JSON output schema additions.** Every `tr300 update --json`
  response now includes a top-level `install_origin` field on Windows
  (`msi-global`, `msi-corporate`, `exe-global`, `exe-corporate`,
  `cargo-or-installer`, or `unknown`). New strategy IDs in successful-
  update responses and the `attempts` array: `msi_global`, `msi_corporate`,
  `exe_global`, `exe_corporate`. Additive only — existing fields unchanged,
  no `schema_version` bump.
- **2026-05-14 — README Installation section rewrite.** Leads with the four
  direct-download installer links (Global MSI / Global EXE / Corporate MSI
  / Corporate EXE) grouped by edition. Demotes `cargo install tr300` to a
  collapsed "Build from source" section labeled "for developers." Adds an
  explicit "Choosing between Global and Corporate Edition" decision table.
  SmartScreen "More info → Run anyway" instructions inline.
- **2026-05-14 — README Self-Update section rewrite.** Documents the new
  MSI/EXE-aware update flow on Windows with a per-install-origin table.
  The legacy chain still works for `cargo install` / PowerShell-installer
  users and is documented as such.
- **2026-05-14 — `wix/main.wxs` adds the `InstallSourceMarker` Component.**
  Writes `HKCU\Software\TR300\InstallSource = "msi-global"` on install.
  Component GUID `537B3C60-6E17-4EFF-8D56-E0CA97F447B5`. Backward-compatible
  for existing v3.14.x perMachine MSI installs — the marker just won't be
  set; the path-based fallback in `detect_install_origin()` returns
  `MsiGlobal` for binaries in `C:\Program Files\tr300\` even without it.

### Internal
- **2026-05-14 — Added `winreg = "0.52"` to `[target.'cfg(windows)'.
  dependencies]`** in `Cargo.toml`. Used by `read_install_source_marker()`
  for the registry read. Raw winapi for one registry read would be ~30 LOC
  of unsafe; winreg keeps it to ~5 LOC of safe Rust. The crate is tiny
  (a few hundred LOC wrapping winapi). Negligible binary-size impact.
- **2026-05-14 — Long-form rationale captured in `docs/architecture-
  decisions.md` § "Windows distribution model (v3.15.0+)".** Documents
  why four installers instead of one dual-purpose, why same install paths,
  why HKCU for the registry marker, why Inno Setup over WiX Burn / NSIS,
  why no SHA256 verification, and the rejected single-package-MSI pattern
  per [WiX issue #7137](https://github.com/wixtoolset/issues/issues/7137).

## [3.14.5] - 2026-05-14

### Changed
- **2026-05-14 — Windows install error messages now explain AD/Intune/OneDrive failures.**
  When `tr300 install` (or `tr300 uninstall`) fails to create the profile
  directory, read the profile, write the profile, or remove the binary, the
  error renderer now streams a multi-line advisory to stderr explaining the
  most likely cause and the remediation, before the trailing summary line.
  The advisory is dispatched from `(InstallStep, io::ErrorKind,
  raw_os_error, path_inspection)`: `PermissionDenied` / Windows error 5 on
  a OneDrive-redirected path surfaces OneDrive-specific guidance ("ensure
  Documents is locally available, not online-only"); the same error on a
  non-OneDrive path surfaces AD / Intune / AppLocker / WDAC / antivirus
  guidance with a `takeown` example; sharing-violation (error 32) calls
  out OneDrive sync + EDR holds; storage-full (error 112) and path-too-
  long (error 206) get their own branches. Manual `tr300` is always
  noted as still working, so the user knows the binary itself is fine
  and only the auto-run on new shells needs to be retried after fixing
  the underlying restriction.
## [3.14.4] - 2026-05-14

### Fixed
- **2026-05-14 — Windows `tr300 install` execution-policy preflight.** Fresh
  Windows machines default `ExecutionPolicy` to `Restricted`, which blocks
  every `.ps1` file including `$PROFILE` itself. The auto-run block written
  by `tr300 install` therefore never fired on first-run machines — opening a
  new PowerShell session produced `File ...Microsoft.PowerShell_profile.ps1
  cannot be loaded because running scripts is disabled on this system.
  ... FullyQualifiedErrorId : UnauthorizedAccess`. `tr300 install` now runs
  an execution-policy preflight on Windows: it inspects `Get-ExecutionPolicy
  -Scope CurrentUser`, and when the policy is `Restricted` or `Undefined` it
  runs `Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned
  -Force` (HKCU only, no admin required) so the freshly written profile
  loads on the next shell. `RemoteSigned` is the minimum policy that allows
  the local profile to run; it does not weaken protection against downloaded
  unsigned scripts. If the user has deliberately set `AllSigned`, the
  installer prints a one-time notice explaining the auto-run won't fire and
  refuses to silently downgrade. If a higher-precedence Group Policy
  overrides the user-scope change, the installer surfaces a fallback
  warning with the `LocalMachine`-scope remediation. None of these branches
  abort the alias write; manual `tr300` invocations were never affected.

### Changed
- **2026-05-11 — documentation consistency pass.** Rechecked README,
  CHANGELOG, CODEX_PROJECT, AGENTS, CLAUDE, TESTING, MASTER_PLAN,
  architecture decisions, workflow files, and the global Codex agent guide for
  stale release/install/update wording after v3.14.3. Reconciled the internal
  MASTER_PLAN task inventory with shipped v3.14.0/v3.14.3 behavior and
  expanded release-checklist docs guidance so future agents update the full
  documentation set.

## [3.14.3] - 2026-05-11

### Changed
- **2026-05-11 — canonical crates.io package name.** Renamed the Cargo
  package from the deleted `tr-300` crate name to the lowercase canonical
  `tr300` crate name, bumped the release to v3.14.3, and updated the Rust
  library import path from `tr_300` to `tr300`.
- **2026-05-11 — update and installer paths.** Updated self-update's cargo
  strategy to run `cargo install tr300 --force`, changed canonical cargo-dist
  installer URLs to `tr300-installer.sh` and `tr300-installer.ps1`, and kept
  legacy `tr-300-installer.*` GitHub Release aliases so v3.14.2 binaries can
  still fall through from the deleted old Cargo package to the installer
  fallback.
- **2026-05-11 — cargo-dist release workflow compatibility.** Marked the
  cargo-dist CI file as intentionally customized with `allow-dirty = ["ci"]`
  so the release workflow can keep the small legacy installer alias step
  without failing the `dist plan` CI gate.
- **2026-05-11 — documentation alignment.** Refreshed README, local agent
  guides, project notes, architecture decisions, and the global Codex agent
  guide so install, release, self-update, library-import, and crates.io
  publishing instructions consistently point at `tr300`.

### Internal
- **2026-05-11 — crates.io availability check.** Confirmed the canonical
  `tr300` package name returned 404 from the crates.io API before publishing,
  so the v3.14.3 release can recreate the package under the correct name.
- **2026-05-11 — Release publication status.** Published `tr300` v3.14.3 to
  crates.io from GitHub Actions after `master` CI run 25648618096 passed on
  commit `25305d8`; crates publish run 25648707510 reran fmt, clippy, tests,
  package list, dry-run publish, and publish successfully. Pushed tag
  `v3.14.3`; release.yml run 25648740343 published the GitHub Release with 22
  cargo-dist assets, including canonical `tr300-installer.*` installers plus
  the `tr-300-installer.*` compatibility aliases.

## [3.14.2] - 2026-05-11

### Added
- **2026-05-11 — crates.io publication path.** Prepared `tr-300` for
  crates.io publication, documented `cargo install tr-300`, and tightened the
  Cargo package include list so published crates contain only the release
  manifest/lockfile, source, tests, build script, README, LICENSE, man page,
  and packaging assets.
- **2026-05-11 — CI-gated crates.io publishing.** Added `Crates.io Publish`,
  a GitHub Actions workflow that runs only after the `CI` workflow succeeds
  for a default-branch push, checks out the exact CI-tested SHA, skips versions
  already present on crates.io using a descriptive crates.io data-access
  `User-Agent`, reruns fmt/clippy/tests/package/dry-run, and publishes with
  the repository `CARGO_REGISTRY_TOKEN`.
- **2026-05-11 — project identity cleanup.** Removed embedded unrelated
  historical implementation files and public lineage wording so TR-300 is
  documented as a standalone QubeTX project.

### Changed
- **2026-05-11 — ND-style self-update strategy chain.** Replaced path-based
  updater method detection with a probe-and-retry chain matching ND-300:
  cargo first when `cargo` is invokable, then `curl`/`wget` shell installers on
  Unix or `powershell`/`pwsh` on Windows. Failures now fall through to the next
  strategy and surface per-attempt diagnostics in terminal and JSON output.
- **2026-05-11 — update JSON diagnostics.** `tr300 update --json` now includes
  a precise `"strategy"` on successful updates and an `"attempts"` array on
  failure while preserving the legacy `"method"` field.
- **2026-05-11 — README release docs refresh.** Updated install and release
  documentation for v3.14.2, documented all supported install methods
  (`cargo install tr-300`, shell installer, PowerShell installer, MSI, exact
  Git tag, and source builds), described the automatic crates.io workflow, and
  narrowed README wording for Windows session and BitLocker behavior to match
  the implemented surface.
- **2026-05-11 — release workflow docs.** Updated local repo agent guides,
  project notes, and the global Codex agent guide with the v3.14.2 release
  workflow: bump version, keep changelog/docs current, run local release gates,
  push the default branch, wait for CI, let crates.io publishing run from the
  CI-tested SHA, then push the explicit cargo-dist tag for installers.
- **2026-05-11 — lockfile tracking.** Started tracking `Cargo.lock` so
  `cargo publish --locked` and the GitHub publishing workflow use the same
  resolved dependency set that local verification used.

### Internal
- **2026-05-11 — Release publication status.** Published `tr-300` v3.14.2 to
  crates.io from GitHub Actions after `master` CI run 25647466576 passed on
  commit `a6c3841`; crates publish run 25647553585 reran fmt, clippy, tests,
  package list, dry-run publish, and publish successfully. Pushed tag
  `v3.14.2`; release.yml run 25647597021 published the GitHub Release with 20
  cargo-dist assets. An initial crates workflow run 25647407638 failed before
  publishing because the crates.io version check lacked a descriptive
  data-access `User-Agent`; follow-up commit `a6c3841` fixed that workflow
  before the successful publish.

## [3.14.1] - 2026-05-11

### Fixed
- **2026-05-11 — Release confidence patch after CI fix-forward.** Bumped
  the patch version after confirming the latest `master` CI run was green
  and local `fmt` / `clippy -D warnings` / test gates passed. This release
  republishes the v3.14.x line after the warning-clean cross-platform
  collector fixes from `54dbae1` and the v3.14.0 release-publication
  documentation from `5709f9a`.

### Internal
- **2026-05-11 — Release metadata refresh.** Updated package metadata,
  project status docs, and generated man-page version text for v3.14.1.
- **2026-05-11 — Release publication status.** Recorded tag commit
  `3328a8e`, CI run 25645894617, release run 25645999755, and the 20
  published cargo-dist assets for the v3.14.1 GitHub Release.

## [3.14.0] - 2026-05-10

### Added
- **2026-05-10 18:00 CDT — Positional action syntax.** Added
  `tr300 update`, `tr300 install`, and `tr300 uninstall` as no-double-dash
  equivalents for the legacy `--update`, `--install`, and `--uninstall`
  flags. The installed `report` alias inherits the same parser, so
  `report update` now works too. Clap rejects mixed actions such as
  `tr300 update --install` with an argument-conflict error.
- **2026-05-10 18:00 CDT — Conditional platform rows.** Added nullable
  report fields for machine model, CPU core topology, motherboard, BIOS,
  and RAM slot summary. Rows render only when collectors populate them,
  and JSON receives additive nullable keys without a schema-version bump.

### Changed
- **2026-05-10 18:00 CDT — Cross-platform collector hardening.** Added a
  shared subprocess helper with bounded fast/normal/slow timeouts and moved
  collector command probes onto it so missing tools, blocked subprocesses,
  and bad platform responses degrade to omitted data instead of hanging.
  Rendering now guards non-finite percentages, disk aggregation saturates
  instead of overflowing, markdown cells escape table-breaking characters,
  and Windows WTS time buffers are copied before decoding.
- **2026-05-10 18:00 CDT — Platform accuracy pass.** Improved macOS model,
  hostname, locale, Rosetta, Apple Silicon frequency, P/E core, battery
  health, and `vm_stat` fallback behavior; improved Linux default-route IP,
  systemd-resolved DNS, locale, battery, terminal, container/VM/WSL,
  aarch64 CPU, ZFS, and elevated `dmidecode` paths; and added a batched
  PowerShell fallback for Windows WMI-failure cases while keeping fast mode
  free of COM/WMI work.
- **2026-05-10 18:00 CDT — Windows elevation wording.** The runtime footer
  and docs now advertise only implemented elevated Windows data
  (BitLocker status). Admin-only RDP login history remains deferred.

### Internal
- **2026-05-10 18:40 CDT — Release publication status.** Updated
  `MASTER_PLAN.md` and `TESTING.md` after the v3.14.0 GitHub Release
  completed: recorded tag commit `54dbae1`, CI run 25642712712, release
  run 25642853066, and the 20 published cargo-dist assets.
- **2026-05-10 17:28 CDT — Codex plugin settings migration.** Mirrored the
  project Claude plugin setting for `codex@openai-codex` into
  `.codex/config.toml`, including the `openai-codex` Git marketplace source,
  and added `CODEX_PROJECT.md` with the current project summary and filetree.
- **Documentation restructure (zero behavior change).** Moved the
  long-form rationale for six load-bearing decisions out of `CLAUDE.md`
  into a new file at `docs/architecture-decisions.md`: MSRV policy +
  v3.13.1 `rust-toolchain.toml` addendum, self-update auto-rustup
  reasoning, Intel macOS CI coverage policy, and the three Windows
  accuracy pattern blocks (v3.11.0+, v3.12.0+, v3.13.0+). CLAUDE.md
  retains substantive **edit-time rules** (which APIs to use, which
  constants are required, which alternatives not to undo), each capped
  with a deep-link to the corresponding decisions section. Result:
  CLAUDE.md drops from 45 KB → 31.5 KB (~30 %, ~3.4 k tokens saved on
  every session load) while preserving every fact in at least one place.
  AGENTS.md gains a "Companion docs" header pointing at the new file
  alongside CLAUDE.md / MASTER_PLAN.md / TESTING.md, and the repo map
  now lists `docs/architecture-decisions.md`. No version bump (pure
  internal refactor; the next release will pick this up in its CHANGELOG).

## [3.13.1] - 2026-04-29

### Fixed
- **`release.yml` builds for `x86_64-pc-windows-msvc`,
  `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu` (task #54).**
  The auto-generated cargo-dist v0.31.0 release workflow was using each
  GitHub-hosted runner image's pre-installed rustc, which on those three
  targets is currently 1.94.1 — below the v3.11.1 MSRV bump to 1.95.
  `Cargo.toml`'s `rust-version = "1.95"` declaration was correctly
  rejecting the build with `error: rustc 1.94.1 is not supported`,
  causing 3/6 target builds to fail and no GitHub Release artifact to be
  published since v3.10.0. Adding a `rust-toolchain.toml` at repo root
  pinning `channel = "1.95"` plus `components = ["rustfmt", "clippy"]`
  makes rustup auto-install the right toolchain (with the components
  the `Format` and `Clippy` CI jobs require) on every runner before
  cargo runs, without needing to hand-edit the auto-generated release.yml
  or bump cargo-dist. CI on every commit also now uses the same pinned
  toolchain (rust-toolchain.toml overrides `dtolnay/rust-toolchain@stable`),
  giving a single source of truth between local builds, CI, and release
  builds. The `components` field is required because rustup honors
  rust-toolchain.toml in preference to action-level `components:` fields,
  and without it `cargo fmt` / `cargo clippy` fail with `'cargo-fmt' is
  not installed for the toolchain '1.95-x86_64-unknown-linux-gnu'`.

  This supersedes the MASTER_PLAN's earlier hypothesis that task #54 was
  a cargo-dist v0.31.0 installer-step regression on
  `x86_64-apple-darwin` + `x86_64-unknown-linux-musl` — that earlier
  failure mode (observed on the v3.10.0 release run) appears to have
  resolved itself in the runner images, but the MSRV mismatch took
  its place starting at v3.11.1. The two targets the plan said were
  broken now succeed; the three new failures all share the same root
  cause.

  **Outcome:** the v3.13.1 tag (`086ef0a`) triggered release.yml run
  25096833278, all 10 jobs succeeded across 6 build-local-artifacts
  targets + plan + build-global-artifacts + host + announce, and the
  GitHub Release was published with 20 assets — 6 platform binaries
  as `.tar.xz` + matching `.sha256`, Windows `.zip` + `.sha256` + `.msi`
  + `.msi.sha256`, source tarball + `.sha256`, `dist-manifest.json`,
  `sha256.sum`, plus the shell + PowerShell installer one-liners. This
  is the **first successful GitHub Release publication since v3.10.0**;
  the README installer one-liners (`irm .../tr-300-installer.ps1 | iex`
  and `curl ... | sh`) once again resolve to a current binary instead
  of `404` or stale v3.10.0.

  **Internal note (two-commit publication):** v3.13.1 was published as
  two commits — `c2e6a65` shipped only `channel = "1.95"` and tripped
  the `cargo-fmt is not installed` issue described above; `086ef0a`
  added `components = ["rustfmt", "clippy"]` and the tag points at
  `086ef0a`. The two-commit shape is preserved in the master history
  rather than rewritten to keep the lesson discoverable in
  `git log` / `git blame`.

## [3.13.0] - 2026-04-28

### Added
- **5-state battery awareness on Windows (C.10b — user-requested
  enhancement).** When the laptop is plugged in and fully topped up
  (≥ 95%, not actively charging), the BATTERY row now renders as just
  `AC Power` — the percentage is uninformative and adds noise. When
  plugged in and charging, `X% (Charging)`. When plugged in but battery
  is < 95% and not charging — common on Alienware / ROG / Razer with
  discrete GPUs whose peak draw exceeds the brick's wattage, AND on
  ThinkPad / ASUS / Lenovo with battery-longevity firmware modes that
  cap charge at 60-80% — `X% (Plugged in)` so the user can see the
  battery state through whichever path their system uses. Off AC, the
  classical `X% (Charging)` / `X% (Critical)` / `X% (Low)` /
  `X% (Discharging)` labels apply. AC-status-unknown edge case (rare —
  some VMs, hypervisor-passthrough batteries) renders as bare `X%`
  rather than a fabricated AC label. Replaces the v3.11.x output of
  `100% (AC Power)` (always showed % even when meaningless) and
  `100% (Discharging (High))` (legacy `BATTERY_FLAG_HIGH` bit
  surfaced as a confusing label). (C.10, C.10b)
- **PowerShell 7+ detection on Windows.** `get_shell()` now probes
  `HKLM\SOFTWARE\Microsoft\PowerShellCore\InstalledVersions\<GUID>\
  SemanticVersion` recursively before falling through to the legacy
  Windows PowerShell 5.x detection. Users running `pwsh` see the
  installed `PowerShell 7.x.y` version instead of `PowerShell 5.1.x`
  (or the bare `PowerShell` fallback). The string-compare for the
  highest version works for 3-tuple semver since each component fits
  in 2 digits. (C.11)
- **Terminal parent-process walk on Windows (C.12).** When neither
  `WT_SESSION` nor `TERM_PROGRAM` is set in the environment (common
  when launched from a desktop shortcut, a fresh subshell that lost
  the parent's environment, or by an AI agent), `get_terminal()` now
  walks the parent-process chain via `CreateToolhelp32Snapshot` (cap
  10 levels — defensive against PID-table cycles). Recognizes
  Windows Terminal, WezTerm, Alacritty, VS Code, Cursor, Windsurf,
  Hyper, Tabby, Ghostty, Kitty, MinTTY, Claude Code, and Antigravity.
  Intermediate hosts (`conhost.exe`, `powershell.exe`, `pwsh.exe`,
  `cmd.exe`, `bash.exe`, etc.) are skipped so the walk continues to
  the actual terminal emulator. Unrecognized exes break the walk
  silently and the terminal row falls back to `Console` as before.
  (C.12)

### Changed
- **Native socket count on Windows via `GetLogicalProcessorInformationEx`
  (C.9).** Replaces the WMI `Win32_Processor` count path (~30 ms
  COM round-trip) with a single Win32 API call (~3 ms). Walks the
  variable-length `SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX` records
  and counts `RelationProcessorPackage` entries via the standard
  two-call buffer-sizing pattern. WMI fallback retained for systems
  where the native call returns nothing. The historical
  `get_socket_count_wmi` function is kept (`#[allow(dead_code)]`)
  through one release so future debugging can A/B against it. (C.9)
- **Native battery on Windows via `GetSystemPowerStatus` (C.10).**
  Replaces the WMI `Win32_Battery` query (~40 ms) with a single
  Win32 API call (~1 ms). The 5-state output model above sits on
  top of this. WMI / PowerShell fallbacks retained. (C.10)
- **GPU enumeration prefers the registry path in full mode (C.8).**
  Historically, full mode used `Win32_VideoController` WMI which
  occasionally surfaced "Microsoft Basic Render Driver", "Microsoft
  Hyper-V Video", and similar software adapters alongside the real
  hardware. The registry path used by `--fast` (the
  `{4d36e968-e325-11ce-bfc1-08002be10318}` Display class under
  HKLM) only enumerates hardware adapters, so we now use it in full
  mode too. Added a name-based `filter_software_gpus()` belt-and-
  suspenders filter that strips known software-adapter strings
  (Microsoft Basic Render / Basic Display / Hyper-V Video / Remote
  Display Adapter / Indirect Display / RDPDD / RDP Encoder Mirror)
  in case a future config re-introduces them via either path. WMI /
  PowerShell remain as second/third fallbacks. Verified on a host
  with Intel Arc + NVIDIA RTX 4070 Laptop + Trigger 6 External
  Graphics — all three hardware GPUs appear, no software adapters.
  (C.8)

### Performance
- **`--fast` median wall-clock: 338 ms** on Windows 11 25H2 build
  26200.8246 (Intel Core Ultra 7 155H, sorted-7-runs middle). +30 ms
  vs the v3.11 baseline (~308 ms) — within the 100 ms budget per
  MASTER_PLAN §5 and well under the 1500 ms CI gate. The regression
  is from the new winapi features pulling additional bindings into
  the binary; collectors themselves are equal-or-faster (C.9 native
  sockets and C.10 native battery save ~70 ms in full mode but are
  not on the fast path).
- **C.14 (drop COM/WMI from `--fast`) — verified, no source
  change needed.** Audit confirms `--fast` returns from
  `platform/windows.rs::collect()` at the early-return on line 66
  *before* any `COMLibrary::new()` call. All COM-using paths
  (`get_bitlocker_status`, `get_socket_count_wmi` fallback,
  `get_network_info_wmi`, `last_cold_boot_seconds`) are reached only
  via full-mode code paths. The "drop COM from fast" outcome is
  already structurally true. (C.14)

### Deferred to a future session
- **E.6 — admin-only RDP login history** via Security Event 4624
  XML parsing. Adds `last_login_history: Option<Vec<String>>` field
  to `PlatformInfo` + `SystemInfo`, gated on `is_elevated()`, renders
  1–5 extra rows under `LAST LOGIN`. Deferred because validation
  requires running TR-300 from an elevated PowerShell on this host;
  the implementation is straightforward but should land with its
  validation evidence. Tracked as task #58.
- **C.13 — batched-PowerShell fallback** when WMI fails. Bundles the
  4 separate `_ps` fallbacks (`get_windows_edition_ps`,
  `detect_virtualization_ps`, `get_gpus_ps`, `get_battery_ps`) into a
  single `pwsh -NoProfile -Command @{…} | ConvertTo-Json` call,
  saving ~3× pwsh startup overhead in the WMI-failure branch.
  Deferred because the WMI-failure path is rarely exercised in
  practice (locked-down corporate hosts, Winmgmt service stopped),
  and validating without breaking the test host is awkward. Tracked
  as task #58.
- **Cross-platform 3-state battery model** for Linux + macOS to
  mirror Windows C.10b. Linux can land independently using
  `/sys/class/power_supply/AC*/online` + `BAT*/status`; macOS
  validation waits on PR #2 hardware. Tracked as task #56.
- **Full DXGI EnumAdapters1 implementation.** v3.13.0 took the
  shorter registry-prefer + name-filter approach (C.8 above) which
  achieves the same user-visible outcome (no software adapters)
  with 25 LOC vs ~100 LOC of unsafe COM code. DXGI remains an
  option if a future bug demands vendor/device-ID filtering that
  name-based filtering can't do.

### Internal
- `winapi` feature set extended further: `winbase` (for
  `GetSystemPowerStatus` + `SYSTEM_POWER_STATUS`), `errhandlingapi`
  (for `GetLastError`), `winnt` (for
  `RelationProcessorPackage` + the `LOGICAL_PROCESSOR_RELATIONSHIP`
  type), `tlhelp32` (for `CreateToolhelp32Snapshot` /
  `Process32FirstW` / `Process32NextW` / `PROCESSENTRY32W` /
  `TH32CS_SNAPPROCESS`), `processthreadsapi` (for
  `GetCurrentProcessId`), `handleapi` (for `CloseHandle` /
  `INVALID_HANDLE_VALUE`).
- `get_socket_count_wmi` marked `#[allow(dead_code)]` — retained as
  a fallback under the C.9 → C.14 transition; will be removed in a
  later release once native socket detection has soak-time on real
  hardware.
- New `filter_software_gpus(Vec<String>) -> Vec<String>` helper
  (case-insensitive substring match against a small static needle
  list) reused across all three GPU enumeration paths.
- New `get_powershell_core_version() -> Option<String>` helper —
  `reg query /s` recursive, picks highest `SemanticVersion` value
  by string compare.
- New `detect_terminal_via_parent_walk() -> Option<String>` and
  `match_terminal_name(&str) -> Option<&'static str>` helpers
  (~120 LOC including the Toolhelp snapshot walk and the static
  exe-name match table). Walk depth-capped at 10 levels to defend
  against malformed PID tables.
- Added `Cursor` and `Windsurf` env-var pre-checks
  (`CURSOR_TRACE_ID`/`CURSOR_AGENT`) before falling through to the
  parent walk — saves the snapshot syscall when the env-var path
  succeeds.
- v3.12.0's `chrono::DateTime<chrono::Utc>` field for parsing
  `LastBootUpTime` from WMI was the wrong type — the wmi crate's
  serde wrapper for CIM datetime is `wmi::WMIDateTime` (a newtype
  around `DateTime<FixedOffset>`). Fixed during v3.12.0
  development; this entry just notes that the surrounding code
  works as-is in v3.13.0.

## [3.12.0] - 2026-04-28

### Changed
- **VPN-aware Windows IP + DNS detection.** The Windows network collector
  now asks the kernel which interface index would carry traffic to the
  public internet — via `GetBestInterfaceEx` for `1.1.1.1` — and reorders
  the WMI `Win32_NetworkAdapterConfiguration` query results so the
  best-route adapter is picked first. On hosts running Tailscale,
  WireGuard, OpenVPN, Cisco AnyConnect, or any other tunnel that
  steals the default route, `MACHINE IP` and `DNS IP` rows now reflect
  the tunnel rather than a coin-flip pick from the available adapters.
  Falls back transparently to the pre-v3.12.0 first-IP-enabled-adapter
  behavior on hosts where the kernel route lookup fails (IP Helper
  service disabled, no default route). Reference:
  [GetBestInterfaceEx](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getbestinterfaceex)
  (C.4)
- **Windows Fast Startup uptime annotation.** When `HiberbootEnabled=1`
  in the registry AND the WMI cold-boot time (`Win32_OperatingSystem.
  LastBootUpTime`) diverges from the kernel session uptime by more than
  one hour, the `UPTIME` row now renders as
  `9d 4h 12m (session: 7h 14m)` — the long form is time since the last
  *cold* boot (what users mean by "since I really restarted") and the
  parenthetical is the current resumed-from-hibernation kernel session.
  Both values are correct and meaningful; surfacing both eliminates the
  "wait, I restarted three days ago, why does this say 47 days?"
  confusion that Fast Startup creates on laptops. Skipped in `--fast`
  mode (~80 ms WMI cost). Adds nullable `os.session_uptime_seconds`
  to JSON output (additive, no schema bump). Reference:
  [Microsoft Q&A: how to get OS start time when Fast Startup is enabled](https://learn.microsoft.com/en-us/answers/questions/1443763/how-to-get-oss-start-time-when-fast-startup-mode-i)
  (C.5)
- **CI: dropped `macos-13` (Intel macOS x86_64) from the `test` and `build`
  matrices.** The hosted runner pool is effectively retired — recent CI runs
  sat queued for 3+ hours (and one for 15h 50m) waiting exclusively on
  Intel macOS while every other matrix cell finished in minutes, forcing
  hand-cancellations on every push. Apple Silicon CI continues to exercise
  every line of `src/collectors/platform/macos.rs` because the platform
  cfg-gates aren't arch-specific. `cargo-dist`'s `release.yml` continues
  to ship `tr300-x86_64-apple-darwin.tar.xz` at every tag push, so any
  user on 2019/2020-era Intel hardware still gets a working binary
  download. CI never blocks on Intel; releases still produce the artifact.
  See `CLAUDE.md` § _Intel macOS coverage policy_ for the full rationale.
  (Originally `[Unreleased]`; rolled into v3.12.0.)

### Fixed
- **Endianness in `sin_addr` for `GetBestInterfaceEx` destination**
  caught during Codex (GPT-5.5) pre-commit review. The original draft
  used `u32::from_be_bytes([1,1,1,1])` for the IPv4 destination — which
  works coincidentally for the palindromic 1.1.1.1 because all bytes
  are equal, but on little-endian Windows the `sin_addr: u32` field
  stores its bytes in native (LE) order, meaning a non-palindromic
  destination (e.g. 8.4.4.8) would have routed to the wrong IP.
  Switched to `u32::from_le_bytes` with an inline comment documenting
  the network-byte-order requirement and why both byte-order choices
  happen to produce the same result for 1.1.1.1. Verified against
  [Microsoft `in_addr`](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/ns-winsock2-in_addr)
  docs (s_b1 = highest IP octet at offset 0).

### Internal
- New nullable `OsInfo.session_uptime_seconds: Option<u64>` field
  propagated through `SystemInfo`. Drives the parenthetical UPTIME
  annotation; reserved for future expansion (e.g. macOS / Linux
  session-vs-uptime nuance, should that prove worth surfacing).
- `SystemInfo::uptime_formatted()` refactored to delegate to a new
  module-private `format_duration_seconds(secs: u64) -> String`
  helper so the same compact "Nd Nh Nm" rendering can be reused
  for the parenthetical session-uptime suffix without duplicating
  the day/hour/minute decomposition.
- `os::collect()` now takes a `CollectMode` argument (was nullary)
  so the Windows Fast Startup WMI cold-boot query can be skipped in
  `--fast` mode without affecting cross-platform call sites. The
  callsite in `SystemInfo::collect_with_mode()` was updated to pass
  `mode` through to the spawned thread.
- `winapi` feature set extended to include `iphlpapi`, `ws2def`,
  `ws2ipdef`, `winerror`, `inaddr`, `in6addr`, `ifdef` for the
  `GetBestInterfaceEx` extern + `SOCKADDR_IN` declaration. Inline
  `#[repr(C)] struct SockaddrIn` matches the 16-byte Win32 layout
  (u16 sin_family, u16 sin_port, u32 sin_addr, [u8;8] sin_zero) so
  `GetBestInterfaceEx`'s `pDestAddr: sockaddr*` parameter receives a
  layout-compatible pointer.
- `Win32NetworkAdapterConfig` (the existing serde struct for
  `Win32_NetworkAdapterConfiguration` rows) gained an
  `interface_index: Option<u32>` field so the WMI query can be
  reordered by best-route ifindex.
- `last_cold_boot_seconds()` deserializes `LastBootUpTime` via
  `wmi::WMIDateTime` (a serde-aware newtype around
  `chrono::DateTime<FixedOffset>`). An earlier draft hand-parsed the
  CIM datetime format (`yyyymmddHHMMSS.mmmmmmsUUU`) — discarded after
  field-testing showed the wmi crate already converts the type at the
  COM boundary, so a raw `Option<String>` field can never see the
  format the parser expected.
- New integration test `test_json_includes_session_uptime_seconds_key`
  pins the JSON contract (key always present in `os` object, nullable
  per design — `null` on Windows when Fast Startup hibernation isn't
  active or hasn't diverged enough, and on every non-Windows platform).

## [3.11.1] - 2026-04-27

### Security
- **Migrated off the unmaintained `users` crate** to its maintained fork
  `uzers`. Clears three RustSec advisories that were flagged by `cargo audit`:
  RUSTSEC-2025-0040 (`root` appended to group listings — vulnerability with
  no upgrade available on the original crate), RUSTSEC-2023-0040
  (unmaintained), and RUSTSEC-2023-0059 (unaligned read of
  `*const *const c_char`). Drop-in API-compatible swap; the only callsite is
  `users::get_current_username()` → `uzers::get_current_username()` in
  `src/collectors/session.rs`. Unix-only dependency, so Windows is
  unaffected.

### Changed
- **MSRV bumped to Rust 1.95.0.** The GitHub Actions stable toolchain rolled to
  1.95.0 on 2026-04-14, which reclassified `std::arch::x86::__cpuid` /
  `std::arch::x86_64::__cpuid` as safe-to-call. We drop the `unsafe { … }`
  wrappers in `src/collectors/cpu.rs` and `src/collectors/platform/windows.rs`
  and pin `rust-version = "1.95"` in `Cargo.toml` so older toolchains get a
  clear error instead of a confusing E0133 build failure. Run
  `rustup update stable` before `cargo install tr-300`.
- **Self-update auto-refreshes Rust** when invoked via the cargo path
  (`tr300 --update` against a `cargo install`-placed binary). If `rustup` is
  on PATH we run `rustup update stable` first so the subsequent
  `cargo install tr-300 --force` always meets the current MSRV. Best-effort:
  no rustup → no-op, error → non-fatal. (`src/update.rs`)

### Fixed
- **CI green again on Rust 1.95.** The 1.95 toolchain promoted several lints
  to warnings that fail under our `RUSTFLAGS="-D warnings"` policy. Cleaned up
  15 sites: `clippy::collapsible_if` (×6 in `src/install/unix.rs`),
  `clippy::collapsible_match` (×1 in `src/install/windows.rs`),
  `unused_unsafe` (×4, `__cpuid` callsites), `unused_mut` (×3 in
  `src/collectors/os.rs` — refactored to `#[cfg(target_os = "windows")]`
  shadow), `clippy::unnecessary_lazy_evaluations` (×1 in
  `src/collectors/cpu.rs` — Windows-only `or_else` is now cfg-gated),
  `clippy::double_ended_iterator_last` (×1 in `src/collectors/network.rs`),
  `unused_variables` (×1 in `src/collectors/platform/linux.rs`), and
  `dead_code` (×3, gated `PS_INSTALLER` and `#[allow(dead_code)]` on two
  unused thin wrappers in `src/collectors/platform/macos.rs`). No behavior
  change.

## [3.11.0] - 2026-04-27

### Added
- **Windows BitLocker status** — new `ENCRYPTION` row in the report when readable
  on Win11 Device Encryption laptops. Renders as `BitLocker On (XTS-AES-256)` /
  `BitLocker Off`. Queries `Win32_EncryptableVolume` in the
  `ROOT\CIMV2\Security\MicrosoftVolumeEncryption` namespace. Try-and-degrade:
  works non-admin on most Win11 hosts, gracefully absent on older Win10 / domain
  configurations where the elevation footer hint covers the gap. JSON exposes
  this under `session.encryption`. (E.5 — user priority)
- **Windows last-login** now shows the actual session start instead of "Login
  tracking unavailable". Uses `WTSQuerySessionInformation(WTSLogonTime /
  WTSConnectTime)` for RDP / network logons, falling back to the boot time
  (derived from `GetTickCount64`) for local console sessions where Windows
  leaves the session timestamps at 0. (C.3)

### Changed
- **Windows OS detection** now reads `HKLM\SOFTWARE\Microsoft\Windows NT\
  CurrentVersion` directly. Detects Windows 11 by `CurrentBuild >= 22000` (the
  registry `ProductName` is frozen at "Windows 10" even on Win11) and enriches
  the version with `DisplayVersion` (e.g. `25H2`) and `UBR` (Update Build
  Revision) for kernel display like `26200.8246`. (C.1)
- **Windows architecture detection** via `IsWow64Process2`. Returns the host
  machine's architecture regardless of the running process's own architecture,
  so an x64-built binary running on a Surface Pro X correctly reports
  `aarch64 (x86_64 emulation)`. (C.2)
- **CPU frequency** on Windows now combines three sources: CPUID leaf 16h
  (silicon-rated boost on supported Intel CPUs), `CallNtPowerInformation`
  (active power-plan ceiling, including any per-core MaxMhz reflecting current
  performance state), and sysinfo's static base — using whichever is highest.
  CPUID leaf 16h is empty on Intel hybrid chips (Meteor Lake / Lunar Lake / Arrow
  Lake) where Intel zeroed it; CallNtPowerInformation reflects the user's active
  power plan, which is honest about throttling (Battery Saver users see the real
  ceiling, not the silicon max). (C.6)
- **Hypervisor detection** now reads CPUID leaf `0x40000000` (12-byte vendor
  string) for fast and reliable identification of KVM, Hyper-V, VMware,
  VirtualBox, Xen, QEMU, Parallels, ACRN, and bhyve. On Win11 with VBS
  (Virtualization-Based Security) enabled, where the kernel runs atop a thin
  Hyper-V layer on real hardware, this is disambiguated against SMBIOS
  manufacturer/model and reported as `Bare Metal (Hyper-V/VBS)` rather than
  the misleading `Hyper-V`. (C.7)

### Deferred to a follow-up PR
- C.4 (DNS+IP via `GetBestInterfaceEx` + `GetAdaptersAddresses` for VPN-aware
  default-route detection) and C.5 (Fast Startup uptime annotation via
  `HiberbootEnabled` registry + `GetTickCount64`) are split into PR #4b. The
  existing WMI-based network path and sysinfo uptime continue to work; these
  are accuracy refinements, not bug fixes.

### Internal
- New `encryption: Option<String>` field on `PlatformInfo` and `SystemInfo` —
  populated by Windows BitLocker query, reserved for future macOS FileVault
  (PR #2 A-block) and Linux LUKS (PR #3 B-block). All existing platforms
  initialize it to `None` so the cross-platform compile stays green.
- Added integration test `test_json_includes_encryption_key` (13 integration
  tests now passing).
- New manual-test matrix entries in `TESTING.md` under the v3.11.0
  verification log: live results from Windows 11 25H2 build 26200.8246
  (unelevated user session) for every changed row, plus the pending-verification
  list (Win11 ARM64, Win11 admin shell, Win11 with Device Encryption ON, real
  Hyper-V VM, KVM / VMware / VirtualBox guests).
- Per-PR documentation block (`F.1`–`F.5` from the development workflow) ran
  in full: CHANGELOG (this entry), README features list, CLAUDE.md "Windows
  accuracy patterns" arch notes with Microsoft Learn citations, Cargo.toml
  bumped 3.10.0 → 3.11.0 (minor — additive `encryption` JSON key), auto memory
  `project_tr300_overview.md` refreshed with the v3.11.0 deltas.

## [3.10.0] - 2026-04-27

### Added
- **Elevation tier scaffolding** — TR-300 now detects whether the current process is
  running with elevated privileges (Unix `euid == 0` / Windows admin token under UAC)
  and surfaces this in the JSON output and as a single-line hint at the bottom of the
  table on platforms where running with sudo/Administrator would unlock additional data
  points. The hint is shown only in full mode (never during `--fast` auto-run), on
  Linux (`Run with sudo for motherboard, BIOS, and RAM slot details`) and Windows
  (administrator BitLocker access). macOS shows no hint — there is no equivalent
  unlock on Apple platforms. (E.1, E.7)
- `--no-elevation-hint` flag to suppress the footer hint for users who find it noisy. (E.2)
- JSON `schema_version` field (initial value `1`) for forward-compatibility of
  programmatic consumers. Bumps only on breaking renames or removals; additive new keys
  do not require a bump. (D.1)
- JSON `elevated` and `elevation_unlocks_more` boolean keys. (E.8)

### Changed
- Library now exposes `tr_300::is_elevated()` and `tr_300::platform_has_elevated_data()`
  helpers for callers that want to drive their own elevation-aware UI on top of the
  collected `SystemInfo`.

### Internal
- Foundation for upcoming per-platform accuracy work (PRs #2–#5): macOS Apple Silicon
  CPU brand/frequency, Linux systemd-resolved DNS priority, Windows registry-based OS
  detection and BitLocker status, etc. No collector changes land in this release.
- **Comprehensive CI** — new `.github/workflows/ci.yml` runs on every push and PR with
  jobs for `fmt`, `clippy --all-targets --workspace -- -D warnings`, cross-platform
  `test` (Linux + macOS ARM + macOS Intel + Windows), release build smoke tests, an
  auto-run speed-budget gate (fails if `tr300 --fast` median > 1500 ms), `cargo audit`
  for dependency advisories, and a `dist plan` verification so cargo-dist regressions
  surface on PRs instead of at tag time. (CI.1, CI.3–CI.6)
- Migrated `tests/integration.rs` off the deprecated `assert_cmd::Command::cargo_bin`
  to the canonical `Command::new(env!("CARGO_BIN_EXE_tr300"))` pattern, plus added
  integration tests for the new `schema_version`, `elevated`, and
  `elevation_unlocks_more` JSON keys and the `--no-elevation-hint` / `--fast` footer
  gating. (CI.2)
- **Codified the development workflow** in `CLAUDE.md` (new "Development Workflow"
  section) and saved it as a project memory at
  `~/.claude/projects/.../memory/feedback_tr300_workflow.md`. Seven phases: plan in
  plan mode (parallel Explore + research) → upfront task tracking → sequential
  implementation → per-PR `F.1–F.6` documentation block → local gate + Codex review
  → `ci-tester` + `git-master` for push → close out. Apply for every non-trivial
  change.
- **Codex plugin enabled at project scope** via `.claude/settings.json`
  (`extraKnownMarketplaces.openai-codex` + `enabledPlugins.codex@openai-codex`) so
  cloners get the same Codex review subagent without manual setup. Added
  `.claude/settings.local.json` to `.gitignore` since it's per-machine state.

## [3.9.0] - 2026-04-12

### Added
- **Self-update command (`--update`)** — Check for and install the latest version
  directly from the command line. Automatically detects whether TR-300 was
  installed via `cargo install` or the shell/PowerShell installer and uses the
  appropriate update method. Supports `--json` output for scripted update checks.

### Fixed
- Shell installation now uses POSIX-compatible `case "$-"` syntax instead of
  bash-specific `[[ $- == *i* ]]`, fixing "command not found" errors on
  Raspberry Pi OS and other systems using dash/sh as the default shell

### Dependencies
- Added `ureq` for blocking HTTPS requests to GitHub releases API
- Added `serde_json` for parsing GitHub API responses

## [3.8.0] - 2026-03-21

### Added
- **Automatic UTF-8 locale detection with ASCII fallback** — TR-300 now checks the
  terminal's locale environment variables (`LC_ALL`, `LC_CTYPE`, `LANG`) at startup
  to determine whether the terminal supports UTF-8 encoding. If none of these variables
  indicate UTF-8 support (e.g., the locale is `C`, `POSIX`, or a non-UTF-8 encoding
  like `ISO-8859-1`), the tool automatically falls back to ASCII box-drawing characters
  (`+`, `-`, `|`, `#`, `.`) instead of Unicode (`┌`, `─`, `│`, `█`, `░`).
  - **Problem solved**: On systems like Raspberry Pi OS (Debian), the default locale is
    often `C` or `POSIX` rather than `en_US.UTF-8`. When TR-300 outputs 3-byte UTF-8
    box-drawing characters to a terminal expecting single-byte Latin-1/ISO-8859-1
    encoding, each character gets split into individual bytes and rendered as mojibake
    (garbled `â` sequences with broken table borders). This made the report completely
    unreadable on RPi, many headless Linux servers, Docker containers, minimal Debian
    installs, and SSH sessions where locale forwarding fails.
  - **How it works**: The detection checks environment variables in priority order:
    `LC_ALL` (highest override) → `LC_CTYPE` (character encoding specific) → `LANG`
    (general fallback). If the first non-empty, non-`C`/`POSIX` value contains "UTF-8"
    or "UTF8" (case-insensitive), Unicode mode is used. Otherwise, ASCII mode activates
    automatically. On Windows, UTF-8 is always assumed since the tool already calls
    `SetConsoleOutputCP(65001)` to enable UTF-8 console output.
  - **No behavior change for existing users**: Users with properly configured UTF-8
    locales (the vast majority of modern desktop Linux, macOS, and Windows systems)
    will continue to see the same Unicode table output as before.
  - **Manual override still works**: The `--ascii` flag continues to force ASCII mode
    regardless of locale detection, and users can also fix their locale with
    `export LANG=en_US.UTF-8` in their shell profile to get Unicode output.

## [3.7.0] - 2026-03-12

### Changed
- Upgraded cargo-dist from v0.30.3 to v0.31.0 (CI installer bug fixes, GitHub Actions updates)
- Table rendering now uses Unicode display width for correct alignment with CJK/emoji characters

### Fixed
- Fixed potential panic in macOS battery status when status string is empty
- Fixed thread join panics — collector failures now handled gracefully instead of crashing
- Fixed JSON output producing invalid JSON when system info contains control characters
- Fixed PowerShell legacy cleanup incorrectly counting braces inside comments

### Removed
- Removed dead code: unused `print_version()` function and `ReportBuilder` struct
- Consolidated duplicate `format_bytes()` into shared utility

### Added
- Man page generation via `clap_mangen` — build produces `man/tr300.1` automatically

### Dependencies
- Added `unicode-width` for correct Unicode display width calculation
- Added `clap_mangen` (build dependency) for man page generation

## [3.6.0] - 2026-02-22

### Added
- Auto-save markdown report to Downloads folder on manual full-mode runs
  - Generates a comprehensive `.md` file with all system info in table format
  - Only triggers on `tr300` / `report` (full mode, table output) — never on `--fast` or `--json`
  - Non-fatal: warnings go to stderr, terminal report always displays

### Dependencies
- Added `chrono` for timestamp formatting in markdown reports

## [3.5.0] - 2026-02-09

### Added
- GPU information now displays in `--fast` mode (previously skipped)
  - **Linux**: Uses existing `lspci` (~10-20ms) with `/sys/class/drm` fallback
  - **Windows**: New registry-based GPU detection via `DriverDesc` (~5-10ms, no WMI/PowerShell)
  - **macOS**: New `ioreg -rc IOGPUDevice` GPU detection (~20-40ms) with `sysctl` fallback for Apple Silicon

### Changed
- Auto-run reports (`tr300 --fast`) now include GPU rows

## [3.4.0] - 2026-02-09

### Added
- `--fast` CLI flag for sub-second startup in auto-run mode
  - Platform-aware skipping: Windows skips all WMI/PowerShell calls, macOS skips system_profiler, Linux skips almost nothing (already fast)
  - Auto-run installer now uses `tr300 --fast` for instant terminal startup
  - Manual `report` alias still runs full report
- WMI-based system information collection on Windows (replaces PowerShell subprocesses)
  - GPU, battery, Windows edition, virtualization, network info via direct WMI queries
  - CPU socket count via WMI Win32_Processor
  - PowerShell fallbacks for all WMI queries in case of WMI service issues
- Win32 API calls for display resolution (`GetSystemMetrics`) and locale (`GetUserDefaultLocaleName`)
- Registry-based PowerShell version detection (replaces spawning PowerShell subprocess)
- Parallel system information collection using `std::thread::scope`
  - All 7 collectors (OS, CPU, memory, disk, network, session, platform) run concurrently
  - CPU 200ms measurement sleep now overlaps with other collectors

### Changed
- Full report on Windows improved from ~5-7s to ~500ms (10x faster)
- Fast mode report on Windows completes in ~250ms (22x faster than original)
- macOS `system_profiler SPDisplaysDataType` called once instead of twice (GPU + resolution parsed from single call)
- Multiple `SystemInfo` fields changed to `Option<T>` for graceful fast-mode omission
- Report renderer conditionally omits rows when data was skipped in fast mode

### Dependencies
- Added `serde` (Windows only) for WMI query deserialization
- Extended `winapi` features: `sysinfoapi`, `winuser`, `winnls`

## [3.3.0] - 2026-02-03

### Added
- Interactive uninstall prompt with three options:
  1. Remove auto-run only - Removes shell profile modifications but keeps binary
  2. Uninstall TR300 entirely - Removes shell profile modifications AND the binary
  0. Cancel - Abort uninstall operation
- Complete uninstall feature removes:
  - Shell profile modifications (alias and auto-run)
  - The tr300 binary itself
  - Empty installation directory on Windows

### Changed
- `--uninstall` flag now shows interactive menu instead of immediately uninstalling
- Confirmation prompt required before complete uninstall to prevent accidental removal

## [3.2.0] - 2026-02-03

### Changed
- License changed from BSD 3-Clause to PolyForm Noncommercial 1.0.0
  - Permits noncommercial use, personal use, research, and hobby projects
  - Permits use by charitable organizations, educational institutions, public research organizations, and government agencies
  - Commercial use requires a separate license agreement

## [3.1.0] - 2026-02-03

### Added
- GPU information display - shows GPU name(s) in CPU section
  - Shows each GPU on separate row if ≤3 GPUs
  - Shows compact comma-separated list if >3 GPUs
- System architecture display (x86_64, aarch64, etc.) in OS section
- Shell name and version in session section
- Terminal emulator detection in session section
- System locale display in session section
- Battery status for laptops (percentage and charging state)

### Fixed
- DNS parsing bug on Windows - DNS servers now display on separate rows instead of being concatenated with literal `\n` string

### Changed
- Simplified table footer to single line (removed double-border)
- JSON output now includes all new fields (architecture, gpus, shell, terminal, locale, battery)

## [3.0.3] - 2026-02-03

### Changed
- Rebranded from "SHAUGHNESSY V DEVELOPMENT INC." to "QUBETX DEVELOPER TOOLS"

## [3.0.2] - 2026-02-03

### Fixed
- Fixed incorrect repository URL in Cargo.toml causing installer 404 errors
- Fixed MSI help link pointing to wrong repository

## [3.0.1] - 2026-02-03

### Added
- Running `--install` multiple times is now idempotent (removes existing TR-300 config and reinstalls fresh)

### Changed
- Installation no longer returns "already configured" - it always cleans and reinstalls to ensure consistency

## [3.0.0] - 2026-02-03

### Added
- Complete rewrite in Rust for performance and reliability
- Cross-platform support (Windows, macOS, Linux)
- Unicode box-drawing table rendering with multiple styles (single, double, rounded)
- Color-coded progress bars for resource usage
- CPU information with per-core usage tracking
- Memory and swap usage with visual indicators
- Disk/volume information with usage bars
- Network interface statistics
- Session and user information
- Platform-specific collectors for extended information
- Self-installation commands (`tr300 install` / `tr300 uninstall`)
- Configurable output width and compact mode
- Command-line flags for hiding specific sections
- cargo-dist integration for automated cross-platform releases
- Shell installer for macOS/Linux
- PowerShell installer for Windows
- NSIS installer for Windows GUI installation

### Changed
- Binary name set to `tr300`
- Output format completely redesigned with modern Unicode tables

### Removed
- Shell script implementation (replaced by native Rust)
- External dependencies on system commands

### Fixed
- Consistent cross-platform behavior
- Proper Unicode rendering on all supported terminals
- Accurate memory and disk calculations

### Security
- No external command execution for core functionality
- Safe handling of filesystem paths
