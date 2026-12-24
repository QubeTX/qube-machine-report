# Tasks

## Backlog

## To-Do

- [ ] **Validate TR-300 on the AMD64 Linux laptop** - full/fast reports, shell/Cargo update preservation, permissions, networking, and graceful optional probes (ms #hw4) #amd
- [ ] **Validate TR-300 on Raspberry Pi 4 ARM64** - native ARM asset, full/fast reports, shell/Cargo updates, permissions, networking, and graceful optional probes (ms #hw4) #pi4
- [ ] **Complete the Alienware Global MSI v4.1.3 → v4.2.2 UAC update** - approve the same-channel transaction, then reprove one Program Files owner, registry/PATH, cleanup, JSON, functionality, and hardware (needs #v42) (ms #hw4) #w422

## Active

## Done
- [x] **Keep task tracking in the background until the board is requested** (owner Codex) #06c9be

- [x] **Ship faster TR-300 reports on Windows and Linux with the Mac improvements** (owner codex) (done 2026-12-13) #perf55
  - [x] Measure the workstation and check report accuracy on native runners
  - [x] Publish the verified crate, installers and documentation
  - [x] Upgrade the workstation Global MSI and verify both commands

- [x] **Qualify TR-300 on the M6 MacBook Pro** - physical hardware, sensors, curl lifecycle, latency and native CI verified (ms #hw4) (owner codex) (done 2026-12-10) #macm6
  - [x] Verify Mac GPU activity, CPU topology and report performance
  - [x] Exercise both commands and account settings on the physical Mac
  - [x] Record opt-in sensor findings and qualify the candidate in native CI

- [x] **Ship TR-300 5.4.2 GPU reporting and native Windows ARM64** - verified both installer architectures, the public updater, production guides and this workstation (owner codex) (done 2026-12-07) #gpu54

- [x] **Finish workstation verification after the TR-300 5.3.0 settings release** - upgraded the Global MSI from 5.4.1 to 5.4.2 and tested both installed commands (owner codex) (done 2026-12-07) #cfgkeys

- [x] **Publish interactive settings in TR-300 5.2.0** - verified the production guides and installed PowerShell interface after the Global MSI upgrade (owner codex) (done 2026-12-01) #configui

- [x] **Publish session-aware startup in TR-300 5.1.0** - verified public packages, production guides and the Global MSI upgrade (owner codex) (done 2026-12-01) #rel510

- [x] **Choose startup reports by terminal session** - verified Full and Auto in the draft PR, with matching installation and startup guide updates (owner codex) (done 2026-11-29) #autostart

- [x] **Release adaptive fast reports and terminal settings** - TR-300 5.0.0 is public, the documentation is live, and the workstation upgrade is verified (owner codex) (done 2026-11-28) #fitfast
  - [x] Verify CLI aliases, viewport behavior, preferences, and uninstall confirmation
  - [x] Qualify the protected release and public assets
  - [x] Deploy production documentation and verify the workstation upgrade

- [x] **Separate related startup report facts** - render and verify adaptive section dividers in local and SSH sessions (owner codex) (done 2026-11-21) #dividers

- [x] **Release adaptive interactive startup reports** - local and SSH priorities, shell integration, verified public installers and production website (owner codex) (done 2026-11-21) #startup

- [x] **Simplify CI and release qualification** - documentation builds skipped, native build work consolidated, and publication custody preserved; full/docs PR/main verification complete (owner codex) (done 2026-11-11) #cif
  - [x] Implement strict scope classification and required aggregate qualification
  - [x] Consolidate native build/performance work and protect every publication consumer
  - [x] Validate locally and independently review the full workflow change
  - [x] Merge, verify full main CI and existing-version proof, then demonstrate docs-only CI

- [x] **Resolve PR #35 and ship the Windows updater security fix** - v4.4.4 is public with 34 audited assets and all runtime gates passed; protected full/docs qualification and closure receipts complete (owner codex) (done 2026-11-11) #sec35
  - [x] Resolve conflicts and verify trusted PowerShell launch behavior
  - [x] Pass consolidated-candidate local and exact-head hosted gates plus independent review
  - [x] Merge and verify exact-main CI and trusted-OIDC publication
  - [x] Publish the immutable release and verify public distribution
  - [x] Qualify the protected documentation follow-up and record completion receipts

- [x] **Audit the public v4.4.0 distribution and close the release ledger** - public byte, MSI EULA, and website audits pass; all nine post-public Windows jobs passed; protected full/docs PR/main/idempotent checks and closure complete (needs #r44) (ms #v44) (owner codex) (done 2026-11-11) #q44
  - [x] Verify exact public asset inventory, digests, signatures, and latest-release identity
  - [x] Verify `report` and `tr300` lifecycle behavior from the published channels
  - [x] Record run IDs, public evidence, task closure, and final docs in a protected follow-up PR

- [x] **Ship v4.4.0 through the protected release chain** - exact source `f49d50a` is published as the unyanked crate and complete 34-asset release; post-public Windows run `36087344916` passed all nine jobs (needs #v440) (ms #v44) (owner codex) (done 2026-09-24) #r44
  - [x] Merge a reviewed exact-head PR and pass all required checks
  - [x] Verify exact-main CI and trusted-OIDC crates publication before tagging
  - [x] Push only tag `v4.4.0` and pass private 24-to-30-to-validated-to-34 publication
  - [x] Verify post-public Windows updater and published Linux/macOS smokes

- [x] **Replace the Windows MSI placeholder EULA** - complete PolyForm Noncommercial 1.0.0 text verified in both public MSI editions; macOS has no EULA screen (owner codex) (done 2026-09-24) #eula
- [x] **Implement the v4.4.0 PATH-level `report` command** - full CLI alias implemented and shipped across Cargo, archives, managed/native installers, with paired Apple trust and ownership safeguards (ms #v44) (owner codex) (done 2026-09-24) #v440
  - [x] Define the sibling-command execution and ownership contract
  - [x] Add `report` to Cargo and every supported distribution payload
  - [x] Forward every CLI action, including install, update, and uninstall while preserving Apple-signing and ownership invariants
  - [x] Add focused runtime, archive, installer-source, and provenance coverage
  - [x] Bump v4.4.0 docs and pass the complete local release gate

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
- [x] **Repair and revalidate v4.3.0 PR #14** - correct platform accuracy, preserve the measurable Windows full-mode gain, prove exact-head CI, and leave the PR open (ms #v43) (owner codex) (done 2026-08-23) #v430
  - [x] Repair Windows launch-relative deadlines and trustworthy NVIDIA-only thermals
  - [x] Repair Linux battery compatibility and deterministic fault-aware thermals
  - [x] Tighten macOS battery parsing and cross-format thermal rendering tests
  - [x] Add `-f/--full` explicit flag
  - [x] Reconcile unreleased docs, task state, and PR claims with measured evidence
  - [x] Pass the full local gate and controlled v4.2.2 comparison
  - [x] Push the corrected exact head and pass hosted CI/review without merging
- [x] **Record the completed ND-300 v3.7.3 native-installer acceptance** - external operator-approved Alienware update completed without overlap; physical Mac GUI acceptance is optional/deferred behind native Intel/ARM direct-PKG and legacy-DMG gates (ms #hw4) (done 2026-07-18) #nd372
- [x] **Codify and ship MIC-1 managed installation behavior** - make CLI installers the documented default, preserve update origin, make fresh managed intent authoritative, and fail closed across unsupported native scope transitions (ms #v42) (owner codex) (done 2026-07-18) #mic1
  - [x] Define the reusable managed-install/update state machine and raw-Cargo boundary
  - [x] Add stable public wrappers over exact-tag cargo-dist installer transactions
  - [x] Add Windows native-to-PowerShell and Mac shell/PKG convergence paths
  - [x] Make cross-edition native Windows packages stop before unsafe mutation
  - [x] Pass local Rust/script/package-plan/installer-source and Alienware candidate gates
  - [x] Pass hosted Windows/macOS/Linux transition jobs
  - [x] Reconcile README, changelogs, ADR, testing, plans, handoff, and agent guides
- [x] **Publish direct universal PKG with the v4.1.x DMG bridge** - make the signed PKG the current Mac package/update artifact without stranding immutable DMG clients (ms #v42) (owner codex) (done 2026-07-18) #pkg42
  - [x] Change current Mac updater selection from exact DMG to exact direct PKG
  - [x] Build one signed/notarized/stapled PKG plus byte-identical compatibility DMG
  - [x] Add native Intel/ARM direct install, bidirectional CLI takeover, and legacy bridge jobs
  - [x] Pass Apple credential, package, updater, bridge, and publication gates
  - [x] Audit the final 34-asset immutable release

- [x] **Validate the public v4.1.3 Global MSI on the Alienware** - update the natural 4.0.1 installation, then re-run functionality, origin, cleanup, PATH, hardware, code-page, save, and performance evidence (needs #rsh) (ms #v41) (owner codex) (done 2026-07-18) #w413
  - [x] Complete the one-UAC Global MSI update and capture installed-success evidence
  - [x] Prove one Program Files binary/registration/marker/PATH and no backup/duplicate
  - [x] Re-run public report modes, save/no-write, code-page, performance, and hardware checks
- [x] **Audit the public v4.1.3 distribution and close the release ledger** - verify all public bytes, installers, signatures, notarization, update channels, and recovery behavior (needs #rsh) (ms #v41) (owner codex) (done 2026-07-18) #rau
  - [x] Verify crates.io and all 30 GitHub Release assets
  - [x] Verify every Windows installer family and both Apple architectures
  - [x] Record exact run IDs, hashes, and final evidence in tracked docs
- [x] **Ship v4.1.3 through exact-SHA hosted gates** - preserve v4.1.0-v4.1.2, qualify supported Mac ownership proof and every Windows transition including Global live-image repair, then tag and publish without bypassing a gate (needs #c8r) (ms #v41) (owner codex) (done 2026-07-18) #rsh
  - [x] Publish v4.1.0 CI, crates, and signed archives and record the failed supplemental DMG gate
  - [x] Publish v4.1.1 CI/crates/archives/Windows assets and retain its failed DMG/partial Windows evidence
  - [x] Commit, push, tag, and publish the immutable v4.1.2 hosted distribution
  - [x] Commit and push the v4.1.3 Global updater fix-forward to main
  - [x] Wait for exact-SHA v4.1.3 CI and crates.io publication
  - [x] Push only tag v4.1.3 and watch every release workflow

- [x] **Issue and validate the Developer ID Installer credential** - complete Apple G2 issuance, encrypted PKCS#12/GitHub upload, and hosted identity proof (ms #v41) (owner codex) (done 2026-07-18) #c8r
  - [x] Generate and locally verify an encrypted RSA-2048 CSR
  - [x] Issue the Developer ID Installer certificate from Apple G2
  - [x] Convert it to an encrypted PKCS#12 and upload GitHub secrets/variable
  - [x] Prove the imported Installer identity on a native GitHub macOS runner

- [x] **Validate TR-300 on the Alienware Windows machine** - updater, functionality, hardware fields, hybrid topology, modes, save behavior, code page, and performance (ms #hw4) (done 2026-07-17) #win
