# Task #r43

Imported from Completed

- [x] **Complete the TR-300 v4.3 release through v4.3.12** - preserved the immutable failed v4.3.0 through v4.3.11 tags and private drafts, carried the narrow native Mac fixture-cleanup fix forward, and completed the no-click exact-SHA crates/native/public chain (needs #v430) (ms #v43) (owner codex) (done 2026-08-25) #r43
  - [x] Remediate and independently validate every confirmed release/privilege security finding
  - [x] Retire Mac postinstall takeover and reject standard-path managed evidence in `/Users` plus eligible local Directory Service homes and non-root target volumes before payload
  - [x] Prove receipt-aware Unix Complete uninstall safely removes exact managed ownership and fails closed on ambiguity
  - [x] Pass PR #15 exact-head local/hosted/security/native qualification, merge it, and pass exact-main CI
  - [x] Finish Apple environment-only reproof and merge removal of the temporary migration workflow
  - [x] Merge automatic post-CI OIDC publication, prove the v4.3.0 crate and `trustpub_only`, and delete the unused repository secret
  - [x] Merge hardened main into the local PR #14 branch and pass the complete local gate plus controlled benchmark
  - [x] Push the integrated candidate and pass final exact-head hosted, security, and review gates
  - [x] Merge only the accepted candidate and verify exact-main CI
  - [x] Push only v4.3.0 and preserve its fail-closed Windows-bootstrap result without moving the immutable tag
  - [x] Qualify and merge the v4.3.1 bootstrap fix, publish it through OIDC, and preserve its fail-closed Apple Bash result without moving the immutable tag
  - [x] Qualify and merge the v4.3.2 Apple Bash fix, publish it through OIDC, and preserve its fail-closed raw-sidecar result without moving the immutable tag
  - [x] Qualify and merge the v4.3.3 checksum fix, publish it through OIDC, and preserve its fail-closed raw-tar-mode result without moving the immutable tag
  - [x] Qualify and merge the v4.3.4 tar-mode fix, publish it through OIDC, and preserve its fail-closed release-manifest result without moving the immutable tag
  - [x] Qualify and merge the v4.3.5 release-manifest fix, publish it through OIDC, and preserve its correct private 24-asset draft plus fail-closed by-tag lookup result
  - [x] Qualify and merge the v4.3.6 draft-lookup fix, publish it through OIDC, and preserve its exact private 24-asset draft plus fail-closed managed-installer hash result
  - [x] Qualify and merge the v4.3.7 release-hash fix, publish it through OIDC, and preserve its exact private 24-asset draft plus fail-closed read-only downstream visibility result
  - [x] Qualify and merge the v4.3.8 private-draft-visibility fix, publish it through OIDC, and preserve its exact private 24-asset draft plus fail-closed Apple-inventory and Windows-attestation results
  - [x] Qualify and merge the v4.3.9 Apple-inventory/Windows-attestation fix, publish it through OIDC, and preserve its exact private 30-asset draft plus fail-closed Mac ordering/private-worker results
  - [x] Qualify and merge the v4.3.10 checksum/validation fix, publish it through OIDC, and preserve its exact private 30-asset draft plus fail-closed native PackageKit assertion result
  - [x] Qualify and merge the v4.3.11 native-validation fix, publish it through OIDC, and preserve its exact private 30-asset draft plus fail-closed `/Users` fixture-cleanup result
  - [x] Qualify and merge the v4.3.12 fixture-cleanup fix, publish it through OIDC, and pass the automatic private 24-to-30-to-validated-to-34 chain
  - [x] Audit public bytes, post-public updater/Linux/macOS smokes, and versionless homepage behavior

TT;DR: Completed the security hardening, independent qualification, merge,
publication, and public distribution of the TR-300 v4.3 line through v4.3.12,
fixing forward from the immutable v4.3.0
Windows-packaging, v4.3.1 Apple-system-Bash, v4.3.2 checksum, and v4.3.3
tar-mode failures plus the v4.3.4 release-manifest and v4.3.5 draft-lookup
failures, the v4.3.6 managed-installer hash-lookup failure, the v4.3.7
read-only downstream private-draft-visibility failure, the v4.3.8 Apple
inventory plus Windows attestation-token failures, and the later v4.3.9/
v4.3.10 and v4.3.11 pre-public validation failures.

## Why

The corrected v4.3.0 product candidate passed its original local and hosted PR
gates, but release review identified privileged-installer, credential-custody,
and publication-provenance controls that must be repaired before the candidate
can become a full release. The operator explicitly authorized the complete
repair, merge, publication, release, and deployment campaign.

## Scope

In scope: release-chain and privileged-installer hardening; independent review
and security scanning; Apple and crates.io credential cutovers; reconciliation
of hardened `main` into PR #14; exact-main CI and crates publication; the
immutable failed v4.3.0 through v4.3.11 tags plus one v4.3.12 fix-forward tag; private draft
assembly; native Windows and macOS acceptance; public-byte audit; post-public
updater/Linux/macOS smokes; homepage deployment; and release ledger closure.

AMD64 Linux laptop, Raspberry Pi, and other physical gates remain independent.
Authorization never substitutes for evidence, and unavailable physical proof
must remain open rather than inferred.

## Plan

1. Land the release-chain hardening through protected PR #15.
2. Complete Apple environment-only and crates.io OIDC-only cutovers, including
   legacy credential and temporary bootstrap removal.
3. Reconcile hardened `main` into PR #14 and repeat exact-head local, hosted,
   security, performance, and reachable-hardware qualification.
4. Merge the accepted exact SHA so the main push starts CI and the registry-uncredentialed
   crates waiter; publish through OIDC only after it proves that exact CI run.
5. Preserve failed immutable `v4.3.0` through `v4.3.11`; create only `v4.3.12` after
   its exact-main CI/OIDC and native Apple staging proof, and keep the
   GitHub Release private through the exact
   24-to-30-to-validated-to-34 asset chain, and publish only from the macOS
   finalizer after Windows and native Apple acceptance.
6. Audit immutable public bytes and complete post-public smokes before deploying
   the homepage and closing the release ledger.

## Impact

This task is authorized to merge code, change protected hosted credentials,
publish immutable crates/release assets, and deploy the public homepage. Each
irreversible boundary remains sequenced behind its own exact-source evidence.

## Acceptance

**Functional bar:** the v4.3 product line is completely distributed through
one accepted, exact-SHA-qualified v4.3.12 fix-forward without moving v4.3.0
through v4.3.11.

**Evidence bar:** every release, native package, credential, signature/notary,
public-byte, updater, and required physical gate is recorded independently.

**Gate ownership:** the operator owns authority; repository policy owns exact
SHA, credential-custody, native, and distribution acceptance.

## Verification

- [x] Operator explicitly authorizes merge and release execution
- [x] Every confirmed release/privilege security finding is fixed and rescanned
- [x] Pre-tag direct Mac PKG fixture acceptance: contains only preinstall
  policy, rejects standard-path
  managed evidence (`~/.cargo/bin/tr300` and
  `~/.config/tr300/tr300-receipt.json`) in every `/Users` home, including
  dot-prefixed unregistered residue, plus all eligible local Directory Service
  homes; fails closed on abnormal or unlistable fixed-path parents; rejects
  non-root target volumes before payload independent of launch environment; and
  passes Intel/ARM rejection plus
  checksum-bound public-v4.2.2-managed refresh and clean/native transition gates
- [x] Receipt-aware Unix Complete uninstall safely removes an exact managed binary/receipt pair and fails closed on ambiguous ownership
- [x] PR #15 passes local, hosted, security, and native hardening gates and merges
- [x] Hardened `main` is integrated locally through `4e962b6`; source/test head
  `8471d95` passes the complete local gate, benchmark, and independent review
- [x] Apple credentials exist only in `apple-signing`; native ARM/Intel proof passes; repository copies, migration token, and temporary workflow are removed
- [x] Automatic crates.io OIDC and `trustpub_only` pass for v4.3.0; the unused repository secret is removed and ambiguously named account tokens are preserved
- [x] PR #14 passes final exact-head local/hosted/security/performance/review qualification
- [x] Accepted v4.3 candidate merges as `2f997d2` and exact-main CI `32766014047` passes all 19 jobs
- [x] The final release-source merge automatically publishes exact v4.3.0 crate bytes with trusted provenance
- [x] The single immutable `v4.3.0` tag fails closed before draft creation on the deterministic Windows cargo-dist hard-link guard
- [x] The reviewed v4.3.1 Windows fix passes exact-main CI/OIDC and native preflight, then its immutable tag fails closed before draft creation on Apple system-Bash incompatibility
- [x] The reviewed v4.3.2 Apple Bash fix passes exact-main CI/OIDC and native preflight, then its immutable tag fails closed before credential use on the raw cargo-dist two-LF sidecar contract
- [x] The reviewed v4.3.3 checksum fix passes exact-main CI/OIDC and native preflight, then its immutable tag fails closed before credential use on the producer's full POSIX tar modes
- [x] The reviewed v4.3.4 tar-mode fix passes exact-main CI/OIDC and native preflight, then its immutable tag fails closed during uncredentialed release-manifest preparation before draft creation
- [x] The reviewed v4.3.5 release-manifest fix passes exact-main CI/OIDC and native preflight, then its immutable tag creates the correct private 24-asset draft and fails closed when by-tag verification cannot see drafts
- [x] The reviewed v4.3.6 draft-lookup fix passes exact-main CI/OIDC and native preflight, then its immutable tag creates the correct private 24-asset draft and fails closed on the managed-installer checksum-record mismatch
- [x] The reviewed v4.3.7 release-hash fix passes exact-main CI/OIDC and native preflight, then its immutable tag creates exact private 24-asset draft `376309349` and fails closed when read-only Windows/macOS downstream tokens without push access cannot see drafts
- [x] The reviewed v4.3.8 private-draft-visibility fix passes exact-main CI/OIDC and native preflight, then its immutable tag creates exact private 24-asset draft `376357745`; macOS fails closed on six-file producer versus four-file consumer inventory parity and Windows fails closed when the Inno attestation step lacks `GH_TOKEN`
- [x] The reviewed v4.3.9 Apple-inventory/Windows-attestation fix passes exact-main CI/OIDC and native preflight, then preserves its exact private 30-asset draft after the Mac ordering and private-worker validation stops
- [x] The reviewed v4.3.10 checksum/validation fix passes exact-main CI/OIDC and native preflight, then preserves exact private 30-asset draft `376446284` after both native Mac jobs stop on the PackageKit message assertion
- [x] The reviewed v4.3.11 native-validation fix passes exact-main CI/OIDC and native preflight, preserves exact private 30-asset draft `376514152`, and fails closed only on unprivileged removal of its test fixture from root-owned `/Users`
- [x] The reviewed v4.3.12 fixture-cleanup fix passes exact-main CI/OIDC and native preflight, and its new tag completes the private 24-to-30-to-validated-to-34 release chain
- [x] Public artifacts, post-public smokes, versionless homepage behavior, and final ledger are audited

## Status

Completed 2026-08-25 at exact source/tag
`19246b76f39c53340e6be62a332cedca9bca766c`. Release-chain hardening head
`8ea060fb322e7b153c8f1804741107a5333047dd` passed the complete local, hosted,
security, and native PackageKit gates before PR #15 merged as `1ffb0cc`. PR #14
final head `8f5919b` passed its complete local, hosted, security, review, and
benchmark qualification before merge as
`2f997d2e1a1dac764ca170abd0c227264858a8c9`; exact-main CI `32766014047`
passed all 19 jobs. PR #17 later merged the supported automatic main-push OIDC
publisher as `c788029d`; exact-main CI `32794371259` and automatic crates run
`32794371283` published exact unyanked v4.3.0 with `trustpub_only`. Immutable
tag `v4.3.0` remains at that SHA. Release `32795846831` failed before draft
creation because the official cargo-dist installer deliberately hard-links
`dist.exe` and `cargo-dist.exe`, while the new guard rejected every nonempty
`LinkType`.

PR #18 exact head `497963675d8a4fe08b34cc649ab55b02bbc1c9c2` repaired that
Windows boundary and passed all 20 hosted CI jobs in `32799513518`, Release plan
`32799513464`, independent review, and every review thread. It merged as exact
main source `07e0e3ae265eb70856eb5ee0602beb11850ea00d`; exact-main CI
`32800131846`, automatic trusted-OIDC crates run `32800131893`, and native
Intel/Apple Silicon credential preflight `32800830054` passed. Crates.io serves
exact unyanked v4.3.1 with `trustpub_only`, and immutable tag `v4.3.1` remains
at that SHA. Release `32800944635` built all six targets, then both fresh Apple
signer jobs failed before signing, upload, hosting, or draft creation because
macOS system Bash 3.2 does not support their Bash-4-only `declare -A` and
`mapfile` staging constructs. PR #19 then merged the Apple Bash fix as
`c246ded2`; exact-main CI, automatic OIDC v4.3.2 publication, and native
preflight passed, but immutable Release `32810420213` exposed cargo-dist's
two-LF raw checksum sidecars before credential use or draft creation. No failed
tag may move, be deleted, or be reused. PR #20 exact head `a0d6edf` passed all
20 CI jobs in `32813881136`, Release plan `32813881154`, and independent
review before merge as `cf1ac838`. Exact-main CI `32814328977`, automatic
trusted-OIDC v4.3.3 publication `32814329178`, and native preflight
`32815263338` passed. Immutable Release `32815338720` built all six targets,
then both Apple signers rejected cargo-dist's safe full POSIX tar modes before
credential use or draft creation. PR #21 exact head `a631e971` passed CI
`32819974330` and Release plan `32819974234` before merge as exact
`ed22545e444f968296d5a34cbc27a0a205e92ae0`. Exact-main CI `32820725614`,
automatic trusted-OIDC v4.3.4 publication `32820725583`, and native preflight
`32821497928` passed; crates.io serves unyanked v4.3.4 with checksum
`b74d1aec64b44f5f7f56d284dcb89dd44f1d6b2aa18400e49adb2acb27cbd304`.
Immutable Release `32821575317` passed its plan, all six builds, both Apple
signer/notary jobs, and global artifacts, then uncredentialed 24-asset
preparation failed when jq indexed a boolean as the plan manifest. Host and
every downstream workflow skipped; no draft exists. PR #22 exact head
`f9aac4f7` passed CI `32823394621` and Release plan `32823394660` before merge
as exact `42879b4af0699148aea46a841e76aa5fc1673786`. Exact-main CI
`32823922777`, automatic trusted-OIDC v4.3.5 publication `32823922726`, and
native preflight `32824834401` passed; crates.io serves unyanked v4.3.5 with
checksum `a5facb0b31419f128e85f74c8636bf134388212b68937bf795bf498924c99032`.
Immutable Release `32824925889` created correct private 24-asset draft
`376242296`, then host verification failed because GitHub's by-tag endpoint
returns 404 for drafts. Announcement and every downstream workflow skipped;
the draft remains private. PR #23 exact head `ebb4f76a` passed Release plan
`32829236145` and CI `32829236226`, then merged as exact `9ab392f4`.
Exact-main CI `32830286853`, automatic trusted-OIDC v4.3.6 publication
`32830286932`, and native preflight `32830369613` passed; crates.io serves
unyanked v4.3.6 with checksum
`4ebfb22c54355c489f48f79aa5a6bd5a72f3fc0a7285201885957081ce1bd427`.
Immutable Release `32831292249` passed all builds, signers, global assembly,
and preparation. Host job `97751759346` created exact private 24-asset draft
`376283574`, then failed because the managed-installer checksum lookup expected
`*tr300-installer.sh` while default `sha256sum` writes `tr300-installer.sh`.
Announcement and every downstream workflow skipped; the draft remains private.
PR #24 exact head `eebce78c` passed Release plan `32833632174` and all 20 CI
jobs in `32833632116`, then merged as exact
`b9aa12850720b49c120c6465cefd094a843c5fc4`. Exact-main CI
`32834399658`, automatic trusted-OIDC v4.3.7 publication `32834399800`, and
native preflight `32835377627` passed. Release `32835470143` passed all 13 jobs
and created exact private 24-asset draft `376309349`. Windows run
`32835918254` and macOS run `32835918239` then failed before downstream build/
publication because their read-only tokens lack push access and GitHub omitted
the private draft from their authenticated release collections. The draft
remains private. PR #25 then merged the v4.3.8 repair as exact
`0b726a854666ed73e42fda675645a097fa887824`; exact-main CI `32842065507`
passed 20/20, automatic trusted-OIDC run `32842065501` published unyanked
v4.3.8 with checksum
`f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`,
and native preflight `32842865442` passed. Release `32842969776` passed all 13
jobs and created exact private draft `376357745` with 24 assets. macOS run
`32843468883` failed in uncredentialed prepare job `97787965884` because the
trusted freezer emitted six intended Apple/source files while the consumer
required four. Windows run `32843468892` failed in build job `97787896541`
because `gh release verify-asset` in the pinned Inno Setup step had no
`GH_TOKEN`. Both publishers skipped, the draft stayed private at 24 assets,
and nothing became public. v4.3.9 later reached an exact private 30-asset draft
before the Mac ordering and private-worker test defects stopped publication.
v4.3.10 repaired those defects and reached exact private 30-asset draft
`376446284`; native Mac validation then stopped only on its PackageKit message
assertion. PR #28 repaired that exact harness boundary. v4.3.11 reached exact
private 30-asset draft `376514152`, passed signing/notarization and the real
managed-install rejection, then stopped only on unprivileged fixture cleanup
under root-owned `/Users`. v4.3.12 then repaired only that fixture cleanup and
completed exact-main CI `32869031682`, trusted-OIDC publication `32869029189`,
native preflight `32869891315`, Release `32869971805`, Windows assembly
`32870555353`, private Windows validation `32870926989`, macOS finalization
`32870555348`, and post-public validation `32871841072`. Public release
`376540890` contains exactly 34 nonempty digest-bearing assets and is `latest`.

## Activity

- 2026-08-23 — operator granted full autonomous authority for hardening, merge,
  publication, release, and deployment; began release-chain repair before any
  v4.3 publication (agent: codex)
- 2026-08-23 — #v430 completed the original corrected-candidate local/hosted
  gates and resolved all four review threads without merging; those results are
  retained as historical evidence, not qualification of the later integrated
  release SHA (agent: codex)
- 2026-08-23 — independent red-team review identified the Apple same-runner
  signing boundary and long-lived crates token exposure, expanding hardening to
  fresh no-checkout credential jobs over fixed prevalidated artifacts
  (agent: codex)
- 2026-08-24 — committed four focused hardening changes, opened PR #15, passed
  the complete locked local gate, and sealed the first exact-range security
  scan with no reportable vulnerability (agent: codex)
- 2026-08-24 — hosted validation exposed default actionlint warnings and nine
  CI checkouts with persisted credentials. Commit `0caa19d` repaired both; all
  17 workflow checkouts now use the reviewed immutable action with credential
  persistence disabled (agent: codex)
- 2026-08-24 — documentation/state review caught premature Apple environment-
  only wording, imprecise “tokenless” wording for read-only GitHub authorization,
  and the absent active release task. All three are release-blocking until the
  tracked fixes and exact-head revalidation pass (agent: codex)
- 2026-08-24 — exact hosted logs exposed a stale release-path guard, a macOS
  `/bin/true` portability defect, a Linux commit-signal fixture edge, and a
  reproducible concurrent `ReplaceFileW` rollback. Commit `c3338cc` repairs all
  four without weakening custody or metadata guarantees; the unpatched Windows
  race failed within 6–20 iterations, while the corrected transaction passed
  500 consecutive stress iterations plus all 171 unit and 19 integration tests
  (agent: codex)
- 2026-08-24 — the Windows installer gate established that the authenticated
  Inno Setup 6.7.3 `ISCC.exe` intentionally exposes `0.0.0.0` through both
  Windows version-resource fields. Commit `2fba9ba` retains the exact installer
  byte count, SHA-256, GitHub release attestation, and Pyrsys Authenticode
  checks, then uses the authenticated compiler's preprocessor to require exact
  `Ver == EncodeVer(6, 7, 3)` before it can compile repository input. The signed
  6.7.3 compiler passed the positive probe, a 6.7.2 expectation failed closed,
  and the PowerShell parser plus release-provenance fixture passed (agent: codex)
- 2026-08-24 — exact-head hosted run `32708557320` passed the complete Windows
  installer gate (including the authenticated 6.7.3 compiler proof), both Linux
  rollback fixtures, all release builds, Rust tests, audit, cargo-dist, and
  speed gates. It exposed two remaining blockers: four intentionally literal
  release-custody strings lacked scoped ShellCheck `SC2016` annotations, and
  the real-PKG rollback fixture failed after Installer's expected postinstall
  rejection on both native Mac architectures without identifying the failed
  postcondition. Added exact actionlint/ShellCheck coverage plus bounded native
  Installer and assertion diagnostics before the next hosted rerun (agent: codex)
- 2026-08-24 — exact-head hosted run `32710504501` passed workflow validation,
  formatting, clippy, all Linux/Windows tests and release builds, audit,
  cargo-dist, Windows installer custody, and every speed gate at `dae0857`.
  Native Apple Silicon and Intel both returned Installer Code 112 for the
  deliberate postinstall failure, restored the managed binary/receipt exactly,
  and then proved the native payload remained. Because Apple Installer does not
  make that cross-phase operation atomic, automatic managed-to-PKG takeover is
  withdrawn for v4.3. The selected repair is a scoped-home, non-mutating
  preinstall refusal with no postinstall/helper, plus a supported managed-
  installer refresh -> receipt-aware Complete uninstall -> PKG sequence. Native
  upgrade/repair and PKG-to-managed takeover remain required (agent: codex)
- 2026-08-24 — replaced the abandoned Mac postinstall transaction with a
  non-mutating preinstall that scans standard managed binary/receipt paths in
  every `/Users` home, including dot-prefixed unregistered residue, plus all
  eligible local Directory Service homes; enumerates the fixed standard-path
  parents non-recursively and fails closed when they are abnormal or unlistable;
  rejects non-root target volumes; and leaves offline-home recovery fail-closed. Added
  receipt-aware Unix Complete uninstall with confirmation-bound binary/profile
  identity plans, no-clobber staging and rollback, race-safe profile cleanup,
  exact managed receipt removal, and independent adversarial regression review.
  The implementation is committed as `4be2f78` and `015ea73`; the frozen
  pre-commit tree passed the complete Windows-local Rust gate, executable
  provenance fixtures, workflow and shell static checks, managed-installer
  transaction fixtures, and independent final review. Exact-head hosted/native
  qualification remains required before any merge or release boundary
  (agent: codex)
- 2026-08-24 — committed project-state reconciliation as `7000146` and bound
  both prepared Release Apple archives to the exact canonical signed artifacts
  in source custody as `d5c0ce7`. A valid-but-byte-divergent executable archive
  fixture proves the comparison fails closed before publication (agent: codex)
- 2026-08-24 — commit `5d23296` replaces the stale publisher mock with the full
  extracted 30-to-34 asset finalizer. The fixture exposed and repaired three
  Bash `BASH_REMATCH` lifetime defects in macOS and Windows byte verification,
  then added exact jq-filter matching, complete read/mutation classification,
  one exact four-file upload plus visibility-only PATCH, stale-attempt,
  manifest/draft-divergence, artifact-replacement, destination-collision,
  rejected-path deletion, and quoted-string-fidelity regressions. The complete
  provenance suite and two independent reviews passed the exact frozen diff;
  exact-commit local and hosted/native gates remain open (agent: codex)
- 2026-08-24 — commits `76ff364`, `7ede36d`, and `4b33b73` sealed final
  publisher evidence, repaired the hosted ShellCheck trap false positive, and
  corrected exact non-recursive cleanup of root-owned `/Users` fixture roots.
  The new exact-head run passed every non-native gate but both macOS jobs then
  exposed a later silent component-PKG assertion. Independent timing,
  PackageKit-semantics, and observability reviews retained the preinstall
  payload/receipt contract and selected one instrumented rerun: rejecting
  installer calls now request detailed logs, the first case must prove its
  exact managed-owner cause, and any remaining failure reports its phase,
  command, and bounded allowlisted log before cleanup (agent: codex)
- 2026-08-24 — commit `004fbe7` passed the complete exact-head local gate,
  three independent observability/PackageKit reviews, and a fourth complete
  zero-finding security scan before push. Hosted run `32756262672` then proved
  the new handler and isolated Apple Silicon's failure to the first causal-log
  grep: PackageKit identifies its packaged `./preinstall` as Code 112 but does
  not expose script stderr through `installer -dumplog`. The pending paired
  oracle asserts the byte-identical extracted script's exact state-specific
  reason, the real package's `./preinstall` failure, all no-mutation invariants,
  and the same package's clean success without relying on global install-log
  timing (agent: codex)
- 2026-08-24 — corrective head `8ea060f` passed the complete local gate, the
  fifth sealed zero-finding security scan, all 19 jobs/26 PR checks in CI
  `32758484378`, release plan `32758484335`, and both native PackageKit fixture
  jobs. PR #15 merged as `1ffb0cc`; exact-main CI `32759430269` then passed all
  19 jobs. Began reconciling PR #14; no crate, tag, GitHub Release, credential
  deletion, or deployment occurred at this boundary (agent: codex)
- 2026-08-24 — integrated hardened `main` through merge `4e962b6`, added the
  final collector/render regression set at `8471d95`, passed the complete local
  gate and Linux/macOS cross-target checks, and measured 5146.9 ms versus
  2120.2 ms full medians (58.8%, 2.43×) plus 257.3 ms versus 260.4 ms fast
  medians (+1.2%, no gain claim). Three independent reviews found no source or
  release-security P0–P3 issue and identified only corrected ledger state; PR
  push/hosted checks remain next (agent: codex)
- 2026-08-24 — after PR #14 merged and exact-main CI passed, completed the
  one-time crates.io trusted-OIDC and Apple environment cutovers, removed the
  temporary Apple migration path, and restored the requested steady-state
  automation: reviewed PR -> main-push publisher waiting for exact CI ->
  automatic crate publication -> one explicit stable tag -> automatic
  private/native/public artifact chain. The release-source diff passed fmt, locked warnings-denied
  Clippy, 185 library plus 22 integration tests, locked release build, RustSec,
  ShellCheck, both Windows and shell managed-installer transaction fixtures,
  Actionlint, the complete provenance fixture suite, runtime format smokes, and
  two independent no-click workflow reviews with no finding (agent: codex)
- 2026-08-24 — PR #16 exact head `57b2597` passed all 19 CI jobs plus release
  planning and merged as `75e7092`; exact-main CI `32791121107` again passed
  19/19. The no-click crates run `32791618652` started automatically and its
  exact-SHA validator passed, but crates.io returned HTTP 400 before issuing a
  crates.io publish token because trusted publishing rejects the `workflow_run` event. No crate
  or tag exists. Fix-forward keeps the automatic contract with a supported
  `push` trigger and gates OIDC behind a bounded, re-fetched exact-CI proof
  (agent: codex)
- 2026-08-24 — PR #17 merged the supported automatic push publisher as
  `c788029d`; exact-main CI `32794371259` attempt 2 passed and automatic crates
  run `32794371283` attempt 2 published unyanked v4.3.0 through trusted OIDC.
  Crates.io reports `trustpub_only=true` and provenance back to the exact main
  SHA. The unused GitHub `CARGO_REGISTRY_TOKEN` secret was deleted; several
  account tokens have ambiguous cross-project names, so none was revoked.
  Fresh native Intel/ARM identity preflight `32795757823` passed with all
  build/publication work skipped (agent: codex)
- 2026-08-24 — pushed immutable tag `v4.3.0` at `c788029d`. Release run
  `32795846831` stopped before creating any draft: the pinned official
  cargo-dist installer completed, then its normal `dist.exe`/`cargo-dist.exe`
  hard link was rejected by the new generic `LinkType` guard. Independent
  diagnosis proved an unchanged rerun cannot pass and all same-tag recovery
  paths correctly require a successful source run. Began v4.3.1 fix-forward
  with a shared pinned bootstrap, a reparse-point-specific guard, and an exact
  Windows Server 2022 CI rehearsal (agent: codex)
- 2026-08-24 — PR #18 exact head `4979636` passed all 20 CI jobs in
  `32799513518`, Release plan `32799513464`, independent review, and every
  review thread before merge as exact main source `07e0e3ae`. Exact-main CI
  `32800131846`, automatic trusted-OIDC crates publication `32800131893`, and
  native Intel/ARM credential preflight `32800830054` passed; crates.io serves
  exact unyanked v4.3.1 with `trustpub_only` (agent: codex)
- 2026-08-24 — pushed immutable tag `v4.3.1` at `07e0e3ae`. Release
  `32800944635` built all six targets, then fresh Apple jobs `97662081638` and
  `97662081687` failed before signing or upload because macOS system Bash 3.2
  rejected Bash-4-only `declare -A`; downstream hosting and supplement jobs
  skipped and no draft exists. Began v4.3.2 fix-forward for the signer and
  latent downstream `mapfile`/associative-array paths, with pre-tag native Bash
  syntax and exact staging fixtures (agent: codex)
- 2026-08-25 — PR #19 exact head `8b78d6d` passed every local/hosted gate and
  native Intel/ARM Bash 3.2 staging, then merged as `c246ded2`. Exact-main CI
  `32809616793`, automatic trusted-OIDC publication `32809616807`, and native
  preflight `32810343902` passed; crates.io serves unyanked v4.3.2 with exact
  checksum/provenance (agent: codex)
- 2026-08-25 — immutable tag `v4.3.2` triggered Release `32810420213`; all six
  platform builds passed, then both Apple signers failed before credential use
  because pinned cargo-dist 0.31.0 emits valid `LF LF` raw sidecars while the
  new guard modeled one LF. No signing, draft, or downstream publication
  occurred. Began v4.3.3 with byte-exact producer validation, complete-set
  validation before sidecar/aggregate canonicalization, and extracted-workflow
  fixtures covering malformed endings and no-mutation rejection (agent: codex)
- 2026-08-25 — the v4.3.3 candidate tree passed locked fmt, warnings-denied
  Clippy, 185 unit plus 22 integration tests, release build, 39-file package and
  publish dry-run, RustSec audit, cargo-dist plan, full/focused provenance,
  actionlint structure, direct ShellCheck/Bash syntax, and fast/full table,
  JSON, and ASCII smokes. Sample Windows fast/full table times were 236.1 ms
  and 2108.5 ms; CPU temperature stayed null and the 53 °C NVIDIA reading
  matched direct `nvidia-smi`. Independent reviews found no workflow blocker
  after stale release-state guidance was corrected (agent: codex)
- 2026-08-25 — PR #20 exact head `a0d6edf` passed 20/20 CI, Release plan, and
  independent workflow/test/state review before merge as `cf1ac838`. Exact-main
  CI `32814328977`, automatic trusted-OIDC crates run `32814329178`, and native
  Intel/ARM preflight `32815263338` passed; crates.io serves exact unyanked
  v4.3.3. Immutable tag `v4.3.3` then triggered Release `32815338720`; all six
  builds passed, both raw sidecars validated, and both signers stopped before
  credential use because their tar validator accepted only permission bits
  while cargo-dist preserved matching POSIX file-type bits. No draft or
  downstream publication occurred (agent: codex)
- 2026-08-25 — began v4.3.4 with exact raw-mode allowlists in both Apple
  extraction boundaries. Downloaded ARM/Intel artifacts and pinned cargo-dist
  source independently confirmed root `040755`, binary `0100755`, and docs
  `0100644`; extracted-workflow fixtures reproduce those bytes, retain portable
  permission-only compatibility, and reject type mismatch, setuid, symlink,
  and hardlink inputs (agent: codex)
- 2026-08-25 — PR #21 passed exact-head CI/release-plan review and merged as
  `ed22545e`; exact-main CI, automatic trusted-OIDC v4.3.4 publication, and
  native Intel/ARM preflight passed. Release `32821575317` passed every build,
  both Apple signer/notary jobs, and global artifacts, then failed closed before
  upload when the uncredentialed metadata predicate indexed a boolean instead
  of preserving the cargo-dist plan object. No draft exists; began v4.3.5 on
  `codex/v4.3.5-preserve-release-manifest` (agent: codex)
- 2026-08-25 — PR #22 passed exact-head CI/release-plan review and merged as
  `42879b4a`; exact-main CI, automatic trusted-OIDC v4.3.5 publication, and
  native Intel/ARM preflight passed. Release `32824925889` created correct
  private 24-asset draft `376242296`, then failed closed when host verification
  queried the public by-tag endpoint, which returns 404 for drafts. Downstream
  workflows skipped and the draft remains private; began v4.3.6 on
  `codex/v4.3.6-draft-release-lookup` (agent: codex)
- 2026-08-25 — PR #23 passed exact-head CI/release-plan review and merged as
  `9ab392f4`; exact-main CI, automatic trusted-OIDC v4.3.6 publication, and
  native Intel/ARM preflight passed. Release `32831292249` created exact private
  24-asset draft `376283574`, then failed closed when the managed-installer
  checksum lookup expected a binary-mode filename marker absent from default
  `sha256sum` output. Downstream workflows skipped and the draft remains
  private; began v4.3.7 on `codex/v4.3.7-release-hash-fix` (agent: codex)
- 2026-08-25 — PR #24 exact head `eebce78c` passed 20/20 CI and Release plan,
  merged as `b9aa12850720b49c120c6465cefd094a843c5fc4`, and passed exact-main CI,
  automatic trusted-OIDC v4.3.7 publication, and native preflight. Release
  `32835470143` passed all 13 jobs
  and created exact private 24-asset draft `376309349`; Windows
  `32835918254` and macOS `32835918239` then failed closed before downstream
  build/publication because read-only tokens without push access cannot see
  GitHub draft releases. The draft remains private; began v4.3.8 on
  `codex/v4.3.8-private-draft-visibility` (agent: codex)
- 2026-08-25 — the working v4.3.8 branch now contains the private-draft
  visibility/custody implementation and executable regression coverage for
  review. Formatting, locked Clippy/tests/release build, RustSec audit,
  cargo-dist plan, executable provenance/managed-installer fixtures,
  ShellCheck, changed-workflow actionlint, diff hygiene, and an isolated raw
  v4.3.7 installer probe passed. Fast/full table/JSON and ASCII smokes passed;
  the seven-run full benchmark remained below 2.5 seconds and 59.2% faster than
  installed v4.2.2, while the 11-run fast result was +0.4% and carries no gain
  claim. NVIDIA matched direct evidence within 1 C and Windows CPU stayed
  `null`. Full actionlint and package/publish dry-runs were still open; hosted
  qualification, merge, OIDC publication, the fresh tag chain, public-byte
  acceptance, deployment, and physical gates also remain open. This is not a
  publication or completed-fix claim (agent: codex)
- 2026-08-25 — PR #25 merged exact v4.3.8 source
  `0b726a854666ed73e42fda675645a097fa887824`; exact-main CI passed 20/20,
  automatic trusted-OIDC publication and native preflight passed, and Release
  `32842969776` passed 13/13 before creating exact private 24-asset draft
  `376357745`. macOS `32843468883` then failed deterministically in prepare job
  `97787965884` on six-file freezer/four-file consumer inventory parity, while
  Windows `32843468892` failed in build job `97787896541` because pinned Inno
  Setup attestation verification lacked `GH_TOKEN`. Both publishers skipped,
  nothing became public, and v4.3.9 began on
  `codex/v4.3.9-apple-custody-inventory` as the narrow two-contract fix-forward
  (agent: codex)
- 2026-08-25 — the v4.3.9 working tree aligned the Apple freezer/consumer on
  one exact six-file inventory and restored read-only `github.token` only to
  the pinned Inno `gh release verify-asset` step, then removed and verified
  removal of `GH_TOKEN` before launching the third-party installer.
  Formatting, warnings-denied Clippy, 185 unit tests, 22 integration tests,
  the doc test, release build,
  39-file package inventory, locked publish dry-run, RustSec audit, cargo-dist
  plan, actionlint, ShellCheck (including the exact PKG `PREINSTALL`), both
  PowerShell hosts plus shell managed-installer transactions, Apple staging
  compatibility, and the full executable provenance suite passed. Live release
  smokes reported v4.3.9, parsed full/fast JSON, preserved Windows CPU `null`,
  and measured NVIDIA 52 C versus direct 53 C. Independent review corrected
  exact-command, stage-timing, and comment-scope claims, added workflow-level
  token coverage, and then exposed the child-process token inheritance now
  repaired by the scrub/order regression. PR #26, exact-main CI/OIDC, native
  preflight, Release 13/13, and Windows assembly later passed; exact draft
  `376401700` reached 30 assets. macOS `32850002313` stopped before credential
  use on locale-sensitive checksum-name ordering. Private Windows validation
  `32850359079` passed every other case but invoked the production Global
  worker before its anonymous exact-tag URL existed, so proof attestation and
  publication skipped (agent: codex)
- 2026-08-25 — v4.3.10 began on `codex/v4.3.10-private-gate-fixes` with an exact
  order-independent Mac checksum-manifest parser and executable permutations/
  malformed cases. Private Windows Global repair now reuses frozen installer
  bytes; the network-backed worker runs only in automatic public validation,
  with GitHub tokens removed from its process and all ownership checks repeated
  after repair. No product behavior or release architecture is expanded
  (agent: codex)
- 2026-08-25 — v4.3.10 exact-main CI `32854836544`, OIDC publication
  `32854836651`, native preflight `32855676983`, Release `32855768841`,
  Windows Installers `32856291489`, and private validation `32856682126`
  passed; draft `376446284` reached 30 assets. macOS `32856291645` signed and
  notarized both artifacts, then both native jobs stopped only because
  PackageKit summarized preinstall stderr. PR #28 repaired that one assertion,
  passed exact-head CI `32859056143`, merged as `e55c71b`, and exact-main CI
  `32859831814` passed. Protected recovery `32860673370` correctly refused the
  old source/main mismatch. v4.3.11 is the metadata-only fix-forward; no
  product behavior, installer policy, or release architecture changes
  (agent: codex)
- 2026-08-25 — v4.3.11 release metadata and ledgers were synchronized on
  `codex/v4.3.11-release`. The complete local release gate passed: fmt,
  warnings-denied Clippy, 185 unit and 22 integration tests, 39-file package,
  locked dry-run, release build, RustSec audit, cargo-dist plan, structural
  actionlint, standalone/extracted-preinstall ShellCheck, all Bash/PowerShell
  managed-installer fixtures, both pinned-Inno parsers, and the executable
  provenance suite. Release smokes reported v4.3.11, 259.6 ms fast and
  2119.2 ms full JSON, Windows CPU `null`, and NVIDIA 52 C matching direct
  `nvidia-smi` (agent: codex)
- 2026-08-25 — v4.3.11 passed PR #29, exact-main CI `32864501691`, automatic
  trusted-OIDC publication `32864502146`, native preflight `32865435959`,
  Release `32865635948`, and Windows assembly `32866237615`; draft
  `376514152` reached 30 assets and private validation `32866624445` passed.
  macOS `32866237569` signed/notarized both
  artifacts and passed the managed-install rejection, then both native jobs
  stopped only because the harness lacked privilege to unlink its exact
  fixture from root-owned `/Users`. v4.3.12 changes only that cleanup and its
  regression contract; product behavior and installer policy remain unchanged
  (agent: codex)
- 2026-08-25 — PR #30 exact head `7fe751f8` passed all 20 CI jobs and the
  Release plan, then merged as exact source/tag `19246b76`. v4.3.12 completed
  exact-main CI/OIDC, native preflight, the private 24-to-30 asset chain,
  private Windows validation, signed/notarized native Intel/Apple Silicon
  lifecycles, exact 34-asset publication, public smokes, and post-public
  Windows/updater validation. The live homepage already uses versionless
  `releases/latest` links, so no source deployment was required (agent: codex)
