# TR-300 Testing Guide

This file tracks local/hosted release gates and the manual verification matrix.
When the maintainer explicitly defers unavailable personal hardware, the open
matrix row stays visible as post-release patch work rather than being presented
as passed.

## Per-version verification log

### v5.5.0 — 2026-12-13

[TR-300 5.5.0](https://github.com/QubeTX/qube-machine-report/releases/tag/v5.5.0) and [the crate](https://crates.io/crates/tr300/5.5.0) correspond to `cd3c58bfc26a429b0ca1be8cee67fbce7d00c98a`. The [publication record](docs/agents/handoff/2026-12-13-v5.5.0-performance.md) includes the CI and release runs, immutable artifact IDs, SHA-256 checks, installation evidence and coverage limits.

The release incorporates the [M6 qualification](#m6-macbook-pro-qualification--development-candidate-2026-12-10) below. On the Windows 11 Core Ultra 7 155H, two traces attributed 327–351 ms of Fast to starting CPU counters and two seconds of Full to the optional BitLocker query returning no data. The optimized path still attempts the encryption query and retains CPU and GPU sampling windows. Independent review prompted consistent counts across processor groups and a fallback for a blank ARM64 processor name.

Local checks passed formatting, strict Clippy, 268 tests with one disposable installer test ignored, packaging, locked dry-run publication, the dist plan, installer fixtures and workflow checks. The dependency audit passed with one allowed warning for unmaintained `chrono` (RUSTSEC-2026-0543). The [development comparison](https://github.com/QubeTX/qube-machine-report/actions/runs/49076547166) measured Linux x64 and ARM64 builds at the final PR revision.

**Published binaries, median milliseconds.** Each build had a warm-up. Timed launches alternated order. The [hosted comparison](https://github.com/QubeTX/qube-machine-report/actions/runs/49081583162) used 15 Fast JSON and seven Full JSON launches per version. Physical PC results used 11 Fast JSON and seven Full JSON launches per version. Each cell compares 5.4.2 → 5.5.0.

| Machine | Fast JSON | Full JSON |
| --- | ---: | ---: |
| Windows 11 x64, Core Ultra 7 155H | 321.39 → 97.64 | 2,041.35 → 1,357.51 |
| Hosted Windows ARM64 | 237.29 → 27.96 | 1,249.89 → 1,254.26 |
| Hosted Linux x64, glibc | 42.71 → 13.51 | 202.79 → 203.52 |
| Hosted Linux x64, musl | 44.17 → 14.90 | 203.21 → 203.38 |
| Hosted Linux ARM64 | 34.75 → 13.60 | 202.90 → 204.09 |
| Hosted Intel Mac | 615.79 → 581.89 | 845.64 → 827.99 |
| Hosted Apple Silicon | 423.92 → 384.30 | 560.81 → 605.69 |

Linux Full retains the CPU sampling interval. No Full speedup is claimed for Linux or Windows ARM64. Linux was measured on native hosted machines. A physical Linux boot on this laptop and the Pi 4 remain untested. The [Windows ARM64 comparison](https://github.com/QubeTX/qube-machine-report/actions/runs/49081710443) recovered the formerly empty processor name in both modes and both commands. The [Mac inventory comparison](https://github.com/QubeTX/qube-machine-report/actions/runs/49081936186) showed that the virtual M1 Full report now falls back to the same GPU label as Fast and the GPU command when System Profiler supplies no adapters. Utilization stayed unknown. Full was slower in this virtual Mac batch. See the separate physical M6 measurements below.

The published Windows x64 pair was compared with the original installed 5.4.2 bytes. Eleven interactive 80×25 previews per version measured 239.98 → 76.08 ms. The processor model, 6P + 10E split and both adapters appeared every time. Fast table medians were 340.99 → 94.47 ms over 11 runs per version. Detailed GPU JSON was 1,310.63 → 1,292.46 ms over five, with no speed claim. Both versions reported 16 cores, 22 threads, the Intel Arc and RTX 4070 Laptop, NVIDIA temperature when sampled and no Windows CPU temperature. The unprivileged encryption field remained unknown. Startup and settings passed in Command Prompt and both PowerShell versions at 80×25 and 42×12.

**Installed Global MSI follow-up.** With administrator consent, `tr300 update --json` upgraded 5.4.2 to 5.5.0. Both Program Files executables matched the public x64 ZIP. The single MSI registration reported 5.5.0 and `report update --json` confirmed `msi-global` was current. The installed startup and settings suite passed at both console sizes.

Repeating the warmed, alternating comparison with the saved 5.4.2 binaries and installed 5.5.0 measured 253.72 → 78.50 ms for interactive startup, 255.65 → 81.41 ms for Fast table and 254.64 → 79.29 ms for Fast JSON (11 runs each). Full JSON measured 2,044.24 → 1,362.71 ms (seven runs). Detailed GPU JSON was essentially unchanged at 1,245.41 → 1,245.85 ms (five runs). All 22 startup previews showed the processor model, 6P + 10E and both graphics adapters.

### M6 MacBook Pro qualification — development candidate, 2026-12-10

Tested the managed 5.4.2 pair and native candidate on a MacBook Pro (`Mac18,1`, macOS 27.2.1 build 26B7131). Both installed signatures passed strict verification. The candidate's `tr300` and `report` agreed with native tools on the 2 Super + 4 Performance + 6 Efficiency cores, 32 GiB RAM, APFS system volume, swap, display, FileVault state, network addresses, battery and 12-core unified-memory GPU. Comparisons used `sysctl`, `sw_vers`, `vm_stat`, `statvfs`, `scutil`, `pmset`, `fdesetup`, and System Profiler. Dynamic memory and disk comparisons allowed for intervening allocations.

Rust 1.95 passed fmt, Clippy with warnings denied, 259 native tests and the dist build. Both commands passed Fast/Full/GPU JSON, text, ASCII, help, redirected startup, CLI conflict and all four explicit Markdown save forms in a temporary home. Ordinary reports left Downloads empty. The local PTY suite exercised Bash, Zsh, Fish 4.9.3, PowerShell 7, settings, small viewports and nested shells. The managed installer transaction fixtures passed.

The public curl installer installed 5.4.1 in a sandboxed temporary home. Its `report update --json` selected the shell-installer channel and upgraded both commands and the receipt to 5.4.2. Complete uninstall removed that pair and receipt. SHA-256 checks verified the original workstation installation afterward. Both candidate command names displayed a GPU percentage in Fast, Full, interactive startup and saved Markdown.

An external Rust consumer passed Fast and Full collection and both public report generators. Candidate `d60613f4` passed release planning, the advisory audit, the full CI gate and qualification marker. Native Intel and Apple Silicon exercised the PKG lifecycle. Linux x64/ARM64 and Windows x64/ARM64 passed their respective gates, including the native ARM64 Windows installer lifecycle. [Full CI](https://github.com/QubeTX/qube-machine-report/actions/runs/48710385822) · [Release plan](https://github.com/QubeTX/qube-machine-report/actions/runs/48710385838)

**Latency in milliseconds.** Both builds used Rust 1.95 and the dist profile on this Mac. Each batch measured 11 warmed, interleaved runs per build and mode with alternating build order. The PTY was 80×25. Each cell gives the two batch medians and the overall observed range.

| Mode | 5.4.2 baseline | Candidate |
| --- | --- | --- |
| Fast table | 261 / 249 (240–283) | 163 / 143 (138–165) |
| Full table | 452 / 456 (373–473) | 342 / 353 (271–367) |
| GPU JSON | 156 / 155 (141–216) | 211 / 156 (140–231) |
| Interactive startup | 247 / 248 (237–264) | 144 / 162 (138–164) |

Fast and interactive startup were consistently quicker. GPU diagnostics gained a whole-device counter and had variable latency. During the GPU workload both TR-300 and the independent IORegistry query reported 100%. A separate idle counter sample returned 0%.

**Opt-in sensor research.** Run `python3 scripts/sample-macos-sensors.py /path/to/macmon` to take one 500 ms sample. We used the checksum-verified arm64 macmon 0.12.2 release as an unprivileged external reference. The values below are medians of three samples at background activity, during an eight-second four-worker CPU workload, and during an eight-second GPU workload. The diagnostic took 574–579 ms at the median. [macmon 0.12.2](https://github.com/vladkens/macmon/releases/tag/v0.12.2)

| Source reading | Background | CPU workload | GPU workload |
| --- | ---: | ---: | ---: |
| Average CPU temperature (°C) | 59.3 | 66.3 | 68.1 |
| Average GPU temperature (°C) | 57.6 | 60.7 | 74.3 |
| Fan 0 actual speed (RPM) | 0 | 0 | 2,500 |
| Estimated CPU power (W) | 1.67 | 20.52 | 4.90 |
| Estimated GPU power (W) | 1.76 | 1.66 | 20.37 |
| Estimated whole-chip power (W) | 4.94 | 24.53 | 27.30 |

The I/O Registry advertised 48 PMU temperature services and 88 power services. Enumeration alone supplied no calibrated measurements. macmon uses model-specific private interfaces. Its readings establish feasibility on this model and OS. Production thermals, RPM and watts retain their optional-value contract. Apple's `powermetrics` required administrator access, so independent power calibration remains open. An operator can capture a one-sample reference with `sudo /usr/bin/powermetrics --samplers cpu_power,gpu_power,thermal -i 500 -n 1`. The thermal sampler reports pressure. [macmon power source notes](https://github.com/vladkens/macmon/blob/v0.12.2/readme.md#power-sources-and-macos-27)

### v5.4.2 — Windows managed updates and GPU reports (2026-12-07)

The registry and all 44 public downloads matched the tested release. Native Windows ARM64 verified recovery from older managed clients and conversion of emulated 5.4.2 to native binaries using each command name. All ten applicable public Windows jobs passed. Both native Mac package and DMG upgrade paths and the Linux managed installer passed. The physical Intel/NVIDIA workstation upgraded its existing Global MSI to 5.4.2. Both installed commands matched the portable archive and passed their detailed, standard and startup reports. [Release and workstation verification](docs/agents/handoff/2026-12-07-v5.4.2-managed-gpu-update.md)

### v5.4.1 — GPU reporting and native Windows ARM64 (2026-12-07)

All eight Windows installers were built from their architecture's portable ZIP. The [private Windows matrix](https://github.com/QubeTX/qube-machine-report/actions/runs/47822690596) passed 17 jobs, including native ARM64 custom-folder upgrades and offline repair. Both Mac architectures passed signing, notarization and direct PKG lifecycle checks. All 44 public downloads matched their sizes and digests. Both commands from the public x64 ZIP reported per-adapter GPU activity on the hybrid Intel/NVIDIA workstation. The Intel Arc measured 0% in a detailed sample and had no temperature reading. The GeForce RTX 4070 Laptop measured 11% at 56.5 °C in the same sample. Physical Windows-on-ARM GPU sensor accuracy is unverified. See the [release and checksum record](docs/agents/handoff/2026-12-07-v5.4.1-gpu-publication.md).

The [public updater run](https://github.com/QubeTX/qube-machine-report/actions/runs/47840264716) passed native MSI and EXE updates on both architectures. The 5.3.0 managed PowerShell updater restored the old command after it lost the receipt match. The x64 recovery test used the official installer successfully. The ARM64 job stopped at that managed update. The 5.4.1 Mac and Linux public checks passed.

### v5.4.0 — GPU reporting and Windows ARM64 (2026-12-07, crate and private GitHub draft)

On the hybrid Windows x64 workstation, the detailed command sampled the Intel Arc and GeForce RTX 4070 Laptop individually. A measured Intel idle counter remained zero while its missing temperature stayed null. The NVIDIA driver supplied temperature, activity, VRAM, clock and power readings. Across 12 alternating runs each, median interactive startup took 314.2 ms on 5.3.0 and 317.7 ms on the candidate. Fast JSON medians were 224.4 and 227.6 ms. Four full JSON runs per version gave medians of 2468.7 and 2178.6 ms. These are single-machine timings.

Independent read-only inspection of all four cross-built ARM64 packages verified their architecture, embedded command hashes, edition and installation scope. The two setup EXEs carried the matching MSI variants. Installed product and command versions on the development workstation remained 5.3.0.

The Windows x64 development machine cross-compiled the Linux ARM64 and Apple Silicon collectors and linked both Windows ARM64 release commands. Windows ARM64 installer and updater execution belongs to the native hosted runner. Physical Snapdragon GPU readings remain unverified.

### v5.3.0 — Left and Right in settings (2026-12-01)

The Unix terminal tests exercise immediate report-mode changes, wraparound, persistence after reopening, and Enter selection. The Windows console fixture checks both directions in report and uninstall lists. The Windows workspace passed 257 tests. All 34 published assets passed checksum verification. The public Windows archive passed Left/Right persistence tests on this PC in Windows PowerShell 5.1 and PowerShell 7. The workstation Global MSI upgrade awaits administrator approval. The production website and docs reference the exact release. See the [5.3.0 publication record](docs/agents/handoff/2026-12-01-v5.3.0-settings-arrow-keys.md).

### v5.2.0 — Interactive terminal settings (2026-12-01)

The Windows console fixture opens the settings screen through Windows PowerShell and PowerShell 7 at 80x25 and 42x12. It navigates the startup and uninstall settings and checks that exiting restores the shell screen. The Unix PTY fixture covers preference changes, auto-run enrollment, and the separate path-specific confirmation for complete uninstall. The Windows workspace passed 257 tests. All 34 published assets passed checksum verification. The installed settings screen passed in both PowerShell hosts after the Global MSI upgrade. The production website and docs reference the exact release. See the [5.2.0 publication record](docs/agents/handoff/2026-12-01-v5.2.0-interactive-settings.md).

### v5.1.0 — Session-aware startup (2026-11-30)

The five-platform [feature CI](https://github.com/QubeTX/qube-machine-report/actions/runs/46324401850) passed. Native Unix terminal tests cover complete Full output in a short window, Fast on an SSH login with graphical environment variables set on the test server, and fallback behavior for unknown terminals. The Windows workspace passed 257 tests. All 34 public assets passed checksum verification. Both Windows commands matched the public archive after the Global MSI upgrade. The website and docs link to the exact release. See the [5.1.0 publication record](docs/agents/handoff/2026-12-01-v5.1.0-session-aware-startup.md).

### v5.0.0 — Adaptive Fast reports and terminal settings (2026-11-28)

The Windows workspace passed 254 tests. The native console fixture verified
auto-run and both commands in Fast mode in Command Prompt and both PowerShell hosts
at 80×25 and 42×12. Linux and Apple Silicon PTY checks verified menu settings,
independent report modes, startup enrollment, and uninstall cancellation.
The four long help forms matched and both manual pages contained the examples.

The release audit verified all 34 files, 13 checksum sidecars, eight aggregate
hashes, and 14 versionless download links. This workstation upgraded from
4.5.1 to 5.0.0 through Global MSI. Both installed executables matched the public
archive and opened the terminal settings successfully. See the
[5.0.0 publication record](docs/agents/handoff/2026-11-28-v5.0.0-terminal-settings.md)
for exact hosted and production evidence.

### v4.5.1 — Startup section dividers (2026-11-21)

The Windows workspace suite passed 220 library tests, three binary tests and 29 integration tests. The startup fixtures cover Unicode and ASCII dividers, the compact frame, SSH ordering, very short panes and the four-row prompt allowance.

All 34 public downloads matched their hashes. Both Mac architectures, Windows and Linux passed their installer checks. On Windows the public archive produced three local dividers and preserved the heading and prompt at all three test sizes. [4.5.1 publication record](docs/agents/handoff/2026-11-21-v4.5.1-startup-dividers.md)

### v4.5.0 — Adaptive terminal startup (published 2026-11-21)

Disposable classic Windows consoles exercised CMD, Windows PowerShell 5.1 and PowerShell 7 at 80×25 and 42×12. The fixtures verified the top of the report, visible prompt space, one banner per console, and quiet command execution. ConPTY checks also covered 120×30, 80×75 and an 11-column pane. A real Linux loopback OpenSSH connection verified an interactive login, a command-only invocation and an explicit PTY command. Final pre-tag CI passed on both the PR and the merged release source. Native package, account and repair checks, the crate checksum, Apple notarization, all 34 public asset checksums, post-public installer tests and the live website check are recorded in the [4.5.0 publication handoff](docs/agents/handoff/2026-11-21-v4.5.0-terminal-startup.md).

The public installer audit matched all 34 assets by SHA-256. [macOS and Linux](https://github.com/QubeTX/qube-machine-report/actions/runs/44950226946) and [Windows](https://github.com/QubeTX/qube-machine-report/actions/runs/44951371137) passed their post-public tests. A workstation upgraded from the public 4.3.12 Global MSI to 4.5.0. Its actual profiles kept the heading and prompt visible at 80×25 and 42×12 in CMD and both PowerShell hosts. Native proof IDs, digests and production deployment details are in the handoff above.

### v4.4.4 — Complete security distribution and native PowerShell verification (2026-11-11)

Published [v4.4.4](https://github.com/QubeTX/qube-machine-report/releases/tag/v4.4.4), release `441625880`, at `2026-11-11T12:29:18Z`, from immutable source/tag `9f5110a3e8665f5fa2eb2e1744778c8025dc241f`. The exact unyanked crate checksum is `bb22808f4434aadc6c70f19605619d7ecb6f74b75b4c1c182662c28d823d138f`. This is the complete public security distribution carrying the PR #35/#1/#2 hardening developed through v4.4.3; the earlier incomplete GitHub candidates remain private or unhosted and immutable.

The final correction collects completed native PowerShell output and reads the automatic global exit status before selecting the version line. It preserves genuine nonzero refusal and version matching under both PowerShell hosts. Real paired-command fixtures now run after compilation before tagging. The first PR gate caught script-local status shadowing without another version. Targeted rustix 1.1.6 also clears RUSTSEC-2026-0486; no affected application xattr call was established.

Local qualification passed formatting, strict locked all-target Clippy, 220 library + two companion + 29 integration tests on Windows, 44-file package inventory, clean locked publish dry-run, release builds, dependency audit, ShellCheck/workflow/provenance and actual cargo-dist runner checks. Both full PowerShell suites passed direct and nested invocation, including the exact Actions dual-host step/footer, stale caller state, wrong versions, and correct-looking native output with exit 37. Both commands report 4.4.4, help matches, and fast JSON/full ASCII pass. Five pre-release fast-JSON smoke runs had median 255.2 ms; this is not a comparative performance claim.

| Gate | Exact evidence | Result |
| --- | --- | --- |
| Reviewed PR #39 | Head `ab014dfc81327ab7a2b3fc0051b2de129db07b70`, CI `43005013711`, plan `43005012888` | 20/20 CI; plan passed; merge `9f5110a` |
| Exact main / trusted OIDC | CI `43006272757`; publisher `43006272686` | 20/20; independently downloaded crate hash and VCS source match |
| Tagged archive chain | Release `43007443270`, attempt 3 | 13/13; exact private 24-asset draft after both native signature/notary gates |
| Windows assembly | `43015387367`, attempt 1 | 3/3; exact private 30 assets |
| Private Windows acceptance | `43015777726`, attempt 1 | 16/16; all four fresh managed takeovers pass |
| Mac publication / public compatibility | `43015387253`, final attempt 6 | 12/12; actual package build and native Intel/ARM lifecycles ran in attempt 3, ARM legacy bridge in attempt 5, Intel legacy bridge in attempt 6 |
| Public Windows updater | `43030855472` | All nine eligible public jobs passed; private-only cases skip as designed |
| Independent public audit | `target/public-v4.4.4/audit.json`, `target/v444-versionless-homepage.json` | 34 asset sizes/digests, 13 sidecars, eight aggregate records, six paired archives, aliases, exact-source wrappers and Windows ZIP binding, crate checksum/source, versionless wrappers, homepage HTTP200 |

Private Windows proof artifact `13853142041` has digest `sha256:7b352f850f678a5f5d434933b87c109a20feb623b8e70db8824075f75c88f33d`. Native Mac proofs `13855225530` (ARM) and `13854033939` (Intel) bind both architectures to package build artifact `13854532092`, digest `sha256:7238f068f84302cfe4ecb17beba4bda56e9f7db02414d898bfea39edfa4b376c`. Their managed/raw installer and both archive hashes/sizes match the independently downloaded public bytes.

Public Mac archive SHA-256 values are `5c2049fde5c154c57466c0c13b6d7727d0ee7ce849b227f6588281b90fd9a123` (ARM) and `6081ab819636b94984f53eda1420cb465a889095c008661b3b8326292e7253a6` (Intel). Actual native signer jobs `130499553818` (ARM) and `130484407793` (Intel, reused after retry) passed strict signatures for both commands, configured identity/team/certificate fingerprint, hardened runtime, timestamp, and the `Accepted` notary gate before repacking. The inline gate reads redirected notary JSON; this record does not invent submission IDs or claim its value was printed. Verification from Windows is native-CI signature/notarization evidence plus independent public byte identity, not execution of codesign on Windows.

External failures were retried without new versions. Two ARM archive-signer and two ARM Installer-preflight attempts were cancelled before allocation with `runner_id=0` and explicit hosted-capacity annotations. Intel legacy checks returned opaque stapler 68. Closed, unmerged [diagnostic PR #40](https://github.com/QubeTX/qube-machine-report/pull/40) first passed all 20 CI jobs at `24a8589` (`43026703305`), including both native verbose public-package probes. Follow-up `1a1e1a2` (`43030181683`, Intel job `130554912023`) preserved raw/canonical paths and default stdout-null calls: the first raw legacy check passed; an identical canonical check failed, then passed; a direct verbose check explicitly captured `NSURLErrorDomain -1005` connection loss to Apple's CloudKit ticket service while subsequent identical-content checks passed. Hashes stayed unchanged and the two required failures remained latched. The follow-up diagnostic CI is recorded as cancelled after both probe results, not green acceptance. The original Intel bridge subsequently passed unchanged as job `130556746408`; original ARM job `130545874243` also passed. No artifact replacement, restapling, or new version was needed.

The downloaded public Windows pair additionally passed version/help/fast JSON/full ASCII checks. Linux public managed install/update and both public Mac compatibility bridges passed through the chained workflow. The homepage uses versionless latest links and requires no separate CLI-version deployment. Physical AMD64 Linux/Pi and the personal Alienware UAC task remain open.

Publication, runtime verification, and process qualification are complete. The following receipt closes the related release records; personal hardware/UAC acceptance remains separate.

### CI simplification and record-only qualification (2026-11-11)

The workflow changes are deployed through PRs #42/#43 without a new product
version. The corrected full source is
`51cc61193aaa9494d179d6341851aeb0a52a6371`; documentation probe PR #44 merged as
`15a0112bf1e240568660d3d502ca3b1a8fcb95e2`. Every run below passed on its first attempt.

| Qualification | CI | Existing-version follow-up | Observed result |
| --- | --- | --- | --- |
| Initial workflow PR #42 | [43151114831](https://github.com/QubeTX/qube-machine-report/actions/runs/43151114831) | Not applicable | 15 allocated successes; 620 seconds; Release plan 43151114880 passed |
| Initial workflow main | [43152393942](https://github.com/QubeTX/qube-machine-report/actions/runs/43152393942) | [43152393968](https://github.com/QubeTX/qube-machine-report/actions/runs/43152393968) | 15 allocated successes; 678 seconds; existing publication proved |
| Marker correction PR #43 | [43152989819](https://github.com/QubeTX/qube-machine-report/actions/runs/43152989819) | Not applicable | 15 allocated successes; 620 seconds; Release plan 43152989820 passed |
| Corrected full main | [43154206746](https://github.com/QubeTX/qube-machine-report/actions/runs/43154206746) | [43154206867](https://github.com/QubeTX/qube-machine-report/actions/runs/43154206867) | 15 allocated successes; 664 seconds; existing publication proved |
| Record-only PR #44 | [43154266882](https://github.com/QubeTX/qube-machine-report/actions/runs/43154266882) | Not applicable | Three successes, nine skipped entries; 18 seconds; no Release plan |
| Record-only main | [43155508207](https://github.com/QubeTX/qube-machine-report/actions/runs/43155508207) | [43155508130](https://github.com/QubeTX/qube-machine-report/actions/runs/43155508130) | Three successes, nine skipped entries; 25 seconds; existing publication proved |

The first docs probe 43152542124 exposed inherited skip propagation and is
not counted as qualified evidence. PR #43 fixed both marker conditions with
explicit `always()` while still requiring successful classification and
aggregation. The subsequent PR/main runs each passed only the documentation
marker, with the full marker and all heavy job entries skipped. Full runs
passed only the full marker. Exact run/attempt/source and complete paginated
job inventories were checked through the API.

All listed registry follow-ups proved the immutable existing v4.4.4 metadata,
download checksum, trusted-publisher/VCS provenance, tag ancestry, public
release, and unchanged packaged Git inputs. Package validation, OIDC probe,
and fresh publisher jobs were skipped. Main ruleset 27090739 requires a pull
request and current GitHub Actions `CI gate`; tag rules 21268058/21268059 were
preserved. Real code, package, workflow, and release changes retain full CI;
only full qualification can authorize publication.

Full CI allocations fell from 20 to 15; native test/build/performance
allocations fell from thirteen to five. All five platforms, installer cases,
three existing performance gates, and credential-isolated publishers remain.
These measurements establish a fast documentation path and fewer full-mode
allocations, not a controlled full-build speedup. The final read-only public
check matched all 34 asset ID/name/size/digest tuples to the audited v4.4.4
inventory and confirmed the same unyanked crate checksum.

This is the one completion receipt for `#cif`, `#sec35`, `#q44`, and `#v44`.
Its own normal protected documentation checks remain required, but they do not
create another record-only PR obligation. Physical hardware/UAC rows remain
open. Detailed timings are in the [CI timing audit](docs/thinking/2026-11-11-ci-release-timing.md).

### v4.4.3 — Consolidated child-process and installer security (2026-11-11)

Status: exact crate/tag published, GitHub distribution remains private. Windows assembly 42997802972 passed 3/3 and draft 441480713 reached 30 assets. Private validation 42998302219 passed 11 jobs, failed the four fresh managed takeovers on the single confirmed native-version verification defect, and skipped its dependent attestation. Both native Mac PKG lifecycles passed on retry; final publication cannot proceed without Windows proof. v4.4.4 carries the correction.

Unpublished candidate. Complete collector, maintenance-child-chain, and staging inventories were finished before this consolidated implementation batch. Local Windows gates pass: fmt, strict all-target Clippy, 220 library + two companion + 29 integration tests, dependency audit, 44-file package inventory, locked publish dry-run, and both release binaries. The local dirty-tree package allowance applies only to read-only listing/dry-run; the production publisher still requires its exact clean source. Both aliases report 4.4.3 and identical help; fast JSON and full ASCII pass. Five fast JSON runs were 330.3, 337.4, 310.9, 318.1, and 300.1 ms (median 318.1 ms), smoke evidence with no comparative speed claim.

Workflow syntax, ShellCheck including the extracted direct-PKG preinstall and modified inline release/CI guard blocks, full executable provenance fixtures, the exact CI lifecycle guard, shell transactions, and both native PowerShell transaction suites pass. Adversarial tests cover whole fast collection, original/relative/empty PATH ownership data, runtime module autoload, actual ZIP extraction and mismatch refusal, restricted staging owner/DACL, retained source handles, and literal uninstall paths. The actual cargo-dist plan selects the required native Mac runners. Independent component/interaction review reports no remaining blocker; exact-commit review, native exact-head CI, exact-main/OIDC, native packaging, and public verification remain pending. Public latest remains v4.4.0. Personal hardware/UAC acceptance remains open.

The first final-head hosted run 42988722084 passed 18/20 jobs, including both Linux architectures, Windows tests/build/bootstrap, actual MSI/Inno retained-source compatibility, audit, speed, and workflow/provenance. Both native Mac Rust suites passed, then the new shell staging fixture rejected Apple's `mktemp` preference for the OS-private user temp directory. The owning Apple source confirms that behavior; the assertion is being corrected to require the protected native parent on macOS and the wrapper-private parent elsewhere, with caller-controlled temp unused in both. No new version, merge, crate, or tag is created for this pre-release fixture repair. Both native Apple preinstall/staging gates remain pending.

PR #38 final reviewed head 932341cadc91d2eeab4108066389cfcc9a92d76e passed all 20 CI jobs in 42990549773 and the actual Release plan in 42990549754. The Bash GNU option-order review was fixed in both Unix collectors and resolved after adding a production-CLI version/startup-hook regression. The native Mac staging fixture now passes against Apple's OS-private user temp directory. PR #38 merged as 452d60f33174b9c7f9e282fcafed0ee05072e8ea. Exact-main CI 42991858691 passed all 20 jobs; automatic trusted-OIDC 42991858741 published the exact unyanked crate. Independently downloaded checksum 365c676267ecd8aed35a3d46828f0f71b484ecf82e5286eb00ead911ad049834 and crate VCS source match. Only immutable tag v4.4.3 was pushed after those gates and a fresh actual-runner-plan check. Tagged Release 42993581488 passed 13/13 on its unchanged-source retry. Its Windows managed verification failed before public distribution; the private draft remains unchanged and v4.4.4 is the complete fix-forward.

### v4.4.2 — Supported native Apple release runners (2026-11-11)

Exact source/tag e868bb138e290aca95ba7da063468aed558ef213 passed PR #37 CI 42971809468 (20/20), plan 42971809550, main CI 42972929754 (20/20), and trusted-OIDC 42972929890. The unyanked crate checksum is 4a05ef9176144dfd696b95b1f833f09cf04f37c544c4f30e03249cc7021892c9; downloaded VCS metadata matches. Release 42974726577 passed all 13 jobs with supported native Apple runners and signed/notarized archives, producing private 24-asset draft 441328198. Windows 42975873486 and Mac 42975873485 were cancelled before publication for consolidated v4.4.3 audit fixes. Preserve the draft/tag/crate; no complete v4.4.2 GitHub distribution is public.


### v4.4.1 — Windows managed updater launcher security (2026-11-10)

PR #35 merged after exact-head CI `42965125140` (20/20) and Release plan `42965125037`. Initial exact-main CI `42966014094` hit `ETXTBSY` in the existing copied-report integration fixture on both the first run and its single retry; all security tests passed. The automatic publisher stopped before registry credentials. A test-only fix-forward exercises a temporarily writable fixture and bounds retries of that Linux spawn error to one second, preserving all assertions. PR #36 merged as `b4024e69e7a2def24da3ba2b42ed19a4dcd2b6a1`; exact-main CI `42968538009` passed 20/20 and automatic OIDC `42968537979` published exact unyanked 4.4.1. Downloaded checksum `45345d6727f2a4e4999f23921c8f743c0d066c7f45c9dd05d1502414ed95f4f2` and crate VCS metadata match that source. Immutable tag `v4.4.1` points there. Release `42970145859` built five targets but its ARM Apple job was cancelled before runner assignment: GitHub retired `macos-14` on November 2. All signing/hosting jobs skipped; no draft was created. Fix-forward is v4.4.2.

Candidate PR #35 integrates current main, addresses remaining Unix GPU helper resolution from PR #2, preserves the existing PR #1 private-staging protections, and patches six audited TLS dependency advisories. Windows format/clippy/all-target tests pass (205 library, two companion, 29 integration), including a hostile-PATH PowerShell probe. Advisory audit, actionlint, ShellCheck, exact Mac preinstall-template lint, shell transaction fixtures, and PowerShell transaction fixtures under both hosts pass. Package/release build/provenance, exact-head review/hosted CI, exact-main CI/OIDC, native assembly, and public verification remain pending. Evidence is recorded in `.tasks/tasks/sec35.md` as each gate completes.

### v4.4.0 — PATH report command and MSI license (2026-09-24)

Status: **published v4.4.0** at immutable source/tag
`f49d50a256842ac6c677d1c743c553b3dd92717f`. Stable release
[396235243](https://github.com/QubeTX/qube-machine-report/releases/tag/v4.4.0)
was published at `2026-09-25T02:41:06Z` (September 24 in America/Chicago) with
exactly 34 nonempty assets. Post-public Windows run `36087344916` passed all nine jobs; release-ledger
closure and its protected documentation PR remain open.

- PR #32 merged as `64486fa46790e4a4ecaaca847bfcc626280b3746` after reviewed
  exact-head qualification. Publisher run `36082259983` stopped before any
  registry credential/upload because its fixed source policy still expected
  one binary and prohibited `src/bin`. No v4.4.0 crate or tag existed then.
  PR #33 repaired only that policy and merged as the final source above;
  extracted current and immutable v4.3.12 manifest guards passed positive and
  negative target/default-run/source-inventory fixtures.
- Exact-main CI `36084969867`, attempt 2, passed all 20 jobs. The first
  Windows PowerShell attempt hit an existing 10-second timing boundary; five
  local reproductions and the unchanged-code hosted retry passed. Automatic
  trusted-OIDC crates run `36084969841`, attempt 2, published exact unyanked
  v4.4.0 with checksum
  `f9b47301f2e02db3b51221bd93af7530f7dfd770e20fb0d9dca1d9eb619d5402`.
- Apple identity preflight `36082271439` passed both architectures. Tagged
  Release `36085847270` passed all 13 jobs and created the private 24-asset
  draft; Windows assembly `36086249950` passed and expanded it to 30 assets.
- Private Windows validation `36086484931`, attempt 2, passed all 16 jobs.
  The first attempt received a transient empty JSON download; all 30 API asset
  records were read and verified before retrying without source changes.
- macOS workflow `36086249996` passed all 12 jobs: both native Intel/Apple
  Silicon signed/notarized PKG lifecycles, the DMG bridge, Linux smoke, and
  sole final publication of all 34 assets. Both packaged commands are signed.
- Public audit `target/public-v4.4.0-audit.json` passed all 34 GitHub SHA-256
  digests/sizes, 13 sidecars, eight aggregate records, six paired-command
  archives, compatibility aliases, source-rendered wrapper bindings, and
  immutable source/latest-release identity. The audit executes no payload.
- Read-only public MSI database proof in
  `target/public-v4.4.0-msi-proof.json` verifies exact complete PolyForm
  Noncommercial 1.0.0 RTF, including Required Notice, and both command files in
  Global and Corporate editions. macOS has no EULA screen: the component PKG
  and compatibility DMG contain no placeholder license resource.
- Downloaded Windows release commands both report `tr300 4.4.0`, expose
  identical full help, parse fast JSON, and render full ASCII reports.
  Installer tests cover prior-version transitions, foreign destination
  preservation, paired receipts, rollback, and loaded-image handling.
- Local qualification passed formatting, all-target Clippy, all 234 tests,
  dependency audit, release/package/publish dry-run, workflow/ShellCheck and
  extracted preinstall checks, managed transaction fixtures, and independent
  runtime/migration/package reviews. Cargo-dist includes both commands for
  all six archive targets. Earlier five-run alias timing of 244.5–292.7 ms is
  smoke evidence only, not a before/after performance claim.
- The related website is deployed as 1.21.8 from
  `f137414f442e67bee5d3a79ad52e46bc84ab0e0f`, production run `6652671791`.
  All four routes and MSI-before-EXE ordering for Global/Corporate choices
  passed actual Chrome verification. Versionless latest download links remain.

Open acceptance: protected follow-up documentation PR and its
main/idempotent-publisher checks. Personal
AMD64 Linux laptop, Raspberry Pi 4, and the Alienware's natural Global MSI
UAC transition remain separate open rows; hosted results and downloaded
binary smoke do not establish those physical/operator outcomes.

### v4.3.12 — Native Mac fixture-cleanup fix-forward (as of 2026-08-25)

Release status: complete. Product behavior and installer policy are unchanged
from v4.3.11. The only workflow change removes runner-owned nested fixture
directories normally and uses `sudo` solely to unlink the exact validated
fixture directory from root-owned `/Users`; executable provenance coverage
rejects the former combined unprivileged `rmdir`.

Exact PR #30 head `7fe751f8fe39bd4c5764998f3784b26d025936a2`
passed all 20 CI jobs in `32868424781` and Release plan `32868425481`, then
merged normally as exact source/tag
`19246b76f39c53340e6be62a332cedca9bca766c`. Exact-main CI `32869031682`
passed all 20 jobs. Automatic trusted-OIDC run `32869029189` published the
unyanked crate with checksum
`1ac1807630cd2bfc3c996e0960ca7ba303a090a0139035dd71a311f38f25119b`;
tagless native Apple preflight `32869891315` passed both architectures.

Tagged Release `32869971805` passed all 13 jobs and created exact private
24-asset draft `376540890`. Windows Installers `32870555353` extended it to
30 assets, and private Windows validation `32870926989` passed all 16 jobs.
macOS run `32870555348` built, signed, notarized, and validated the universal
PKG/compatibility DMG on native Intel and Apple Silicon; both direct-PKG jobs
passed the previously failing second-home cleanup. Its sole finalizer published
exactly 34 nonempty assets, the managed Linux installer smoke passed, and both
legacy-DMG bridge smokes passed. Post-public Windows/updater run `32871841072`
passed all nine applicable jobs. GitHub reports every asset with a 64-hex
SHA-256 digest, `releases/latest` resolves to v4.3.12, and representative
managed, Windows, macOS, and Linux stable download URLs return HTTP 200.
`https://reports.qubetx.com/` returns HTTP 200 and its deployed bundle uses
versionless `releases/latest/download` links, so no homepage source deployment
was required. AMD64 Linux laptop, Raspberry Pi, and the separate Alienware
v4.2.2 UAC task remain open and are not inferred from hosted release proof.

### v4.3.11 — Native Mac validation fix-forward (as of 2026-08-25)

Release status: exact source and crates.io publication completed; its GitHub
draft exists but remains private. Tag `v4.3.11` points to exact source
`c88ddc21d902ccf21158585dd60b89d37650424b`. Exact-main CI `32864501691`,
automatic trusted-OIDC crates run `32864502146`, native Apple preflight
`32865435959`, all 13 Release jobs in `32865635948`, and Windows Installers
`32866237615` passed. Private Windows validation `32866624445` passed every
channel and transition job. Draft `376514152` reached exactly 30 assets. macOS run
`32866237569` built, signed, and notarized both artifacts. Both native jobs
proved the real managed-install rejection and preserved the existing managed
binary/receipt with no native payload/receipt, then failed only because the
test harness tried to remove its second-home fixture from root-owned `/Users`
without privilege. The publisher and public smokes skipped; nothing became
public. v4.3.12 fixes forward without moving or mutating v4.3.11.

Local release-source evidence on 2026-08-25: formatting; warnings-denied
workspace/all-target Clippy; 185 unit tests and 22 integration tests; 39-file
locked package inventory; locked publish dry-run; optimized workspace build;
RustSec audit of 221 locked dependencies against 1,226 loaded advisories;
cargo-dist 0.31.0 plan; structural actionlint; standalone ShellCheck for every
release script/wrapper plus the exact extracted PKG `preinstall`; managed-
installer transaction fixtures under Git Bash, PowerShell 7, and Windows
PowerShell 5.1; pinned-Inno parsing under both PowerShell hosts; and the full
executable release-provenance suite passed. Release-binary table, ASCII, fast
JSON, and full JSON smokes passed; fast JSON measured 259.6 ms and full JSON
2119.2 ms on the Alienware. Windows CPU temperature remained `null`, and the
reported 52 C NVIDIA temperature exactly matched direct `nvidia-smi`. Product
code and benchmark-sensitive paths are byte-for-byte unchanged from v4.3.10;
no performance gain is newly claimed.

### v4.3.10 — Mac checksum and staged Windows validation fix-forward (as of 2026-08-25)

Release status: exact source and crates.io publication completed; its GitHub
draft exists but remains private. Tag `v4.3.10` points to exact source
`e8b0bb73f895f3c2b2d2f62fd39df5846db8f526`. Exact-main CI
`32854836544`, automatic trusted-OIDC crates run `32854836651`, native Apple
preflight `32855676983`, all 13 Release jobs in `32855768841`, Windows
Installers `32856291489`, and private Windows Installer Validation
`32856682126` passed. Draft `376446284` reached exactly 30 assets.

macOS run `32856291645` built, signed, and notarized the universal PKG and
compatibility DMG, then both native validation jobs stopped on one harness
assertion: PackageKit emitted its normal generic `PKInstallErrorDomain Code=112`
with `NSFilePath=./preinstall` instead of repeating the preinstall script's
human recovery message. No publisher ran and nothing became public. PR #28
changed only that validation boundary; exact-head CI `32859056143` and Release
plan `32859054543` passed, it merged as
`e55c71bd35d410cc0abda5419168c5384f92690a`, and exact-main CI
`32859831814` passed. Recovery run `32860673370` then correctly refused to
reuse the old tag because its source did not equal protected `main`. v4.3.11
therefore fixes forward without moving or mutating v4.3.10.

### v4.3.9 — Apple inventory and Windows attestation fix-forward (as of 2026-08-25)

Release status: exact source and crate publication completed; the GitHub draft
exists but remains private. Tag and main resolve to exact commit
`a4a75e975ebceba90a585deeb4767a4546504a18`. Exact-main CI `32848574652`
passed 20/20, trusted-OIDC run `32848574607` published exact unyanked v4.3.9,
and native Intel/Apple Silicon credential preflight `32849403638` passed.
Tagged Release `32849508590` passed all 13 jobs and created exact private draft
`376401700` with 24 assets; Windows Installers `32850002419` passed and
extended that same draft to exactly 30 assets.

macOS run `32850002313` bound the exact source artifacts, passed both installer-
identity preflights, prepared the correct signer input, and verified all three
checksum payloads. Final job `97808652164` then stopped before any Apple
credential use because a locale-sensitive `sort` comparison expected a
different capitalization order. Private Windows validation `32850359079`
passed all other installer, managed, Cargo, portable, transition, rollback,
registration, PATH, and uninstall cases; only Global MSI and Global EXE failed
when the hidden production worker tried its anonymous exact-tag URL while the
release was intentionally private. The private proof attestation and every Mac
publication/public-smoke job skipped. Nothing became public; v4.3.10 fixes
forward without moving the tag or mutating the draft.

Current local candidate evidence on 2026-08-25: formatting; warnings-denied
locked Clippy; 185 unit tests, 22 integration tests, and the doc test; locked
release build; 39-file package inventory; locked publish dry-run; RustSec audit
(221 dependencies against 1,226 loaded advisories); cargo-dist 0.31.0 plan;
structural actionlint; standalone ShellCheck including the extracted exact PKG
`PREINSTALL`; PowerShell parser; managed-installer transaction fixtures under
Git Bash, PowerShell 7, and Windows PowerShell; Apple staging compatibility;
and the full executable release-provenance suite passed. Negative provenance
mutations rejected Apple producer/consumer drift plus missing, job-scoped,
workflow-scoped, duplicated, substituted, or post-verification inherited
Windows authorization. Live v4.3.9 full/fast table, JSON, and ASCII smokes
passed: Windows CPU temperature
remained `null`, and the report's 52 C NVIDIA value was consistent with the
direct 53 C reading. Independent review corrected factual ledger and token-
scope claims, then exposed the child-process token inheritance repaired by the
scrub/order regression. Final exact-head review and hosted/native/public gates
remain open; these local results do not satisfy them.

### v4.3.8 — Published crate; exact private draft, failed Apple input inventory

Release status: exact source and crate publication completed; the GitHub draft
exists but remains private. Tag and main resolve to exact commit
`0b726a854666ed73e42fda675645a097fa887824`. Exact-main CI `32842065507`
passed 20/20, trusted-OIDC run `32842065501` published unyanked v4.3.8 with
checksum `f54d59c8ed3e9b02df7da0c412b079262c3f46292bd400432371875ad0b5c535`,
and native Intel/Apple Silicon credential preflight `32842865442` passed.

Tagged Release `32842969776` passed all 13 jobs and created exact private
24-asset draft `376357745` for the same tag/target. Automatic macOS Universal
Package run `32843468883` successfully resolved the private draft, froze the
exact Release-run Apple/source bytes, and passed both installer-identity
preflights. Its uncredentialed prepare job `97787965884` then failed
deterministically because the frozen artifact contained the intended six files
while the consumer's exact inventory listed only the four archives/sidecars.
All package-build, sign/notary, final-publisher, and post-public smoke jobs
skipped. Automatic Windows Installers run `32843468892` also failed
deterministically: build job `97787896541` reached `Install the pinned official
Inno Setup 6.7.3`, where `gh release verify-asset` had no `GH_TOKEN` after the
build-job hardening. Windows publication skipped, the draft remained private
at exactly 24 assets, and nothing became public. The tag and draft are
immutable evidence; v4.3.9 fixes forward.

The working permission split gives fresh no-checkout resolver/freezer jobs
`contents: write` only because push access is required to enumerate and freeze
private Release state. Checked-out builders and every job that executes
candidate installers, wrappers, archives, or product code use read-only GitHub
authorization and consume immutable internal artifacts; fresh no-checkout
publisher steps are the only steps that perform a mutation on the bound draft.

Observed pre-tag v4.3.8 working-tree evidence on 2026-08-25:
`cargo fmt --all -- --check`,
locked workspace Clippy with warnings denied, all 207 unit/integration tests
(185 unit plus 22 integration), locked release build, and `cargo audit` passed
(221 dependencies checked against 1,226 loaded advisories; no vulnerabilities).
Cargo-dist 0.31.0 `dist plan` passed. The full executable release-provenance
suite passed twice; managed shell and PowerShell transaction fixtures passed,
including PowerShell under both `pwsh` and Windows PowerShell 5.1. ShellCheck
passed every script/wrapper plus the extracted exact PKG `PREINSTALL`; both
PowerShell hosts parsed `scripts/install-pinned-inno-setup.ps1`; actionlint
passed the changed workflows with embedded ShellCheck disabled; and
`git diff --check` passed. An isolated live `file://` probe of v4.3.7's raw
cargo-dist installer installed exact `tr300 4.3.7`. Fast/full table and JSON
runtime smokes plus ASCII output passed. Seven alternating full-mode runs of
the exact v4.3.8 candidate and installed v4.2.2 measured medians of 2094.4 ms
and 5134.0 ms respectively: v4.3.8 remained below 2.5 seconds and was 59.2%
faster (2.45×). Eleven alternating fast-mode runs measured 247.1 ms and
246.2 ms respectively (+0.4%); this is background-level and supports no fast-
mode gain claim. Direct `nvidia-smi` reported 54 C while the candidate reported
53 C, and Windows CPU temperature remained JSON `null`. Actionlint 1.7.12
passed every workflow with its embedded ShellCheck integration disabled, and
standalone ShellCheck 0.11.0 passed every tracked shell script; the combined
Windows-host invocation wedged without a diagnostic, so the combined Linux
hosted gate was therefore the authoritative result. The pre-commit 39-file package
inventory and locked publish dry-run passed with `--allow-dirty`; their binding
clean-tree repeats and the hosted gates later passed as recorded above. These
local results do not imply complete GitHub publication or physical Linux/Pi
acceptance.

### v4.3.7 — Published crate; exact private draft, failed downstream visibility

Release status: exact source and crate publication completed; the GitHub draft
exists but remains private. Tag and main resolve to exact commit
`b9aa12850720b49c120c6465cefd094a843c5fc4`. Exact-main CI `32834399658`
passed, trusted-OIDC run `32834399800` published unyanked v4.3.7 with checksum
`225ccf12c8b1d844f74ffe18ac8164ee4fc3cbe96214e3b864f9606ddbd5554c`,
and native Intel/Apple Silicon credential preflight `32835377627` passed.

Tagged Release `32835470143` passed all 13 jobs: plan, all six platform builds,
both fresh Apple signing/notarization jobs, global assembly, exact fixed-asset
preparation, host, and announce. It created private stable draft `376309349`
for exact tag/target `v4.3.7` /
`b9aa12850720b49c120c6465cefd094a843c5fc4`, with exactly 24 expected nonempty
assets. Windows Installers `32835918254` and macOS Universal Package
`32835918239` then failed in their initial read-only provenance resolvers: each
received zero matching private-draft records. Their build, credential, and
publisher jobs skipped; Windows validation skipped, no assets were added, and
nothing became public. The tag and draft are immutable evidence; v4.3.8 fixed
forward.

The v4.3.7 candidate had already passed the complete local gate: formatting,
Clippy with warnings denied, all 208 unit/integration/doc tests, release build,
RustSec audit, cargo-dist 0.31.0 plan, actionlint/ShellCheck, the full executable
provenance suite, Apple staging compatibility, managed-installer transaction
fixtures, the 39-file package inventory, publish dry-run, and fast/full table,
JSON, and ASCII smokes. Two independent reviews found no blocker. Seven
alternating full-mode runs against installed v4.2.2 measured medians of 5140.3
ms and 2102.1 ms (59.1% faster; 2.45×). Eleven alternating fast-mode runs
measured 241.0 ms and 242.3 ms (+0.6%, statistically unchanged and not a
speedup claim). Windows CPU temperature remained absent/JSON `null`; the
reported 53 C NVIDIA temperature matched direct `nvidia-smi` at 53 C.

### v4.3.6 — Published crate; correct private draft, failed checksum handoff

Release status: exact source and crate publication completed; a second correct
GitHub draft exists but remains private. PR #23 head
`ebb4f76a87b7d3eaea7970dce9cb35c68332723c` passed Release plan
`32829236145` and all 20 PR CI jobs in `32829236226` after one macOS ARM runner
cleanup rerun. It merged as `9ab392f4df56aa8824f5a8627f940eaee0b62b44`;
exact-main CI `32830286853` passed 20/20, trusted-OIDC run `32830286932`
published unyanked v4.3.6 with checksum
`4ebfb22c54355c489f48f79aa5a6bd5a72f3fc0a7285201885957081ce1bd427`,
and native Intel/Apple Silicon credential preflight `32830369613` passed.

The executable host fixture extracts the production asset/list/create/list/ID
sequence and reproduces the real API split: a draft is visible in the
authenticated collection while the by-tag endpoint returns 404. It accepts one
exact 24-asset draft and rejects a pre-existing match on page two before any
creation, duplicate matches, wrong targets, public or prerelease state,
missing/extra assets, and zero-byte assets. Tagged Release `32831292249` passed
its plan, all six platform builds, both fresh Apple signing/notarization jobs,
global assembly, and exact 24-asset preparation. Host job `97751759346`
created and revalidated private draft ID `376283574` for exact tag/target
`v4.3.6` / `9ab392f4...`, with all 24 expected nonempty assets. Its final
checksum lookup expected `*tr300-installer.sh`, while the immutable prepared
manifest contains `tr300-installer.sh`; the empty result failed the following
64-hex assertion. Announcement and every downstream workflow skipped. The
draft stays private and the tag is immutable; v4.3.7 fixes forward.

The corrected local candidate passed formatting, Clippy with warnings denied,
all 208 unit/integration/doc tests, release build, RustSec audit, cargo-dist
0.31.0 plan, actionlint/ShellCheck, the full executable provenance suite,
Apple staging compatibility, the 39-file package inventory, publish dry-run,
and fast/full table, JSON, and ASCII smokes. Seven alternating full-mode runs
against installed v4.2.2 measured medians of 5147.8 ms and 2112.4 ms (59.0%
faster); 11 alternating fast-mode runs measured 302.8 ms and 312.9 ms (+3.3%,
within the non-regression band and not a speedup claim). Windows table/ASCII
output omitted CPU temperature, JSON retained `cpu.temperature_c: null`, and
the reported 53 C NVIDIA temperature matched direct `nvidia-smi` at 53 C.

### v4.3.5 — Published crate; correct private draft, failed host assertion

Release status: exact source and crate publication completed; a correct GitHub
draft exists but remains private. PR #22 head
`f9aac4f7e4601402e34c0959f790d587bdabab76` passed all 20 CI jobs in
`32823394621`, Release plan `32823394660`, and focused review. It merged as
`42879b4af0699148aea46a841e76aa5fc1673786`; exact-main CI `32823922777`
passed 20/20, trusted-OIDC run `32823922726` published unyanked v4.3.5 with
checksum `a5facb0b31419f128e85f74c8636bf134388212b68937bf795bf498924c99032`,
and native Intel/Apple Silicon preflight `32824834401` passed.

Tagged Release `32824925889` passed plan, all six platform builds, both fresh
Apple signing/notarization jobs, global assembly, and the repaired exact
24-asset preparation. Host job `97731923914` successfully created private draft
ID `376242296` for exact tag/target `v4.3.5` / `42879b4...`, with all 24 expected
nonempty assets. Its immediate `GET /releases/tags/v4.3.5` assertion then
returned 404 because that endpoint does not expose drafts. The Release run
failed, Windows/macOS workflow-run consumers skipped, and nothing became
public. The draft stays private and the tag is immutable; v4.3.6 fixes forward.

### v4.3.4 — Published crate; failed-closed release-metadata preparation

Release status: exact source and crate publication completed, but no GitHub
Release or draft exists. PR #21 head
`a631e971786682bc823b3351e4cf3a569afe491f` passed all 20 CI jobs in
`32819974330`, Release plan `32819974234`, and independent review. It merged as
`ed22545e444f968296d5a34cbc27a0a205e92ae0`; exact-main CI `32820725614`
passed 20/20, automatic trusted-OIDC run `32820725583` published unyanked
v4.3.4, and native Intel/Apple Silicon preflight `32821497928` passed. A fresh
crates.io record matched checksum
`b74d1aec64b44f5f7f56d284dcb89dd44f1d6b2aa18400e49adb2acb27cbd304`.

Tagged Release `32821575317` passed its plan, all six platform builds, both
fresh Apple signing/notarization jobs, and global artifact assembly. This
proves the v4.3.4 exact tar-mode repair against real cargo-dist output. The
uncredentialed preparation job `97721850618` then wrote the result of a
metadata predicate (`true`) to `dist-manifest.json`; its next projection failed
with `Cannot index boolean with string "announcement_title"`. The prepared
artifact was never uploaded, host/announce skipped, all downstream workflows
skipped, and no draft or public release was created. The tag is immutable;
v4.3.5 fixes forward.

### v4.3.3 — Published crate; failed-closed tar-mode staging

Release status: exact source and crate publication completed, but no GitHub
Release or draft exists. The immutable v4.3.2 tag exposed a deterministic
producer-contract mismatch before credential use: pinned cargo-dist 0.31.0
writes each checksum record followed by a blank line (`LF LF`), while the new
exact Apple guard modeled one `LF`. The v4.3.3 correction byte-validates that
raw form, validates the corresponding eight-record `sha256.sum`, and only then
canonicalizes all public sidecars and the aggregate to one terminal `LF`.
Extracted-workflow fixtures accept the exact downloaded form and reject
one-/three-LF, CRLF, same-length trailing garbage, signed-sidecar drift, and
aggregate drift without changing rejected fixture files. The complete local
candidate gate passed: locked formatting and warnings-denied Clippy; 185 unit
and 22 integration tests; optimized build; 39-file package inventory and
publish dry-run; RustSec audit over 221 dependencies; cargo-dist 0.31.0 plan;
full and focused executable provenance fixtures; structural actionlint plus
direct ShellCheck/Bash syntax; and fast/full table, JSON, and ASCII runtime
smokes. The release binary reported v4.3.3; sample fast/full table runs were
236.1 ms and 2108.5 ms, Windows CPU temperature stayed null, and the reported
53 °C NVIDIA value matched direct `nvidia-smi`. PR #20 exact head
`a0d6edf1655c441faf6b2e43dbc5dfdb1dcacf1d` passed all 20 CI jobs in
`32813881136`, Release plan `32813881154`, and independent review. It merged as
`cf1ac838ac582569bb7d3ea2c76b5773b44a4083`; exact-main CI `32814328977`
passed, automatic trusted-OIDC run `32814329178` published unyanked v4.3.3,
and native preflight `32815263338` passed. A fresh crate download matched
checksum `5490f9329c29869e912aeb1c552c30434fde2e5aae17521ed89334d7d3851b91`.
Tagged Release `32815338720` then passed its plan and all six platform builds,
but Apple signer jobs `97703044073` and `97703044100` rejected the producer's
safe full POSIX tar modes before signing, notarization, upload, or draft
creation. Every downstream publication workflow skipped. The tag is immutable;
v4.3.4 fixes forward.

### v4.3.2 — Published crate; failed-closed checksum staging

Release status: exact source and crate publication completed, but no GitHub
Release or draft exists. PR #19 head
`8b78d6de86f74deaaec0ba21be99b05f757a233a` passed CI `32809107588`, Release
plan `32809107593`, native Intel/ARM Bash 3.2 staging, and independent review.
It merged as `c246ded23a93f8c383498989a334268442ec2e57`; exact-main CI
`32809616793` passed and automatic trusted-OIDC run `32809616807` published
unyanked v4.3.2. A fresh crate download matched checksum
`d6b1976c000a3fb06a4ee7b6cfaf410352e6e518076d840cb817232a0c511c`, and
tagless native preflight `32810343902` passed. Tagged Release `32810420213`
then passed its plan and all six platform builds, but Apple signer jobs
`97689121553` and `97689121586` rejected cargo-dist's valid two-LF raw
sidecars before signing, notarization, upload, or draft creation. Every
downstream workflow skipped. The tag is immutable; v4.3.3 fixes forward.

### v4.3.1 — Published crate; failed-closed Apple packaging

Release status: exact source and crate publication completed, but no GitHub
Release or draft exists. PR #18 head
`497963675d8a4fe08b34cc649ab55b02bbc1c9c2` passed all 20 jobs in CI
`32799513518` and Release plan `32799513464`. It merged and tagged at exact
`07e0e3ae265eb70856eb5ee0602beb11850ea00d`; exact-main CI `32800131846`
passed, automatic trusted-OIDC crates run `32800131893` published unyanked
v4.3.1, and a fresh download matched crates.io checksum
`cc7fc5798661b9b77eb7327cdaddbe5f12d2f17c42dafe0badfc992b4ee2624d`.
Native credential preflight `32800830054` passed on Intel and Apple Silicon.
Tagged Release `32800944635` then passed its plan and all six platform builds,
but fresh Apple signer jobs `97662081638` and `97662081687` failed immediately,
before signing or upload, because macOS `/bin/bash` 3.2 rejected `declare -A`;
the following `mapfile` was incompatible as well. Hosting, announcement, and
all downstream publication jobs skipped, and no draft was created. An unchanged
rerun cannot consume corrected workflow code; v4.3.2 is the required
immutable-tag-safe fix-forward.

### v4.3.0 — Published crate; failed-closed GitHub packaging

Release status: v4.2.2 remains the last complete GitHub distribution. Exact
v4.3.0 is publicly available and unyanked on crates.io with
`trustpub_only=true`, but no v4.3.0 GitHub Release or draft exists.
Release-chain hardening exact head
`8ea060f` passed complete local, hosted, security, and native fixture gates and
merged through PR #15 as `1ffb0cc`; exact-main CI `32759430269` then passed all
19 jobs. The local PR #14 branch integrated hardened `main` through merge
`4e962b6` and source/test head `8471d95`, then final head `8f5919b` passed the
complete local gate, controlled benchmark, zero-finding full/delta security
scans, all 19 jobs in CI `32764677640`, release plan `32764677784`, independent
review, and every review thread. PR #14 merged as
`2f997d2e1a1dac764ca170abd0c227264858a8c9`; exact-main CI `32766014047` passed
all 19 jobs. Release-automation PR #16 head `57b2597` then passed all 19 CI jobs
in `32790636744` plus release plan `32790636676`, merged as `75e7092`, and
exact-main CI `32791121107` passed 19/19. Automatic crates run `32791618652`
proved the exact-SHA validator, then crates.io rejected the trusted-publishing
exchange before issuing a crates.io publish token
because trusted publishing does not support a `workflow_run` event. Publisher
PR #17 fixed that trigger and merged as `c788029d`; exact-main CI
`32794371259` attempt 2 passed, and automatic run `32794371283` attempt 2
published exact v4.3.0 through trusted OIDC. The public checksum is
`bef6e299d9e29e192a87875867516c38081c8b0f1efb6df5a14e3c7c5c6f0dad` and
trusted provenance binds the crate to that SHA/run. Fresh Apple identity
preflight `32795757823` passed on Intel and Apple Silicon with all release work
skipped. Immutable tag `v4.3.0` then triggered Release `32795846831`; the
official pinned cargo-dist installer completed, but its normal
`dist.exe`/`cargo-dist.exe` hard link made `.LinkType` nonempty and the new
guard rejected it. The run failed before signing, hosting, or draft creation.
An unchanged rerun is deterministic. v4.3.1 repaired that Windows bootstrap,
then exposed the separate Apple system-Bash gap recorded above; v4.3.2 is the
required final fix-forward.

- **Integrated local qualification — pass through source/test head `8471d95`:**
  locked fmt; warnings-denied workspace/all-target Clippy; 185 library and 22
  integration tests; release build; 39-file package list; locked publish
  dry-run with no upload; RustSec audit of 221 dependencies; cargo-dist 0.31.0
  plan; actionlint; source and extracted-preinstall ShellCheck; release
  provenance fixtures; Bash, PowerShell 7, and Windows PowerShell managed-
  transaction fixtures; pinned-Inno parser; Linux/macOS cross-target
  check/Clippy; and full/fast table, JSON, and ASCII smokes. Three independent
  final reviews reported no source or release-security P0–P3 finding; the
  documentation review's state corrections are incorporated here. The hosted
  exact-head result is recorded above; signed/tagged gates remain separate.

- **Earlier repaired-code local gates — pass on exact head `56b92d7`:** locked fmt; warnings-denied
  all-target/workspace Clippy; 173 library and 22 integration tests; release
  build; 39-file package list; publish dry-run (no upload); audit of 221 locked
  dependencies; cargo-dist plan; actionlint and shellcheck; Linux/macOS cross-
  target check/Clippy; and full/fast table, ASCII, JSON, and thermal runtime
  smokes all passed. Exact repaired-head hosted CI is recorded above.
- **Windows thermal contract:** only an already-detected NVIDIA adapter may
  trigger `nvidia-smi`, and its timeout follows the active collection mode.
  A trusted answer renders `GPU TEMP` and a numeric
  `cpu.gpu_temperature_c`; failure remains absent/`null`. Windows CPU
  temperature is deliberately always absent/`null`: ACPI thermal-zone identity
  cannot establish that a zone belongs to the CPU. No ACPI CPU probe is part of
  the candidate acceptance surface. A targeted post-repair Alienware smoke
  recorded `GPU TEMP` at 54 °C in both full and fast modes, with CPU temperature
  `null`; one ASCII invocation had 49 nonempty lines and every line was exactly
  51 display columns.
- **Recorded Windows latency benchmark:** seven alternating Alienware m16 R2
  full-mode runs per version against integrated source/test head `8471d95`
  produced medians of 5146.9 ms for the installed v4.2.2 baseline and 2120.2 ms
  for the candidate, a reduction of about 3026.6 ms (58.8%) and a 2.43× runtime
  ratio. Eleven alternating fast-mode runs per version produced medians of
  257.3 ms and 260.4 ms; the candidate's +1.2% difference is background-level,
  so make no fast-mode gain claim. Candidate JSON kept Windows CPU
  present-and-`null`; its 54 °C GPU value exactly matched direct `nvidia-smi`.
  Independent reviewer runs reproduced the material full-mode improvement and
  statistically unchanged fast behavior.
- **Linux thermal contract:** both modes use pure sysfs. CPU/GPU selection is
  deterministic, chooses the hottest plausible healthy sensor within the
  preferred class, rejects faulted/unreadable/malformed channels, recognizes
  `soc_thermal`, and falls back only to CPU/SoC-labeled thermal zones. Fixtures,
  output parity, and Linux cross-target check/Clippy passed locally; hosted
  Linux x86_64 and ARM64 feature-baseline tests/builds also passed. Physical
  sensor acceptance remains open on the AMD64 laptop and Raspberry Pi.
- **Linux battery contract:** reject explicit `scope=Device` and `present=0`
  evidence; accept well-formed `*_now` or `*_avg` corroboration, including
  valid signed current/power readings; cross-validate compatible energy/charge
  pairs; and choose deterministically. These rules harden plausible
  misattribution paths but do not prove which sysfs node produced the historical
  Raspberry Pi "30%" report.
- **macOS contract:** the `pmset` fallback requires a recognized
  `-InternalBattery-N` record and cannot use an unrelated percentage. macOS
  reports no thermal values in v4.3. Cross-target check/Clippy passes locally,
  and hosted Intel/Apple Silicon tests, builds, and Apple Silicon speed gate pass.
- **Physical gates still open:** capture the Raspberry Pi's real
  `/sys/class/power_supply/*` and thermal layout, then run the full
  thermal/battery/output matrix there; run the corresponding matrix on the
  AMD64 Linux laptop. Hosted Linux fixtures do not close either physical gate.
- **Release-chain hardening closure:** exact head `8ea060f` passed the complete
  local gate, five sealed complete-coverage security scans with zero findings,
  all 19 jobs and 26 reported checks in CI run `32758484378`, and release-plan
  run `32758484335`. Both native Intel and Apple Silicon PackageKit fixtures
  passed the preinstall-only refusal, no-mutation invariants, and clean-package
  control before PR #15 merged as `1ffb0cc`. These results qualify the hardened
  release chain; the final integrated v4.3 product head is qualified separately
  above.
- **Mac transaction finding:** exact hardening head `dae0857` CI run
  `32710504501` passed workflow validation, formatting, Clippy, Linux/Windows
  tests and release builds, audit, cargo-dist, Windows installer custody, and
  speed gates. Both native Mac architectures then proved that Apple Installer
  retained `/usr/local/bin/tr300` after the deliberate failing `postinstall`,
  even though the old managed binary and receipt restored exactly. That design
  was release-blocking and directly motivated the preinstall-only policy below.
- **Superseding package policy:** the candidate direct PKG contains exactly one
  non-mutating `preinstall`; it rejects the standard managed binary or receipt
  paths (`~/.cargo/bin/tr300` and
  `~/.config/tr300/tr300-receipt.json`) in every `/Users` home, including both
  classes of safe dot-prefixed entry, plus all eligible local Directory Service
  homes, independent of console or launch environment, before payload or native
  receipt creation. `/Users` itself must first be a real listable directory, and
  the exact fixed parent levels are then enumerated non-recursively;
  symlinked, non-directory, permission-denied, or I/O-failed intermediates block
  the package instead of being interpreted as absent. Fixed ASCII components
  are matched case-insensitively so default APFS/HFS+ aliases and conservative
  case-sensitive-volume variants cannot hide ownership; more than one folded
  match is blocking ambiguity. It ships no migration probe,
  rollback helper, or `postinstall` and
  never mutates user-owned managed state as root. Directory Service plist
  handling is constrained to pre-macOS-12-compatible `plutil -lint` plus
  escaped-key `PlistBuddy` array reads. Sentinel-framed capture preserves data
  newlines through the one-line validation instead of command-substitution
  normalization; CI forbids newer typed extraction flags and exercises a real
  trailing-newline Directory Service record through PackageKit. The
  component PKG also rejects every target volume except `/`; the exact package
  fixture must prove alternate-volume refusal leaves no target payload or
  receipt. The signed candidate is byte-bound to that reviewed preinstall. A
  real pre-macOS-12 PackageKit run remains a separate compatibility
  qualification. UID 501–4294967295 accounts with missing, offline, or otherwise
  uninspectable homes deliberately block the PKG until the home/Directory
  Service record is repaired; keeping the managed installer is the supported
  alternative, not bypassing the gate. Native PackageKit fixtures include a
  custom home owned by UID 3000000000 and require values above UInt32—including
  both 4294967296 and an 11-digit value—to fail closed before payload or receipt
  creation. Arbitrary custom Cargo/cargo-dist/XDG
  locations remain outside this PackageKit-visible inventory and must not be
  claimed as detected.
- **Supported channel transition:** managed-to-PKG requires a refresh or exact
  reinstall through the v4.3-or-later managed installer, receipt-aware Complete
  uninstall, and then a clean PKG install. Complete must preflight exact
  cargo-dist provider/app/prefix evidence
  before profile mutation and transactionally remove the running binary and
  receipt. Raw Cargo stays binary-only; malformed, foreign, linked, or changed
  receipts fail closed. Exact PKG-to-managed takeover remains supported.
- **Pre-tag native fixture acceptance — pass:** hosted `macos-15` and
  `macos-15-intel` proved the hardening fixtures for binary-only, receipt-only,
  pair, malformed, broken-link, second-home, custom-home, and alternate-volume
  conflicts on PR #15 and again on exact `main` in jobs `97534440875` and
  `97534440916` of CI `32759430269`.
- **Signed/tagged release-native acceptance still open:** the future signed
  v4.3 release candidate must
  repeat the applicable transition contract and prove those managed-conflict
  cases leave all old bytes and native payload/receipt state unchanged; then
  prove clean install,
  same-version repair, v4.2.2 native upgrade, and the checksum-bound public
  v4.2.2 managed wrapper -> rejected candidate PKG -> candidate managed refresh
  -> receipt-aware Complete -> candidate PKG sequence, plus PKG-to-managed
  takeover, trust, report/update modes, and uninstall inventory. Both managed
  executions must bind wrapper, raw cargo-dist script, and selected archive
  asset IDs/sizes/digests before and after; the candidate wrapper embeds the raw
  script digest, and both the historical and candidate macOS children receive a
  private `/usr/bin/shasum`-backed `sha256sum` shim so archive verification
  cannot be skipped.
  v4.2.2 evidence below is historical and does not qualify the new package
  contents.

### v4.2.2 — 2026-07-18 (published package-transaction fix-forward)

The behavior and evidence in this section describe immutable v4.2.2. The v4.3
Mac policy above explicitly supersedes its automatic managed-to-PKG direction.

- **Immutable release qualification:** final source
  `db0f538c82961569a7118b105a20e967b15476f0` passed clean-tree
  `cargo package --locked --list` (39 files),
  `cargo publish --locked --dry-run`, exact-SHA CI 29664547910, crates
  29664653519, Release 29664688035, native macOS 29664824418, Windows
  packaging 29664824432, and Windows transition validation 29664948031.
  crates.io serves unyanked 4.2.2 with checksum
  `1e2aff33305a7eb31ed8ef54691a69de3c101435d8c88a320729940bb9f2f5c1`.
- **Native Mac release evidence:** Intel and Apple Silicon identity preflights
  imported the dedicated Developer ID Installer identity. Both runners passed
  universal-binary architecture/signature checks, direct-PKG and compatibility-
  DMG signing/notarization/stapling/Gatekeeper checks, direct installation,
  receipt/payload/per-file ownership, report/update selection/uninstall, and
  malformed managed-receipt rejection before payload installation. Both also
  replayed the immutable v4.1.3 DMG client's real update selection into the
  v4.2.2 byte-identical direct PKG. This is the required release gate; a
  physical Mac remains optional visual smoke unless a GUI-only defect appears.
- **Hosted Windows release evidence:** all four native channel updates and
  uninstalls, all four native-to-IRM takeovers, fresh same-edition format
  choice, managed PowerShell, Cargo, portable/unknown recovery, origin/edition/
  scope preservation, rollback, cleanup, and one-object JSON passed in 14
  isolated jobs. No hosted job substitutes for the open final Alienware UAC
  ceremony.
- **Fresh public-byte and homepage audit:** all 34 assets are nonempty and use
  stable versionless names; GitHub digests, every sidecar, and `sha256.sum`
  match fresh downloads. Both public wrappers contain the exact v4.2.2 tag and
  no template placeholders. Versionless latest entrypoints for the wrappers,
  four Windows installers, direct PKG, and compatibility DMG matched their
  immutable assets. Homepage merge
  `4829c4430ee917bcb1508c2ea7ac87988ba5e055` passed lint/build/Vercel and is
  live with CLI-first copy and the direct PKG; the DMG is not advertised.

- **Decision under test:** ADR MIC-1 makes the managed CLI installers the
  recommended public path while preserving every proven origin for
  `tr300 update`. A fresh managed/native installer is authoritative user intent,
  including same-version or downgrade repair, but may declare success only
  after the final binary, durable receipt/marker, registration, PATH, and
  absence of a shadowing recognized copy agree. Unknown or conflicting evidence
  fails closed with the stable release recovery URL.
- **Windows implementation:** the public `tr300-installer.ps1` wrapper is rendered
  with one immutable release tag, invokes the internal exact-tag cargo-dist
  script, verifies the new managed receipt/binary, enumerates only TR-300's
  fixed MSI UpgradeCodes and Inno AppIds, and removes those registered products.
  Machine-wide removal uses native UAC; Corporate/user products remain
  unelevated. Exact read-only enumeration on the Alienware found the one natural
  Global MSI product `{E6B1EA35-697A-498B-9CB3-D1D8FB3A3917}` and no competing
  product; the active installation was not changed by this source audit.
  Opposite-edition native MSI/EXE attempts now stop on registration or the exact
  native path before mutation and point to the managed path. Both formats run
  the extracted/embedded candidate's strict dry-run before removing a same-
  edition native product. Hosted disposable jobs must prove all four native-to-managed
  takeovers, both cross-edition safe stops, same-edition format changes, normal
  preserved-channel updates, cleanup, and one-object JSON.
- **Unix implementation:** the public `tr300-installer.sh` wrapper invokes the
  internal exact-tag cargo-dist script and verifies its version/receipt. On
  macOS it removes a native package only after the fixed receipt, root payload,
  per-file package owner, `/usr/local/bin/tr300`, and Developer ID identity all
  agree. The reciprocal PKG postinstall uses the bounded migration action to
  remove an exact managed-shell/Cargo binary and matching receipt. Linux keeps
  the managed-shell channel; raw Cargo remains advanced/unmanaged because Cargo
  has no package post-install hook. Inspection of the generated cargo-dist
  0.31.0 installer confirms that the default path creates the shared
  `~/.cargo/env` guard and wires POSIX/bash/zsh/fish startup files idempotently.
  The published Linux smoke now uses a clean home with PATH modification enabled
  and requires a fresh shell sourcing `.profile` to resolve only the managed
  binary; `--no-modify-path` remains an explicit opt-out, not the release test.
- **Fresh-takeover rollback:** both wrappers snapshot the intended/prior
  managed paths and cargo-dist receipt before mutation. Isolated Linux-shell and
  Windows-PowerShell fixtures replace/delete those files, invoke rollback, and
  require both old binaries plus exact receipt contents to return. Native
  registration is never counterfeited; a partial real native uninstall remains
  visible in failure diagnostics. If a native uninstaller or Mac receipt
  retirement already commits, the verified new managed owner is retained so a
  failed recovery cannot deliberately produce zero working copies.
- **Strict native convergence:** v4.2+ MSI, EXE, and PKG integrations always use
  hidden `migrate-cleanup --strict`; interactive task/checkbox opt-outs were
  removed. An exact cargo-dist receipt is validated before its binary moves.
  Focused fixtures prove a valid binary/receipt pair is removed together with no
  private staging leak and a foreign/malformed receipt preserves the prior
  binary byte-for-byte while returning a strict failure. Hosted package jobs
  now inject that malformed state before every MSI/EXE and PKG attempt and must
  prove byte-for-byte retention plus no rejected native registration/payload,
  then prove normal PATH/registration and duplicate convergence. On macOS the
  exact signed universal binary is embedded as a strict dry-run `preinstall`
  probe, so ambiguity fails before Installer copies `/usr/local/bin/tr300`;
  `postinstall` performs the actual bounded convergence only after preflight.
- **Mac distribution:** the v4.2 series adds a direct universal
  `tr300-universal-apple-darwin.pkg` plus SHA-256 sidecar. It is signed with
  Developer ID Installer, notarized, stapled, and Gatekeeper-assessed. The DMG
  and sidecar remain compatibility assets only for immutable v4.1.x clients and
  contain a byte-identical copy of the direct PKG. Native Intel and Apple
  Silicon jobs install/verify the direct package and replay the real v4.1.3 DMG
  updater bridge; only the visible Installer prompt is substituted in CI. The
  first complete v4.2.x release remains the required real direct-PKG old-to-new
  updater proof.
- **Local code/package evidence:** locked formatting and Clippy pass with
  warnings denied; 164 all-feature unit tests and 19 integration tests pass;
  the optimized release build succeeds; RustSec scanned 221 locked dependencies
  with no vulnerability finding; cargo-dist 0.31.0 plan/generate-check pass; and
  dirty-tree preliminary package-list/publish dry runs package 39 source files
  and compile successfully. PowerShell parsing, actionlint 1.7.12, ShellCheck
  0.11.0, Git Bash syntax, and both managed rollback/unknown-PATH fixtures pass.
  WiX 3.14.1 compiles both MSIs with only the intentional `AllowDowngrades`
  ICE61; Inno Setup 6.7.3 compiles both EXEs. The clean committed-tree and
  hosted/public evidence are recorded above.
- **First exact-SHA hosted attempt:** source `590031dbe8cf4b89d8e9308900ea9c8ed3f80cca`
  passed the real Windows installer source/transition/rollback job, plus Windows
  and Linux Rust jobs, but CI run 29661664992 failed before tagging. Native
  Intel/ARM Mac correctly rejected an unused Mac-only `StagedInstaller::dir`
  method under `-D warnings`; hosted Linux actionlint also found four intentional
  literal-dollar SC2016 sites without annotations and two `! pkgutil` SC2251
  checks whose `errexit` semantics were needlessly implicit. The fix-forward
  removes the unused API, annotates only the exact literal fixtures, and uses
  explicit receipt-present conditionals. No v4.2.0 tag or public artifact was
  created from the failed SHA.
- **Second exact-SHA hosted attempt:** source
  `46f0d3f07f271537622f7d5a795acdcde8700c53` passed native Intel/ARM Mac
  build/tests, all Windows/Linux Rust and performance jobs, RustSec, and the
  complete real Windows installer source/transition/rollback matrix. CI run
  29662005364 stopped only because ShellCheck directive grammar rejects prose
  after `disable=SC2016`. The fix-forward places the explanation on a separate
  comment and keeps the narrow directive. No tag, crate publish, or v4.2.0
  release was produced from this SHA.
- **Third exact-SHA hosted attempt:** source
  `5d799fc1112a4aa98ecd39840f1a46148614f789` again passed every native
  Apple/Windows/Linux product, performance, audit, and real Windows installer
  source job. CI run 29662168432 stopped only on the remaining intentional
  literal-dollar lifecycle guard `cmp "$pkg" "$mount/tr300.pkg"`. The exact
  SC2016 annotation was added and the complete extracted guard block was linted
  locally before repeating the full matrix. No tag, crate, or release was
  produced from this SHA.
- **Immutable v4.2.0 boundary and v4.2.1 reason:** source
  `b61e8b8e5e5ac2c702625360f05b795a4d2b9006` passed complete CI run
  29662326024 and crates run 29662484965; crates.io serves 4.2.0 with checksum
  `ffa4244785999c7e81372f7d2b88bf3ef8e5dc7d636d57a63d90aa9d04bf0707`.
  Tagged release run 29662526880 built all six cargo-dist targets and passed
  signing/notarization for both Apple archives, then failed in the host's
  wrapper assertion before `gh release create`. Both wrappers correctly store
  a pinned tag/release base and internal asset suffix separately; the assertions
  incorrectly required fully expanded URLs, and the shell assertion failed
  first. No v4.2.0 GitHub
  Release or downloadable asset was created. The tag and crate remain immutable;
  v4.2.1 fixes forward by checking every component separately and rendering/
  validating both complete wrappers during pre-tag CI.
- **v4.2.1 local fix-forward evidence:** locked fmt, warnings-denied Clippy,
  164 unit tests, 19 integration tests, optimized build, RustSec audit of 221
  locked dependencies, cargo-dist 0.31.0 plan/generate-check, actionlint,
  direct and embedded ShellCheck, Git Bash syntax, PowerShell parsing, and both
  managed transaction fixtures pass. The executable lifecycle guard renders
  both wrappers with a synthetic immutable tag, rejects placeholders, and
  validates each pinned tag/base/asset component. WiX 3.14.1 compiles the
  Global and Corporate 4.2.1 MSIs with only the intentional downgrade-capable
  ICE61 warning; Inno Setup 6.7.3 compiles both 4.2.1 EXEs. These are local
  package-source results, not hosted install/update evidence.
- **Immutable v4.2.1 boundary and v4.2.2 reason:** exact source
  `b45ec00b528c5707c9effd4f4407dacb2b6ae1b9` passed CI run 29663392937,
  crates run 29663494252, Release run 29663533999, and Windows packaging run
  29663678096. crates.io serves 4.2.1 with checksum
  `1daa1ad4b630e37626b37b2e6a0d09fd7e205fcfeb3df59f6cfd5080a450f3f6`.
  The release host rendered both wrappers, created the release, and passed its
  clean-home managed Linux smoke. macOS run 29663678097 built, Developer ID-
  signed, notarized, and stapled the direct PKG plus bridge DMG; both native
  validators then rejected the malformed managed-receipt case because the
  `postinstall` check occurred after the PKG payload landed. All four Mac assets
  were withheld, leaving an immutable 30-asset incomplete release. Windows
  transition run 29663781604 stopped before installation because prior-release
  selection incorrectly required v4.1.3 to contain the new v4.2-only internal
  raw PowerShell script. v4.2.2 moves the signed strict probe into `preinstall`,
  makes every rollback assertion diagnostic, and separates current-release
  requirements from the historical baseline family.
- **v4.2.2 local fix-forward evidence:** locked fmt, warnings-denied Clippy,
  164 unit tests, 19 integration tests, optimized build, RustSec audit of 221
  locked dependencies, cargo-dist plan/generate-check, actionlint, direct and
  embedded ShellCheck, extracted PKG `preinstall`/`postinstall` ShellCheck,
  PowerShell parsing, Git Bash syntax, both managed rollback fixtures, and the
  complete executable lifecycle guard pass. The public-release resolver proves
  v4.2.1 satisfies the current Windows contract and v4.1.3 satisfies the
  historical baseline contract. WiX 3.14.1 and Inno Setup 6.7.3 compile both
  4.2.2 editions. The Alienware candidate passes full table, fast ASCII,
  full/fast JSON, ordinary no-write, explicit-save/cleanup, console-encoding,
  and 16-physical/22-logical topology checks. These are local source/binary
  results, not native Mac or installed-public-update evidence.
- **First v4.2.2 exact-SHA attempt:** source
  `32a5d967bb973c3cffd598050bbe83e4d1754b6a` passed 18 product, native
  Apple/Windows/Linux, performance, audit, cargo-dist, and real Windows
  installer-source jobs in CI 29664322349. The workflow job stopped only when
  hosted ShellCheck classified the intentionally trap-invoked rollback body as
  SC2317; the newer local ShellCheck classified the same indirection as SC2329.
  The narrowly scoped callback annotation now names both version-dependent
  diagnostics while the executable rollback fixture remains mandatory. The
  failed CI prevented crates publication; no v4.2.2 tag or release was created
  from that failed SHA.
- **Final Alienware UAC continuation:** the natural installation remains the
  sole Global MSI v4.1.3 at `C:\Program Files\tr300\bin\tr300.exe`. The final
  requested retry resolved v4.2.2 once, selected `msi-global`, pinned the exact
  tagged Global MSI, and reached native UAC. Cancellation returned exit 2 with
  exactly one JSON object, `requires_user_action: true`, the exact asset URL,
  and the stable release/manual recovery URLs. It emitted the matching
  stderr-only diagnostic, launched no lasting MSI transaction, changed no
  installed bytes/registration, and left no `consent`, `msiexec`, Setup, or
  TR-300 process. Two older, inert TR-300-only temp fixtures (one cleanup pair,
  one staged MSI) were inspected, removed by exact path, and the final
  `tr300-update-*` scan is empty. This proves safe cancellation and recovery,
  not a successful
  physical v4.1.3 → v4.2.2 transition; task #w422 remains open for a user-
  approved retry and the full post-update matrix. A post-cancellation smoke
  parsed full/fast schema-v1 JSON, rendered Unicode/ASCII tables, measured
  5.136s/0.265s, saved one 1,724-byte Markdown report and removed that exact
  file, and left no generated report. Hardware remained plausible: Windows 11
  Home 25H2, Alienware m16 R2/BIOS 1.21.0/UEFI, `6P + 10E`, 16 physical/22
  logical, Intel Arc plus RTX 4070 Laptop, NTFS C:, about 32 GB RAM, plugged-in
  battery, default-route 10.1.0.51, and DNS 10.1.0.1; unavailable optional
  fields remained null rather than guessed.
- **Alienware candidate functionality/hardware:** the uninstalled release
  binary passes full table, fast ASCII, full JSON, ordinary-no-save, one manual
  Markdown save plus exact cleanup, and UTF-8 code-page restoration. Full/fast
  measured 5.374s/0.748s. It reports Windows 11 Home, Alienware m16 R2,
  motherboard 01HV0T A00, BIOS 1.21.0, UEFI, `6P + 10E`, 16 physical / 22
  logical processors, Intel Arc + RTX 4070 Laptop GPUs, about 32 GB memory, NTFS
  C:, Wi-Fi source 10.1.0.51 with DNS/gateway 10.1.0.1, en-US, and a plugged-in
  battery. The installed v4.1.3 MSI and candidate agree on those fields; this
  does not substitute for the post-publication v4.1.3-to-v4.2.2 UAC update.
- **Release target:** 34 nonempty stable-name assets: the prior 30, direct PKG
  and sidecar, plus internal raw `tr300-dist-installer.ps1` and
  `tr300-dist-installer.sh`. Public commands and filenames remain versionless;
  rendered wrappers and updaters pin the immutable tag only after resolving one
  release. The homepage must not change until exact-SHA CI/crates, all Windows
  jobs, both Apple-native package lifecycles, public-byte/checksum/trust audit,
  and crates.io verification pass.

### v4.1.3 — 2026-07-18 (published Global Windows updater fix-forward)

- **Reason:** the fully published v4.1.2 cargo-dist, Windows, and native
  PKG-in-DMG workflows passed, but isolated Windows transition run 29644024006
  proved a remaining Global updater defect. The old v4.1.1 Global MSI, Global
  EXE, Corporate MSI, and Corporate EXE clients each downloaded and verified
  the correct v4.1.2 asset, reached the matching installer-launch diagnostic,
  then exited `-1073741510` (`0xC000013A`, `STATUS_CONTROL_C_EXIT`) with zero
  stdout lines. Cargo and PowerShell completed their same-channel update/no-op/
  uninstall flows; both fresh-format jobs passed. This distinguishes native
  installer Restart Manager termination from download, checksum, origin, or
  workflow-capture failure. Current v4.1.2 user-scoped clients already contain
  the image handoff; current v4.1.2 Global clients do not, so the correction is
  immutable v4.1.3 rather than altered v4.1.2 bytes.
- **Released implementation:** Global MSI/EXE parents resolve one exact
  release and detected channel, then use native `ShellExecuteExW` with `runas`,
  a returned process handle, and one UAC prompt. The hidden worker accepts only
  `msi_global` or `exe_global`, a plain three-part numeric version, the matching
  installed origin, and an unused absolute private sibling backup. Elevated,
  it renames Program Files `tr300.exe`, runs only the pinned matching installer,
  verifies the original path's version, restores the old image on failure, and
  spawns the new elevated binary to delete the backup after the parent/worker
  release it. UAC cancellation or policy/worker failure returns through the
  normal exit-2/3 strategy path with recovery URLs; no format fallback exists.
- **Local and hosted evidence:** formatting, 158 unit tests, 19 integration tests,
  warning-denying all-target/all-feature Clippy, locked release build, RustSec
  audit (1,166 advisories / 221 locked dependencies), six-target cargo-dist
  plan, actionlint 1.7.12, ShellCheck, Git Bash syntax, and tracked credential-
  material scan pass on the Alienware. WiX 3.14.1 compiled both MSI sources
  (only the intentional `AllowDowngrades` ICE61 warning); Inno Setup 6.7.3
  compiled both EXE sources. The release binary reports `tr300 4.1.3`; fast
  schema-v1 JSON completed in 255 ms, full JSON in 5,113 ms, fast ASCII and
  console-code-page restoration passed, and update JSON was one no-op object
  against public v4.1.2. Manual Markdown save produced a nonempty 1,725-byte
  Downloads report and the test fixture was removed. From committed source,
  `cargo package --locked --list` contained the expected 39 files and
  `cargo publish --dry-run --locked` packaged/verified v4.1.3 without a dirty-
  tree bypass. New unit coverage
  rejects injected/prerelease worker versions and proves Windows command-line
  quoting. The hosted matrix now recognizes the immutable legacy termination
  only from exact native status + zero stdout + matching same-channel launch
  text, waits up to 90 seconds for that transaction, retries MSI error 1618
  only within a bound, and otherwise launches only the exact tagged candidate.
  After one-copy/version/marker/registration/PATH and current no-op proof, the
  Global jobs invoke the new worker for an exact same-version repair and require
  the private backup to disappear. Exact source
  `c5a25617b8b6438b1e7589e7518a1c1bd305ed64` passed CI 29645549130 and
  crates 29645665879 before tagging. Cargo-dist Release 29645718537, Windows
  packaging 29645855695, and disposable Windows validation 29645963379 all
  passed; the latter completed all ten jobs covering every installer family,
  prior/current update behavior, fresh-format choice, portable recovery, and
  uninstall.
- **Native Mac closure:** macOS run 29645855688 built, signed, notarized,
  stapled, mounted, installed, and exercised the universal PKG-in-DMG on Intel
  and Apple Silicon. Attempt 1's ARM job passed every artifact/trust/receipt/
  binary/report check and then returned 2 at the just-published release API
  no-op probe, while Intel passed seconds later. Attempt 2 repeated the entire
  ARM lifecycle, including updater no-op and uninstall, and passed before the
  DMG/sidecar publisher ran. Future jobs pass the read-only Actions token to
  discovery and log captured updater JSON/exit on stderr before assertion so
  this boundary is diagnosable rather than hidden by Bash `errexit`.
- **Fresh public-byte audit:** the non-draft/non-prerelease v4.1.3 release
  targets the exact SHA and contains 30 nonempty stable-name assets. All 12
  `.sha256` sidecars and eight `sha256.sum` entries matched fresh downloads;
  the DMG is
  `a4a784a3e088aa30c1445a34846e53e5ffbce12a3520fb12d07c8547011c7d33`,
  Global MSI is
  `8efbcb5da3281357c26c191b7de029fe475059a15111650afffc28a07e1e48d4`,
  and Corporate MSI is
  `808656e5d409f035a00754cc8a265430389314f1668c82cf75ae864676582381`.
  Nine versionless `latest/download` entrypoints redirected to v4.1.3 and
  byte-matched their exact tagged assets. Release notes contain nine latest
  links and no version-pinned public command. A fresh crates.io archive matched
  the unyanked 4.1.3 API checksum
  `f6efa276105eb6ed869e733ca35ae1cb0e038a6c2169f54fa541039bff79f6eb`.
  Windows installers are still intentionally Authenticode-unsigned under the
  existing ADR; checksum equality is not misrepresented as an independent
  signature. Apple trust is the protected Developer ID/notary/staple evidence
  from the exact public-byte workflows.
- **Alienware public and installed continuation:** the exact public ZIP binary passed
  table and ASCII (32 lines each), schema-v1 fast/full JSON, a one-object
  already-current updater no-op, ordinary no-write, a 1,726-byte manual save
  followed by exact fixture cleanup, and code-page restoration. Three fast
  runs took 293/272/287 ms; full JSON took 5,121 ms. It reported Windows 11
  25H2, Alienware m16 R2, BIOS 1.21.0, UEFI, board 01HV0T A00, Core Ultra 7
  155H, `6P + 10E`, 16 physical/22 logical cores, Intel Arc and RTX 4070,
  Samsung 1 TB NVMe, two populated memory modules/32 GiB, battery OK, a
  default Wi-Fi route and one DNS server. BitLocker remained unavailable to
  the non-elevated probe and is not claimed. After the documented safe 1602
  cancellations, a requested retry first returned MSI 1618 while another
  installer transaction was active and retained v4.0.1. Once that marker
  cleared, the user approved one UAC prompt and the immutable v4.0.1 updater's
  exact Global MSI transaction installed v4.1.3 at
  `C:\Program Files\tr300\bin\tr300.exe`. Restart Manager ended the old parent
  after its download/checksum/launch progress and before final JSON, which is
  valid legacy recovery evidence rather than current-client JSON proof.
  Fresh-shell verification found `where`/`Get-Command` resolving only that
  path, one HKLM MSI product at 4.1.3, legacy plus scoped `msi-global`, one
  machine PATH entry, no user TR-300 PATH, Corporate/Cargo copy, or private
  live-image backup. The installed no-op returned exit 0 and exactly one JSON
  object with current/latest 4.1.3, `install_channel`/`install_origin`
  `msi-global`, and `requires_user_action:false`. Installed fast/full JSON,
  Unicode table, ASCII fast, ordinary no-write, a 1,724-byte manual save with
  exact cleanup, and code-page 437 restoration all passed; fast took 820–824
  ms and full took 5,592–5,628 ms. Hardware fields matched the public-byte
  evidence. One inert `installer.msi` in the old parent's randomized staging
  directory was inspected and removed with the test fixtures; it was not a
  registration, executable, PATH entry, or duplicate install. Keep all
  v4.1.0–v4.1.3 tags/assets unchanged.

### v4.1.2 — 2026-07-18 (published; fixed forward by v4.1.3)

- **Reason:** v4.1.1 completed checkout-safe universal construction and used
  the corrected Xcode 16.4 `lipo <file> -verify_arch ...` form. Native run
  29639898362 then proved the universal binary, PKG, and DMG were signed,
  notarized, stapled, mounted, Gatekeeper-accepted, and installed on both
  Apple Silicon and Intel, but current macOS rejected the legacy
  `pkgutil --verify` option in both validation jobs. No DMG asset published.
  v4.1.2 retains exact receipt ID/version/root scope, expected payload, and
  `pkgutil --file-info` ownership checks, and adds strict installed-binary
  Developer ID identifier/Team/authority proof with supported commands.
- **Windows transition correction:** v4.1.1 Windows validation run 29639998787
  proved the exact-SHA second-hop resolver and clean Global MSI, Corporate MSI,
  Global EXE, Corporate EXE, and Cargo flows. It exposed (1) Windows PowerShell
  inheriting an incompatible PowerShell 7 module path, (2) a test incorrectly
  expecting an already-current portable binary to fail, and (3) an Inno
  `MsiEnumRelatedProductsW` output buffer declared with Pascal Script `var`,
  which made both MSI-to-EXE transitions exit during Setup initialization.
  The initial v4.1.2 hosted replay 29640785777 proved removing `var` was still
  unsafe: Inno Setup 6.7.1 access-violated on the direct DLL call in both
  editions. Older portable recovery/no-mutation passed. Recognized-channel
  updates reached their real strategy but the first workflow hid their JSON
  and stderr behind a generic assertion; the next replay emits both before
  evaluating the result. Cargo cleanup also exposed two registered versions,
  so the matrix now cleans exact package IDs and retains that state as evidence
  until updater convergence is proven. v4.1.2 runs the cargo-dist script in the
  current `pwsh`, prefers `pwsh` for same-channel updates, removes the unstable
  DLL bridge in favor of supported exact ARP registry evidence, and makes the
  hosted matrix install a prior complete stable release before exercising real
  same-channel update, current no-op, older-portable recovery, takeover, and
  uninstall behavior. Exact-SHA CI 29642491361 then passed workflow semantics
  and proved current MSI→EXE takeover before stopping on two target-gating
  warnings and the reverse Global EXE→MSI transition. The latter showed that
  the MSI's Type 34 action had only a relative uninstaller name; both MSI
  sources now read the exact Inno AppId registration's full `UninstallString`
  and launch it from a neutral directory before writing MSI files. Follow-up
  CI 29642711477 proved both Global directions, then isolated Corporate
  MSI→EXE registration discovery. A controlled Alienware install showed the
  no-UAC Corporate per-user MSI registered in HKLM64 even though its payload
  stayed under `%LocalAppData%`; ARP hive is not a reliable scope oracle. The
  supported Inno enumerator now inspects and deduplicates both views of both
  ARP hives, then requires exact edition identity, MSI flag, and GUID product
  key. The corrected local lifecycle proved MSI→EXE and EXE→MSI each left
  exactly one v4.1.2 registration and the matching scoped marker; cleanup left
  no Corporate registration/binary and restored the natural Global MSI v4.0.1
  plus legacy marker. Inno log and exact ARP evidence print on any recurrence.
- **Current local evidence:** formatting, actionlint 1.7.12, ShellCheck 0.11.0,
  Git Bash syntax, warning-denying all-target/all-feature Clippy, 153 unit
  tests, 19 integration tests, locked release build, RustSec audit (221 locked
  dependencies), cargo-dist 0.31.0 plan, 39-file package list, and publish
  dry-run pass. The release binary reports `tr300 4.1.2`; fast schema-v1 JSON,
  all 32 fixed-width ASCII rows, and one-object updater no-op JSON pass. The
  Windows PowerShell child-host failure was reproduced in an isolated temporary
  Cargo/LocalAppData home; direct `pwsh` execution installed v4.1.1 and wrote
  its versioned receipt successfully. Credential-material scan found no private
  key, certificate block, or long base64 payload in tracked source.
  Inno Setup 6.7.3 locally compiles both revised Global and Corporate sources.
  The Alienware's natural Global MSI remains v4.0.1 at the single registered
  Program Files path; a diagnostic updater invocation reached the expected UAC
  boundary and was cancelled before mutation, retaining that baseline for the
  final controlled update.
  A private Alienware Cargo-home fixture reproduced the legacy 4.1.0 → 4.1.1
  failure exactly: Cargo compiled the target, Windows denied moving it over the
  running image (`os error 5`), the old binary remained, and Cargo temporarily
  recorded an empty target package entry. Re-running the fresh exact Cargo
  install after the updater exited converged automatically to one 4.1.1
  registration and binary. v4.1.2 therefore adds a transactional live-image
  rename/restore/verified-cleanup handoff for current and future user-scoped
  Windows channels. Its hidden cleanup action was exercised against valid and
  invalid sibling names: valid backup removed with exit 0; arbitrary name
  refused with exit 2 and remained untouched.
- **Required proof:** finish every clean-tree release gate, exact-SHA CI/crates,
  then require signed archives, all Windows installers/transitions, and native
  ARM/Intel PKG-in-DMG validation to pass before auditing 30 immutable v4.1.2
  assets. v4.1.0 and v4.1.1 tags/assets remain unchanged.
- **Hosted publication boundary:** exact source
  `a94645b9f61432c403c129ef055b8ad2d3876d35` passed CI 29643258539 and
  crates publication 29643384988. Immutable tag `v4.1.2` targets that SHA.
  Cargo-dist 29643419013 passed all six targets and both signed/notarized Apple
  archives; Windows packaging 29643558226 published the Corporate MSI and both
  Inno EXEs; DMG run 29643558237 passed Installer identity preflight,
  universal build/sign/notary/staple, and PKG-in-DMG install/validation on
  native Intel and Apple Silicon before attaching the DMG/sidecar.
- **Validation replay boundary:** first automatic Windows matrix 29643664099
  resolved the complete exact release and passed both fresh-format-choice jobs.
  Its channel jobs then exposed a harness control-flow defect: GitHub `pwsh`
  promoted an immutable old updater's intentional exit 2 to a terminating
  native-command error before the script could inspect its safe-recovery JSON.
  The first correction disabled only that host promotion while retaining the
  strict exit/one-object JSON/old-binary/recovery-link assertions before the
  exact new same-channel installer. This did not change or excuse any v4.1.2
  product asset. Manual replay 29643849174 then showed
  the preference switch alone was insufficient: direct `& tr300 update --json`
  still ended MSI jobs before their first runtime diagnostic. The final harness
  uses `Start-Process` with redirected stdout/stderr and the returned process
  exit code, isolating runner control flow from an old updater or Windows
  Installer/Restart Manager while retaining every result assertion.
  Final replay 29644024006 completed: Cargo, PowerShell, older-portable
  no-mutation/recovery, and both fresh-format-choice jobs passed. The four
  native old-client jobs supplied the exact `0xC000013A` product finding now
  fixed forward in v4.1.3. Public release metadata independently reports a
  non-draft/non-prerelease `v4.1.2` targeting `a94645b...` with exactly 30
  stable-name assets, including both DMG files and all four Windows families;
  release-note inspection found no version-pinned public download/install
  command. Those bytes remain immutable and are historical evidence, not the
  final v4.1.3 updater qualification.

### v4.1.1 — 2026-07-18 (published archives; DMG fixed forward in v4.1.2)

- **Reason:** v4.1.0 exact-SHA CI, crates publication, and all signed
  cargo-dist archives succeeded. Supplemental macOS run 29639135342 then
  failed before producing a DMG because `actions/checkout` cleaned the
  architecture archives that the preceding step had downloaded inside the
  workspace. Separately reproduced Xcode 16.4 evidence showed that both the
  builder and installed-binary gate used the rejected
  `lipo -verify_arch ... <file>` order. v4.1.0's tag and assets remain
  untouched; v4.1.1 checks out first, downloads second, and uses
  `lipo <file> -verify_arch ...` throughout the artifact lifecycle.
  Windows packaging run 29639135337 succeeded, but second-hop validation run
  29639224625 skipped because chained `workflow_run` context reported
  `head_branch=main`. v4.1.1 resolves exactly one immutable release from the
  successful upstream run's exact SHA and refuses ambiguous matches.
- **Publication boundary:** exact source
  `09afdc6ae5cbff1a497e6cec07c4cf1b36d2557b` passed CI 29639632790, crates
  29639731682, signed archive Release 29639767064, and Windows packaging
  29639898355. crates.io checksum is
  `a5b406416192bcf6c0592bd2b300141f20e01abe2a17385a24d85696e8f8acdd`.
  DMG run 29639898362 failed closed after successful construction/trust/install
  because the removed `pkgutil --verify` option rejected both native validators;
  publish was skipped. Windows matrix 29639998787 was partial as documented in
  the v4.1.2 entry. This is not a 30-asset complete-distribution claim.
- **Local candidate gates:** formatting; actionlint 1.7.12 with ShellCheck;
  direct ShellCheck and Git Bash syntax; warning-denying all-target/all-feature
  Clippy; 150 library and 19 integration tests; locked release build; RustSec
  audit; cargo-dist plan; 39-file package list; and publish dry-run passed.
  The release binary reported `tr300 4.1.1`, emitted schema-v1 fast JSON, kept
  all 32 ASCII table lines at 51 columns, and emitted one successful updater
  JSON object without mutating the portable build. CI now statically forbids
  download-before-checkout and input-last `lipo -verify_arch` regressions. The
  exact-SHA Windows release resolver was locally replayed against v4.1.0 and
  selected only `v4.1.0`.

### v4.1.0 — 2026-07-18 (published archives; DMG fixed forward in v4.1.1)

- **Publication boundary:** release SHA
  `5b4e18d5928e602452a0030a9f5b130dc611d3c9` passed CI run 29638735899,
  crates run 29638873747, and signed/notarized archive Release run
  29638940801. crates.io checksum is
  `900a41ee4f38358448aba287f6238d5f5638ea3bc037b577fc96cbe983404030`.
  The supplemental DMG never reached packaging or notarization and published
  no DMG bytes; run 29639135342 failed closed. This is partial release evidence,
  not a 30-asset or native-installer success claim.
- **Supplemental Windows packaging:** run 29639135337 successfully built and
  uploaded Corporate MSI plus Global/Corporate EXE families and sidecars. This
  remains v4.1.0 historical evidence; v4.1.1 must rerun the same workflow.

- **Scope:** origin-preserving safe updates, versionless public downloads with
  exact-tag internal payloads, universal signed PKG-in-DMG, separate Developer
  ID Installer credentials, native ARM/Intel Mac gates, Windows fresh-installer
  intent, Alienware functional/hardware validation, and hybrid CPU topology.
- **Public/latest split:** stable asset names and README commands use
  `/releases/latest/download/`; the release workflow rewrites cargo-dist's
  generated public install/download links to the same endpoint, while updater
  tests prove payload and checksum bytes remain pinned to the resolved tag.
- **Alienware natural update:** the installed Global MSI v3.17.0 at
  `C:\Program Files\tr300\bin\tr300.exe` ran its normal CLI updater to v4.0.1.
  Afterward the executable path, Global install-source marker, Add/Remove
  Programs Global MSI registration, and system PATH remained correct. No
  Corporate or Cargo copy appeared. The old updater left one fixed-name staging
  file in `%TEMP%`; v4.1.0's randomized temporary directory and explicit
  cleanup directly address that historical residue.
- **Alienware hardware:** source-built v4.1.0 JSON reports the Alienware m16 R2
  with Intel Core Ultra 7 155H topology `6P + 10E`, 16 physical and 22 logical
  cores, plus Intel Arc and NVIDIA RTX 4070 Laptop GPUs. No serial/unique
  hardware identifier is recorded here. The remaining functional evidence is
  recorded immediately below.
- **Alienware report/runtime proof:** full and fast schema-v1 JSON parsed;
  native CIM agreed on physical/logical cores, model, BIOS, OS build, memory,
  NTFS system disk, and two GPUs. Network route/DNS, hostname, locale, shell,
  battery, and UEFI boot fields were present/coherent. The packaged Codex
  command session exposed no terminal identity and the collector returned
  `null` gracefully. The unelevated BitLocker native probe itself returned
  access denied, so TR-300's absent encryption field is correct rather than a
  fabricated state. Unicode and ASCII fast tables passed; all 32 ASCII lines
  were exactly 51 columns. A manual Markdown report was created, verified, and
  removed. Console output code page remained 65001 before/after the child.
  Five fast JSON runs were 253/274/274/263/275 ms (274 ms median, below the
  1.5 s budget); three full runs were 5108/5118/5129 ms (5118 ms median).
- **Updater JSON smoke:** source v4.1.0 against currently published v4.0.1
  emitted exactly one stdout object, no child/progress stdout, channel
  `unknown` from the portable build path, versionless latest recovery URL, and
  no mutation. The update-available unknown-origin failure is fixture-covered.
- **Updater unit contract:** exact-tag/versionless-filename URL construction,
  one-channel-only strategy selection, Cargo version pinning, cargo-dist receipt
  parsing, unknown-origin no-mutation, update JSON fields, randomized staging,
  checksum, post-install version, policy-block, and restart-required paths are
  covered. The shared Cargo-bin collision test proves the newer Cargo or
  cargo-dist metadata wins and tied evidence becomes Unknown. Local locked
  warning-denying Clippy passed; 150 library + 19 integration tests passed.
  macOS receipt tests require the exact package ID/version, payload path,
  per-file owner, install scope, and running version; hosted validation also
  executes `pkgutil --verify`, so receipt presence alone cannot select PKG/DMG.
  The large-output pipe-drain test now uses a separate 10-second test budget so
  Windows PowerShell cold-start load cannot masquerade as a drain deadlock; the
  production Fast/Normal/Slow budgets and 8 MiB cap are unchanged. It passed
  three isolated repetitions and the subsequent full suite.
  WiX source now makes fresh older/same-version MSI launches explicit intent
  with `AllowDowngrades`; the pre-tag Windows gate builds newer, current, and a
  second same-version package for both editions and must prove that sequence
  converges to one current registration. Rerun the clean committed-tree gates
  after the final review.
- **Local installer-source proof:** WiX 3.14.1 compiled both Global and
  Corporate MSI sources; the only linker diagnostic was expected ICE61 from the
  intentional no-maximum-version downgrade policy. Inno Setup 6.7.3 compiled
  both Global and Corporate EXEs, including the loop-bounded same-edition MSI
  removal include. Hosted disposable installs remain the runtime authority.
- **macOS implementation:** `scripts/build-sign-notarize-macos-installer.sh`
  builds one universal Mach-O and signed `com.qubetx.tr300.pkg` as the normal
  versionless installer, plus a byte-identical PKG-in-DMG compatibility bridge
  for immutable older clients. It requires Apple `Accepted`, staples/checks
  both containers, and emits both sidecars.
  `.github/workflows/macos-installer.yml` validates the direct PKG lifecycle,
  the mounted compatibility copy,
  receipt identity/payload/file ownership, package verification, binary
  architecture/version, table/JSON/update selection, and clean package-content
  removal independently on `macos-15` and
  `macos-15-intel`, then publishes the final two assets.
- **Credential status:** Apple issued the G2 Developer ID Installer certificate
  for Team `M9D5379H93`. Local verification proved RSA-2048, the Installer EKU,
  official Apple G2 chain, and a public key matching the encrypted private key.
  The encrypted PKCS#12/password secrets and full common-name variable were
  uploaded through authenticated GitHub CLI, redundant key-generation material
  was removed, and no credential value is in source or this ledger. After
  correcting the cross-platform PKCS#12 encoding and raw-stdin secret upload,
  run 29637224793 passed native Apple Silicon job 88061567206 and native Intel
  job 88061567218: both imported the identity, signed a disposable PKG, and
  verified its Developer ID Installer signature. The build/publish jobs were
  intentionally skipped by `preflight_only=true`.
- **Physical Mac decision:** not a release gate. Native GitHub Apple Silicon and
  Intel jobs are required; physical visual testing becomes blocking only if CI
  reveals a GUI-only defect.
- **Release status:** not yet tagged or published. Do not claim crates.io,
  30-asset release, DMG signature/notarization, or hosted installer-matrix proof
  until exact run IDs and fresh public-byte checks are appended here.
- **First exact-SHA CI feedback:** run 29638116741 on candidate `eb5d212`
  failed closed before tagging. Windows passed the Rust cfg surface that local
  gates exercised, while Linux/macOS correctly exposed dead-code warnings for
  native subsets of the shared `InstallChannel` taxonomy; the fix retains the
  full enum with an explicit rationale and target-gates download-size constants.
  Workflow validation also proved its pinned actionlint 1.7.7 predated the real
  `macos-15-intel` label and found two embedded-shell findings. The candidate
  now pins official actionlint 1.7.12 and its shell snippets pass actionlint
  1.7.12 plus ShellCheck 0.11.0 locally. A new clean exact SHA must reprove every
  hosted cell; the failed SHA will never be tagged.
- **Second exact-SHA CI feedback:** run 29638544600 on candidate `83354b3`
  confirmed the actionlint 1.7.12 runner-label fix, then was cancelled after
  completed jobs made success impossible. Linux showed that checksum parser/hash
  tests were still Windows-gated even though the same helpers now serve macOS;
  those tests are cross-platform rather than hidden behind a dead-code allowance.
  Ubuntu's older ShellCheck also rejected an `A && B || C` notary-log idiom that
  ShellCheck 0.11.0 accepted, so the script now uses an explicit `if`. No tag was
  created; a new exact SHA must pass every cell from scratch.

### Architecture decision coverage backfill — 2026-07-17

- **Scope:** reconcile the canonical `docs/architecture-decisions.md` against
  current source, workflows, the v4 thinking record, both Mac/Alienware
  handoffs, release/testing ledgers, agent guides, and public v4.0.1 state.
- **Coverage result:** the existing 1,452-line ledger already captured v4
  SemVer and evidence semantics, macOS collection, disk/memory definitions,
  bounded commands/JSON/save/update behavior, manual-only persistence,
  endpoint-policy failure, blocking gates, Apple trust/freeze, personal-
  hardware deferral, toolchain/release policy, Windows accuracy/distribution,
  and installer safety. The backfill adds the previously implicit one-Rust-
  product/collection-budget and terminal/JSON/privacy decisions, the missing
  v3.17 advisory one-install consolidation rationale, a current status index,
  and the exhaustive `main`/checkout-v6 decision record.
- **Evidence rule:** the ADR distinguishes accepted design, observed proof,
  rejected alternatives, consequences, and future revalidation triggers. It
  does not convert the open personal Alienware/AMD/Pi rows into passed evidence
  and contains no credential values.
- **Change boundary:** documentation only—no Rust source, dependencies, Cargo
  metadata, toolchain, installer input, Apple script/workflow/input, tag, crate,
  release asset, or homepage byte is changed.
- **Structural and source audit:** `git diff --check`, ADR GitHub-anchor
  validation (48 headings), relative-link validation across all nine changed
  Markdown files, `cargo fmt --all -- --check`, `actionlint
  .github/workflows/*.yml`, `shellcheck scripts/*.sh`, `bash -n
  scripts/sign-notarize-macos.sh`, protected-surface checks, and credential-
  pattern checks passed. Direct source/installer comparison confirmed every new
  mode, output, save, migration, marker/path, impersonation, and no-op claim.
- **Locked local release gate:** `cargo clippy --locked --all-targets
  --workspace -- -D warnings`; `cargo test --locked --workspace --all-targets`
  (121 library + 19 integration tests); `cargo package --locked --list` (39
  files); `cargo publish --dry-run --locked`; `cargo build --locked --release
  --workspace`; `cargo audit` (1,160 advisories loaded, 221 dependencies
  scanned, zero findings); and `dist plan --output-format=json` (cargo-dist
  0.31.0, six targets) all passed.
- **Compiled runtime smoke:** `tr300 4.0.1`; ordinary full, fast, JSON, and
  compatibility `--no-save` runs created no Markdown report; full/fast JSON
  parsed with schema/mode/privacy invariants; 49 ASCII table lines were exactly
  51 columns; and each of `-r`, `--report`, `-s`, and `--save` created a new,
  valid Markdown report without overwriting an existing file. All four
  deliberately created smoke reports were removed afterward. Non-Windows
  `migrate-cleanup --dry-run --json` returned the documented successful
  single-location no-op.
- **Pre-push live-state audit:** every previously cited run ID resolves to its
  stated SHA and success; GitHub reports `main`, zero open pull requests, and
  four active workflows; v4.0.0/v4.0.1 tags are unchanged; v4.0.1 remains a
  non-draft/non-prerelease 28-asset release with zero empty assets; and crates.io
  still serves unyanked 4.0.1 with checksum
  `55086eb631a3b67c8ab0eaa53b9c3783097044ef77321ec8e6849c30e32275da`.
- **Hosted substantive-commit proof:** ADR backfill commit
  `e38fe2abcffdf6f85d4dac1c12dd294f36604a59` passed all 13 exact-SHA jobs in
  CI run 29560970377 across Linux, Apple Silicon macOS, and Windows, including
  all three fast-mode speed budgets and blocking RustSec. The run had zero
  annotations and no deprecated checkout/Node-runtime log match. Exact-SHA
  crates run 29561137746 found existing 4.0.1 and skipped registry-token access,
  format/clippy/test/package, and publish steps. The follow-up commit records
  this proof only and must itself receive final exact-SHA CI/crates closure.

### Repository default-branch migration — 2026-07-17

- **Scope:** rename the GitHub default branch from `master` to `main` without
  changing product source, dependencies, release tags, public artifacts,
  signing/notarization inputs, or the production homepage.
- **Pre-mutation audit:** `ci.yml` and `crates-publish.yml` already accepted
  `main`; cargo-dist publication is tag-triggered; supplemental Windows
  packaging follows the tag-triggered Release workflow; and GitHub reported no
  open pull requests, branch protection, rulesets, webhooks, deployment
  environments, or other visible policy tied to `master`.
- **Runner-compatibility follow-up:** the first fully green `main` runs exposed
  GitHub's non-failing Node 20 deprecation annotation for
  `actions/checkout@v4`. Both branch workflows now use
  `actions/checkout@v6` and its supported Node 24 runtime, matching the
  previously proven release and supplemental Windows workflows. This changes
  no product, dependency, package, installer, signing, or artifact input.
  Follow-up commit `1714d1fc0b90475d5f0aa590b1ec7d93b24d2eee`
  passed CI run 29559148638 across all 13 jobs with zero check annotations and
  no checkout-v4/Node-20 warning in its logs. Exact-SHA crates run 29559305341
  used checkout v6, detected already-published 4.0.1, skipped token access and
  every check/publish step, and emitted no deprecated-checkout warning.
- **Migration method:** GitHub's atomic branch-rename API moved the unchanged
  `cd3c179540b48770e1c555cbf60c809d702eb999` branch tip to `main`, updated the
  repository default, and removed the old remote branch. The local branch now
  tracks `origin/main`, and `origin/HEAD` resolves to `origin/main`.
- **Local proof:** format, warning-denying locked Clippy, 121 library tests, 19
  integration tests, release build/runtime JSON smoke, exact 39-file package
  list, locked publish dry-run, RustSec audit over 221 dependencies, cargo-dist
  six-target/installer plan, actionlint, shellcheck, Bash syntax, diff checks,
  and protected-input audit all passed. No Rust source, dependency, Cargo
  metadata, Apple signing input/script, `release.yml`, installer source, tag, or
  artifact changed.
- **Hosted branch proof:** migration commit
  `41c30b1e43f8abc5208f0d94702ed12cd91fb7a7` passed CI run 29557626125 across
  all 13 blocking Linux/macOS ARM/Windows jobs on `main`. Downstream Crates.io
  Publish run 29557758673 ran from that exact SHA, found 4.0.1 already
  published, and skipped every token/check/publish step as designed. A fresh
  clone checks out `main` at that SHA; GitHub's old `/tree/master` URL redirects
  to `/tree/main`; the default branch, remote symbolic HEAD, and local upstream
  all resolve to `main`; no remote `master` or open pull request remains.
- **Distribution continuity proof:** all four Actions workflows remain active.
  `v4.0.0` and `v4.0.1` remain at their original SHAs; v4.0.1 remains a public
  non-draft/non-prerelease 28-asset release with no missing, non-uploaded, or
  zero-byte asset. Crates.io still serves unyanked 4.0.1 with checksum
  `55086eb631a3b67c8ab0eaa53b9c3783097044ef77321ec8e6849c30e32275da`.
  The Apple credential/variable names remain configured, and the original
  hosted arm64/x86_64 notarization results remain `Accepted`.
- **Public Mac re-audit:** fresh arm64/x86_64 downloads again matched their
  sidecars, `sha256.sum`, manifest, and known archive hashes
  `b2cd1ecbc86d7f86beddb7b15044ac5839d894a4eae781c1bdfb01a305cf3342`
  and `cbc2800cf4e2dad47d8113db33a8092019c6efeccc0e8ee61cae023fff3cb861`.
  Both extracted binaries report 4.0.1 and pass strict code-sign verification
  with identifier `com.qubetx.tr300`, Team ID `M9D5379H93`, hardened runtime,
  secure timestamp, expected Developer ID authority, correct architecture, and
  leaf-certificate SHA-1 `739B04530883FF9B665C66BD464F98C622971B32`.
- **Homepage continuity proof:** homepage commit
  `d77397479ad2b1189cce86b5402eaf1cc966abdf` remains clean/synchronized on its
  own `main`; lint and production build pass. Production serves the identical
  `index-DghJyecZ.js` bundle (SHA-256
  `edfa6225cdf5d171d68fe3f83f5aab8d395b32a40e9ac8541cce2fa0cfab52ce`),
  identical index, and byte-identical shell/PowerShell install wrappers.

### v4.0.1 — 2026-07-15

- **Fix-forward reason:** immutable tag `v4.0.0` points to
  `c21d5981d4109199fa4bcba15ef8af6285a33d56`. CI run 29389974094 passed and
  crates run 29390118811 published `tr300 4.0.0`, but cargo-dist release run
  29390216481 failed closed before the host job. On clean GitHub Apple runners,
  `security find-identity` saw the imported certificate while `codesign` could
  not resolve its SHA-1 selector because the ephemeral keychain was absent from
  the user search list. No GitHub Release or unsigned Mac artifact was hosted.
- **Correction:** `scripts/sign-notarize-macos.sh` temporarily prepends only its
  ephemeral keychain to the user search list for the signing call, restores the
  original list immediately and from the cleanup trap, and verifies the leaf
  certificate embedded in the signed Mach-O has the exact resolved SHA-1
  fingerprint. Existing authority, Team ID, identifier, hardened-runtime,
  timestamp, Apple `Accepted`, repack, sidecar, and manifest gates remain.
- **Local proof:** native arm64 and Rosetta x86_64 builds plus 121 library + 19
  integration tests pass; the isolated no-write/four-manual-save/JSON/privacy/
  51-column ASCII smoke passes; format, warning-denying Clippy, RustSec audit,
  39-file package/publish dry-run, cargo-dist plan, actionlint, shellcheck, and
  Bash syntax pass.
- **Real Apple proof:** both actual cargo-dist v4.0.1 archives passed the full
  fixed script. Arm64 submission `52b52e88-8eb9-457b-bb01-6c39f01da913` and
  x86_64 submission `e018b7e1-d16e-4a33-b2a2-5b62512652b5` are `Accepted`.
  Extracted binaries report `tr300 4.0.1`, verify identifier
  `com.qubetx.tr300`, Team ID `M9D5379H93`, expected Developer ID authority,
  hardened runtime, timestamp, and embedded leaf fingerprint. Archive,
  sidecar, and manifest SHA-256 values agree at
  `eb9be3c3afe19a6e6e07f6482f5fb1073e5d2407fd30fc449e362d76c41c59b9`
  (arm64) and
  `5549e3d26ddcd20b0ec74f11e083d94183b30ab6eaf4e80f9f42f3ac9610ec46`
  (x86_64). The original keychain search list matched byte-for-byte after
  success and after injected real timestamp/notary transport failures; those
  transient failures did not repack or claim acceptance.
- **Hosted source/package proof:** release source commit
  `b67ad083503d0fff840af8467015d05c659268ea` passed CI run 29391956665 across
  all 13 blocking jobs. Crates.io Publish run 29392101640 completed from that
  same SHA; crates.io serves unyanked `tr300 4.0.1` with checksum
  `55086eb631a3b67c8ab0eaa53b9c3783097044ef77321ec8e6849c30e32275da`.
- **Hosted release proof:** lightweight tag `v4.0.1` resolves to the release
  source commit without moving `v4.0.0`. Cargo-dist run 29392185522 and Windows
  Installers run 29392382949 completed successfully. Hosted notarization was
  `Accepted` for arm64 submission `97b0c295-89d8-4758-a4c3-1dc345c28f0e`
  and x86_64 submission `09cf1403-e546-4f5e-8de1-9bf92fd602e9` before the
  non-draft/non-prerelease GitHub Release published.
- **Public artifact proof:** the release targets the exact tested SHA and has
  exactly 28 assets. Downloaded arm64 and x86_64 archives matched their
  sidecars, `sha256.sum`, cargo-dist manifest, and GitHub asset digests at
  `b2cd1ecbc86d7f86beddb7b15044ac5839d894a4eae781c1bdfb01a305cf3342`
  and `cbc2800cf4e2dad47d8113db33a8092019c6efeccc0e8ee61cae023fff3cb861`.
  Both extracted binaries report `tr300 4.0.1`, have the correct Mach-O
  architecture, and pass strict Developer ID verification with identifier
  `com.qubetx.tr300`, Team ID `M9D5379H93`, hardened runtime, secure timestamp,
  and embedded certificate SHA-1
  `739B04530883FF9B665C66BD464F98C622971B32`.
- **Installer proof:** canonical and legacy shell aliases are byte-identical
  (SHA-256 `79bdb3ab32bcee155967a8ca1fdfccf955cae612d5d8afee27132788bd9e01b1`),
  as are the PowerShell aliases
  (`7e5f59911fdb73e2405d2354fe24bc1d60b3e39b40c534599ef48ee32899cb66`).
  Supplemental Corporate MSI, Global EXE, and Corporate EXE assets match their
  sidecars/GitHub digests at
  `6ca603d30a13aca11c21aab348ea7aa3ab932c18ebdb58462557fbb7fb771f3d`,
  `f9477c0ea53fd81f7e11fc3d279e884531a8303e9165f565a6dadc321220f47a`,
  and `339cfd02ed7fb0d3741909c07477fd3cbfe803a21bac88237cb519613fe559d3`.
- **Homepage proof:** homepage commit
  `d77397479ad2b1189cce86b5402eaf1cc966abdf` on its default branch deploys
  package 1.13.0 to `https://reports.qubetx.com/`. Lint, Vite production build,
  Bash/PowerShell wrapper syntax, production wrapper equality, release/docs/
  installer link checks, and Chrome desktop/mobile inspection pass. Production
  serves bundle `index-DghJyecZ.js`; both viewport widths have no horizontal
  overflow or site-origin console warning/error, and all 49 sample rows are
  exactly 51 columns. SD-300 and Shaughv OS remain intentionally WIP-delisted.
- **Release-ledger proof:** documentation commit
  `771fd09a90baf94db64f21471482c296acf71d05` records the observed release and
  homepage evidence. CI run 29394204632 passed all 13 jobs on that exact SHA;
  Crates.io Publish run 29394374303 also succeeded and correctly skipped the
  already-published 4.0.1 package.
- **Remaining evidence boundary:** personal Alienware Windows, AMD64 Linux, and
  Raspberry Pi 4 checks remain explicit post-release patch tasks; none is
  retroactively claimed by the hosted release evidence above.

### v4.0.0 — 2026-07-14

- **Scope/state:** manifest and release docs are v4.0.0. macOS collection,
  shared runtime hardening, manual-only persistence, graceful endpoint-policy
  update failure, and fail-closed Mac signing/notarization are release scope.
  The maintainer explicitly approved personal Alienware, AMD64 Linux, and
  Raspberry Pi 4 verification after release with forward patches as needed.
- **SemVer boundary:** final API review found source-breaking additions to
  public Rust records and changed collector-helper signatures. The release is
  therefore v4.0.0, not v3.18.0. CLI behavior and existing schema-v1
  JSON keys remain compatible; affected records are `#[non_exhaustive]`.
- **Host:** MacBook Pro M2 (`Mac14,7`), macOS 26.3.1 build 25D2128, 8 GiB,
  APFS root, FileVault On, integrated battery, internal Retina display.
- **Native Apple Silicon gate:** `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets --workspace -- -D warnings`,
  `cargo test --locked --workspace --all-targets`, and
  `cargo build --locked --release` pass. Test count: **121 library + 19
  integration**, zero failures.
- **External Rust consumer:** an isolated temporary crate using TR-300 as a path
  dependency compiled and ran with `SystemInfo::collect_with_mode`,
  `Config::default`, `report::generate`, and a wildcard arm for the
  non-exhaustive `CollectMode` contract.
- **Rosetta gate:** `cargo build --locked --release --target
  x86_64-apple-darwin` and `cargo test --locked --target
  x86_64-apple-darwin --workspace --all-targets` pass. Test count: **121
  library + 19 integration**, zero failures. The executable is confirmed Mach-O
  x86_64 and runs through `/usr/bin/arch -x86_64`.
- **Live native parity:** schema v1 JSON matched `sw_vers` version/build,
  `sysctl` model/physical/logical cores/RAM, `pmset` battery percent, and
  `fdesetup` FileVault state. Reported values included `MacBook Pro (Mac14,7)`,
  Apple M2, `4P + 4E`, arm64, APFS `/`, Normal boot, current logical/native
  display resolution, nonzero available memory, battery health/cycles, and
  Codex terminal detection.
- **Live Rosetta parity:** the same host facts remained populated through the
  native arm64 profiler slice; architecture was exactly `arm64 host / x86_64
  (Rosetta 2)` and both frequency fields were `null` rather than the translated
  2.4 GHz compatibility value.
- **Mode/output contracts:** full/fast JSON parse; fast omits slow display and
  encryption fields; `LC_ALL=C LANG=C` auto-falls back to printable ASCII with
  every table line exactly 51 columns; native and Rosetta JSON expose no path
  containing `serial`, `uuid`, or `udid`; zsh profile install/reinstall/uninstall
  round-trip passes entirely inside a temporary home. Normal full/fast/JSON
  runs create no report file; each of `-r`, `--report`, `-s`, and `--save`
  requests the existing collision-safe manual writer.
- **Updater:** native and Rosetta v4 `tr300 update --json` both returned
  success, `current_version: 4.0.0`, latest hosted `3.17.0`, and
  `update_available: false`; no install was run.
  v4 unit tests classify likely endpoint-policy staging/launch errors as
  `blocked`, stop later strategies, preserve the installed binary, and include
  cleanup/manual-release context without any force/direct-overwrite path.
- **Performance:** final five-run release medians are 0.51s native full, 0.23s
  native fast, 0.72s Rosetta full, and 0.36s Rosetta fast. Both fast paths are
  well below the blocking 1.5s CI budget.
- **Apple release trust:** the least-privilege App Store Connect API credential
  and selected Developer ID Application identity were tested without exposing
  values. The script resolves exactly one imported identity in its ephemeral
  keychain and signs by certificate fingerprint, preventing ambiguity when a
  developer login keychain contains the same certificate. Both actual v4
  release binaries completed the full sign/notary/repack/rehash path:
  aarch64 submission `c2afae62-1873-4337-8c88-1bbfa26c23eb` and x86_64
  submission `fe2dcc67-cfe1-49be-8d4c-59daf8697c61` were `Accepted`. This
  final pass supplied the signing identity in the SHA-1 fingerprint form used
  by the repository variable, so it exercised the exact hosted configuration.
  Extracted
  binaries report `tr300 4.0.0` and verify identifier `com.qubetx.tr300`,
  Developer ID authority, Team ID `M9D5379H93`, hardened runtime, and secure
  timestamp. Final local archive/sidecar/manifest SHA-256 values were
  `b1085dcc6e1bf5ce0e3a2fdeab0342cf4f4ae94506a007c2089a8a3db785a244`
  (arm64) and
  `703dfe22a8fbdc2b5bcb6e4bafce99b0e558f920ef1f8284774eca5ba2a34f30`
  (x86_64). `actionlint`, `shellcheck`, and `bash -n` pass.
- **Security/package:** `cargo audit` passes against the locked dependency set;
  `crossbeam-epoch` is 0.9.20. Markdown collision/symlink, updater staging/
  policy-block, and release-manifest tests pass. The final dirty-tree package
  and publish dry-run pass with 39 packaged files (632.9 KiB / 164.7 KiB
  compressed), and `cargo dist plan` contains all six configured targets. The
  same package/dry-run check is repeated without `--allow-dirty` after commit.
- **CI enforcement:** macOS ARM test/build/speed jobs have no
  `continue-on-error`; RustSec audit is blocking. The exact release SHA must be
  green and crates.io publication must settle before `v4.0.0` is tagged.
- **Mac release freeze:** post-release Alienware/Linux/Pi work must not change
  macOS collectors/cfg branches, Apple targets/artifact names,
  `scripts/sign-notarize-macos.sh`, the Apple `release.yml` step, toolchain, or
  signing/notarization secrets/variables. Any shared/dependency/workflow/Apple
  change requires native + Rosetta proof again on a Mac; Apple-input changes
  also require a real archive notary round-trip.
- **Post-release hardware boundary:** hosted Windows/Linux checks are not the
  missing personal-hardware evidence. Alienware/AMD/Pi rows remain open, and
  the managed-work antivirus case is tracked separately from personal Windows
  accuracy.

### v3.17.0 — 2026-06-08

- Release commit/tag: `2d0c0b2470db603aa2e8058fee382b0dcaf0930c` / `v3.17.0`.
- CI run 27116322705, Release run 27116326346, Crates.io Publish run
  27116417286, and Windows Installers run 27116494691 all succeeded.
- crates.io reports newest/max version `3.17.0`.
- GitHub Release is published (not draft/prerelease) with 28 assets, including
  both macOS architectures, Linux ARM64/x86_64 gnu/musl, Windows archive/MSI,
  the three add-on Windows installers, checksums, canonical installer scripts,
  and legacy `tr-300-installer.*` aliases.
- User-visible scope: Windows cross-method install consolidation and edition-
  preserving updates. macOS/Linux runtime collection was unchanged at this tag.

### v3.16.0 — 2026-06-03

- **Stability & cross-platform hardening pass**, shipped as seven reviewed, individually-CI-green PRs (PR1 output/build robustness; PR2 macOS Tahoe codename + ARM-Linux CPU frequency; PR3 Windows MODEL row + GPU/boot/socket-count; PR4 Linux battery-units/lspci/ZFS; PR5 symlink-safe install + updater temp cleanup; PR6 Unicode-table-width + checksum tests; PR7 self-update cargo-path verify + rate-limit messaging), merged to master in order. Two audit findings (A3 macOS host-arch, D4 macOS battery wording) were verified non-issues after review and made no code change — see `MASTER_PLAN.md`.
- Full local gate green on the Windows authoring host: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --workspace -- -D warnings`, `cargo test --locked --workspace --all-targets`, `cargo build --locked --release`. **104 lib + 18 integration tests pass** (was 98+18 at v3.15.3; +6 lib tests: macOS codename, Linux cpufreq parse, Windows compose_machine_model, Linux battery-health/zfs-rank/lspci, Unicode table width, SHA256 checksum_verdict, http_status_message, post_install_version_ok).
- Cross-platform compile + tests verified by **per-PR CI** on Linux x64 + macOS ARM + Windows x64 runners; every PR's CI was green before merge.
- `tr300 --version` reports `3.16.0`. Windows host smoke: `tr300 --json` is valid JSON; `os.machine_model` populates (`"Alienware m16 R2"`); `cpu.gpus` contains only hardware adapters; `session.last_login` is a real value or `null` (never the old sentence). `tr300 --ascii` renders.
- **CI verification** — master CI run 26868530816 (commit `ed664d5`) succeeded across all 13 gates: fmt + clippy (Linux), test on Linux/macOS-ARM/Windows, release build on the same three, speed gate, audit, dist-plan.
- **Crates.io verification** — crates-publish run 26868660180 published `tr300` 3.16.0 to crates.io after rerunning fmt/clippy/tests/package/dry-run against the exact CI-tested SHA. `curl https://crates.io/api/v1/crates/tr300` confirms `newest_version=3.16.0`.
- **Release verification** — release.yml run 26868722226 succeeded across all 10 jobs (plan + 6 build-local-artifacts + build-global-artifacts + host + announce); GitHub Release v3.16.0 published 2026-06-03T06:57:28Z. windows-installers.yml run 26868901275 (triggered via workflow_run after release.yml) succeeded — its F20 pre-flight passed and it uploaded the 6 additional installer assets (Corporate MSI + Global EXE setup + Corporate EXE setup + 3 `.sha256` sidecars). **Final GitHub Release v3.16.0: 28 assets** verified via `gh release view v3.16.0`.
- **Manual verification required on release-candidate hardware (deferred to the user's machines):**
  - **macOS (Apple Silicon + Intel)**: confirm the OS row shows the correct codename ("Tahoe" on macOS 26); confirm battery row unchanged (D4 was intentionally not touched). Confirm `tr300 update` from an older build updates cleanly or reports an honest failure (U1 — no silent "Updated to vX" no-op).
  - **Linux ARM (Raspberry Pi)**: confirm the CPU FREQ row shows a real frequency, not `0.00 GHz` (A2). Confirm a dotfiles-symlinked `~/.bashrc` survives `tr300 install` as a symlink (E3).
  - **Linux x86_64**: confirm GPU detection doesn't list an HDMI "Display Audio" controller (D5); confirm battery health % is sane (D3).

### v3.15.3 — 2026-05-23

- Deferred-audit-findings follow-up release. Resolves the three v3.15.2 audit findings (F17, F20, F22) that the original audit explicitly deferred. All audit work from the May 2026 cycle is now landed.
- Full local gate green on Windows host: `cargo fmt -- --check`, `cargo clippy --all-targets --workspace -- -D warnings`, `cargo test --workspace --all-targets`, `cargo package --locked --list`, `cargo publish --dry-run --locked`, `cargo build --release`.
- 98 lib + 18 integration tests pass (same as v3.15.2). No new test infrastructure required — F17 is verified by integration manual matrix, F20 is verified by the next real release, F22 is verified by manual on-Windows smoke + a one-off COM-mode harness if needed.
- `tr300 --version` reports `3.15.3`. `tr300 --fast --json | head -5` produces valid JSON header.
- **CI verification** — master CI run 26342102096 (commit `e030baa`) succeeded across all 13 gates: fmt + clippy (Linux), test on Linux/macOS-ARM/Windows, release build on the same three, speed gate, audit, dist-plan. Follow-up CI run 26342326674 (commit `a70ed50`, F20 pre-flight `--repo` fix-forward) also succeeded across all 13 gates.
- **Crates.io verification** — crates-publish run 26342172080 published `tr300` 3.15.3 to crates.io after rerunning fmt/clippy/tests/package/dry-run against the exact CI-tested SHA. `curl https://crates.io/api/v1/crates/tr300` confirms `newest_version=3.15.3`.
- **Release verification** — release.yml run 26342193045 succeeded across all 10 jobs (plan + 6 build-local-artifacts + build-global-artifacts + host + announce). windows-installers.yml run 26342293613 (triggered via workflow_run after release.yml completion) **FAILED** at the new F20 pre-flight step — `gh release view` couldn't infer the repo because the step runs BEFORE actions/checkout. Fix-forward: commit `a70ed50` adds `--repo ${{ github.repository }}` to the `gh release view` call. Workflow_dispatch retry windows-installers.yml run 26342329480 then succeeded with the master-resident fix and uploaded the 6 additional installer assets (Corporate MSI + Global EXE setup + Corporate EXE setup + 3 `.sha256` sidecars). **Final GitHub Release v3.15.3: 28 assets** verified via `gh release view v3.15.3`, published 2026-05-23T20:05:52Z.
- **Manual verification required on release-candidate machines:**
  - **Linux**: write `alias report='echo hi'` into a temp `~/.bashrc` (back up real one first), run `./target/release/tr300 install`, confirm the alias-collision stderr note prints with the file:line of the existing alias (F17). Then on a clean account without any pre-existing `report`, confirm install runs silently with no F17 note.
  - **macOS**: same Unix probe as Linux but in `~/.zshrc` (F17). Confirm the install message style matches the project's existing voice.
  - **Windows**: drop `Set-Alias -Name report -Value notepad` into `$PROFILE`, run `tr300 install`, confirm the F17 stderr note prints with the profile-file path and line. On a clean profile, confirm no note. Run a manual smoke of `cargo run --release` and confirm Windows Edition / Virtualization / GPUs / Battery rows still populate correctly (F22 — the WMI batch now runs in a worker thread). Manual F20 test: `gh workflow run "Windows Installers" -f tag=v3.15.3` should pass the pre-flight after the v3.15.3 release publishes; a synthetic test with a non-existent tag should fail with the actionable "missing assets" message.

### v3.15.2 — 2026-05-18

- Cross-platform audit + remediation release. 19 of 22 audit findings fixed (F1–F19+F21); 3 deferred (F17, F20, F22).
- **CI verification** — master CI run 26020803537 (commit `0d975e2`, after fix-forward `0d975e2` for a Linux-clippy `unused_imports` finding on `run_stdout` / `run_output` in the macOS-cfg-gated import lines from the initial release commit `c1f9d52` / failed CI run 26020553352) passed all 13 gates: fmt + clippy (Linux), test on Linux/macOS-ARM/Windows, release build on the same three, speed gate, audit, dist-plan.
- **Crates.io verification** — crates-publish run 26020958768 published `tr300` 3.15.2 to crates.io at 2026-05-18T07:59Z after rerunning fmt/clippy/tests/package/dry-run against the exact CI-tested SHA.
- **Release verification** — release.yml run 26021005159 succeeded across all 10 jobs (plan + 6 build-local-artifacts + build-global-artifacts + host + announce). windows-installers.yml run 26021208515 (triggered via workflow_run after release.yml completion) added the 6 additional installer assets. **Final GitHub Release v3.15.2: 28 assets** verified via `gh release view v3.15.2`, published 2026-05-18T08:04:44Z. Contains all four first-class Windows installers (Global MSI, Corporate MSI, Global EXE setup, Corporate EXE setup) + 6 platform binary archives + cargo-dist installer scripts (canonical + legacy `tr-300-*` aliases) + source tarball + dist-manifest + 3 SHA256 sidecars for the new Windows installer assets.
- Full local gate green on Windows host: `cargo fmt -- --check`, `cargo clippy --all-targets --workspace -- -D warnings`, `cargo test --workspace --all-targets`, `cargo build --release`.
- 98 lib + 18 integration tests pass (up from 72 lib in v3.15.1). 26 new tests cover atomic-write semantics, marker-balance check, install-snippet content pinning (Unix + Windows), `strip_prerelease_metadata` / `is_newer` (prerelease + build-metadata handling), `parse_sha256_sidecar` (cargo-dist format variants), `compute_sha256` (RFC empty-input vector), and `escape_json` round-trips.
- `tr300 --version` reports `3.15.2`. `tr300 --fast --json | head -5` produces valid JSON header.
- New dependency: `sha2 = "0.10"` (Windows-only). Confirmed non-Windows builds compile cleanly.
- **Manual verification required on release-candidate machines** (split by platform):
  - **Linux**: `sudo ./target/release/tr300 install` should refuse with the new actionable error (F11). `LC_MESSAGES=de_DE.UTF-8 ./target/release/tr300 --fast` should still report the right socket count (F19). On a fresh-account host, `tr300` should still report "Never logged in" regardless of `LC_MESSAGES`.
  - **macOS**: on a fresh user account with neither `.bashrc` nor `.zshrc`, `tr300 install` creates `.zshrc` (F12). Atomic-write durability under Ctrl-C between truncate-and-write (F1).
  - **Windows**: marker-block rejection on hand-mutilated `.bashrc` (F2). OneDrive-redirected `$PROFILE` install on Windows 11. After install, `rm $(which tr300)` then open a new PowerShell — no error spam (F4). Nested `pwsh -Command "Get-Module"` inside an installed shell — confirm no table render (F4). Dual-shell install with both `powershell` and `pwsh` — confirm both profile paths modified (F5). `chcp 437` → `tr300` → another CP-437 tool — confirm CP restored (F10). Junction-mounted `C:\mnt\D` — confirm disk row reports C: usage (F18). Self-EXE uninstall from `%LocalAppData%\Programs\tr300\bin\tr300.exe` → Complete — confirm deferred cleanup (F13). Hung WMI test via `net stop winmgmt` — full-mode report should finish in ≤5s per WMI site (F14). Tampered-MSI test: edit one byte of a real v3.15.2 MSI, run `tr300 update` against a mock manifest — confirm refusal with SHA256 mismatch (F3). Reboot-required test: hold an open file handle to `tr300.exe` during `tr300 update`, observe msiexec 3010, confirm clear "reboot, then verify" message (F8). Prerelease ordering: install a `v3.15.x-rc.1` prerelease, publish stable, run `tr300 update` — confirm stable detected as newer (F7). First-PATH-entry Inno uninstall: install Corporate EXE on fresh user with empty HKCU\Environment\Path — confirm `tr300\bin` at index 1 → uninstall → PATH empty, no orphan (F9).



## Automated gates (run by CI on every PR)

`.github/workflows/ci.yml` runs these on every push and pull request:

- **`fmt`** — `cargo fmt --check` (Linux)
- **`clippy`** — `cargo clippy --all-targets --workspace -- -D warnings` (Linux)
- **`test`** — `cargo test --workspace --all-targets` on Linux + macOS ARM + Windows
- **`build`** — release build smoke test on all three platforms (with a `--version` + `--fast --json` invocation to verify the binary runs)
- **`speed`** — 5-run median of `tr300 --fast` on Linux + macOS ARM + Windows, fails if median > 1500 ms (auto-run safety gate). Reports times in the job summary.
- **`audit`** — blocking `cargo audit` against RustSec advisories
- **`dist-plan`** — verifies cargo-dist config parses, so dist regressions don't surprise us at tag time

To reproduce locally before pushing:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --workspace -- -D warnings
cargo test --locked --workspace --all-targets
cargo audit
cargo run -- --json | jq .            # parses; normal runs never save
cargo run -- --json update | jq .     # update action JSON shape
cargo run -- --fast --json | jq .     # same, fast mode
cargo run -- --ascii                  # visual inspection; no file write
actionlint .github/workflows/*.yml
shellcheck scripts/sign-notarize-macos.sh
```

For a release, additionally prove native/Rosetta release binaries, isolated
manual-save aliases, no-write ordinary runs, and a real cargo-dist
sign/notary/repack/checksum round-trip as described in `MASTER_PLAN.md`.

### Output stability gates

These protect the auto-run experience (open terminal → table renders → prompt is free immediately). A regression here breaks the core UX promise.

- **T.S.1 — Line count**: `report --ascii` must not grow in line count. New rows are only allowed when they're conditional (e.g. ZFS Health only renders when `zpool` exists; battery health enriches an existing row in place; encryption row only on Windows when readable).
- **T.S.2 — Speed**: `tr300 --fast` wall-clock must not regress more than 100 ms on any platform. Capture before/after numbers in the PR description.

## Manual cross-platform matrix

The "Last verified" column tracks which release confirmed each row. Update as part of each PR's documentation block (F-tasks).

| Platform | Required checks | Last verified |
|---|---|---|
| **macOS Intel (Sonoma 14.x)** | OS shows "macOS 14.x"; CPU brand contains "Intel"; uptime present; battery on laptop | — |
| **macOS Apple Silicon M1** | CPU brand "Apple M1/Pro/Max" matches; nonzero native frequency when the OS exposes one; arm64 arch; cores show P/E split | — |
| **macOS Apple Silicon M2** | Native full/fast table+JSON; model/build/boot/display/FileVault/battery parity; P/E topology; memory definitions; privacy keys; speed | v4.0.0 — MacBook Pro M2, Mac14,7, macOS 26.3.1 (25D2128) |
| **macOS Apple Silicon M6** | Full/Fast/GPU, hardware and sensor parity, save, settings, startup and paired latency | 5.4.2 baseline and development candidate on Mac18,1, macOS 27.2.1 (26B7131). See the M6 qualification above. |
| **macOS Apple Silicon M3 / M4** | CPU brand exact (no "Apple M1" stale); cores P/E; Mac marketing name correct; battery health present | — |
| **macOS Apple Silicon under Rosetta 2** | Arch shows host+process scopes; native profiler preserves model/display/battery; translated compatibility frequency stays null | v4.0.0 — x86_64 release binary under Rosetta on Mac14,7 |
| **Ubuntu 22.04+ (systemd-resolved)** | DNS row shows upstream resolvers, NOT 127.0.0.53 | — |
| **Debian 12 (no systemd-resolved)** | DNS row shows /etc/resolv.conf contents | — |
| **Fedora / Arch** | Hypervisor "None" on bare metal; terminal detection works for Konsole + GNOME Terminal + Wezterm | — |
| **Alpine in Docker** | Container detected; no panic on missing `lspci` / `lastlog` / systemd | — |
| **Raspberry Pi 4 (aarch64)** | CPU brand from devicetree, not empty | Post-v4.0.1 personal-hardware task open |
| **AWS EC2 (Graviton or Intel)** | Hypervisor shows "amazon" / "kvm"; cloud detection works | — |
| **WSL2 on Win11** | Hypervisor shows "WSL2"; terminal shows "Windows Terminal" via WT_SESSION | — |
| **Windows 11** | OS shows "Windows 11" (not 10); arch correct; last-login covers session start; battery on laptop | Alienware report/hardware and v4.1.3 same-channel evidence complete; natural v4.2.2 UAC update remains open |
| **Windows 11 (BitLocker / Device Encryption ON)** | "Encryption" row shows "BitLocker On" non-admin if readable; full method when elevated | — |
| **Windows 11 (BitLocker OFF)** | "Encryption" row shows an evidence-backed Off state or remains absent; no promise that elevation alone unlocks it | — |
| **Windows 11 as Administrator** | Encryption shows evidence-backed method + protection level when available; no blanket elevation footer | — |
| **Linux as root (sudo)** | Motherboard, BIOS, RAM slot rows present; **footer hint absent** | — |
| **Linux as user (no sudo)** | Motherboard / BIOS / RAM rows absent; one-line footer hint visible (full mode); footer ABSENT in `--fast` | — |
| **Windows 11 ARM** | Arch via IsWow64Process2 correct under both x64 and ARM64 native processes | — |
| **Windows 10 (no Fast Startup)** | No spurious session-suffix on uptime | — |
| **Windows 11 with Fast Startup** | Uptime annotated with `(session: Xh)` when divergent | — |
| **Bare desktop (no battery)** | Battery row absent — must NOT show "0%" or stub row | — |
| **ZFS host** | ZFS Health row appears with "ONLINE"; "DEGRADED" if pool degraded | — |
| **Non-ZFS host** | ZFS Health row absent | 3.10.0 (Windows; absent as expected) |
| **Multi-homed Linux (Ethernet + Wi-Fi + VPN)** | Local IP matches default route, not first in list | — |
| **macOS with VPN active** | Local IP shows VPN tun if it's the primary; DNS shows VPN-pushed servers via scutil | — |
| **Windows with VPN active** | Local IP via GetBestInterfaceEx matches default route | — |
| **RDP session on Windows 11** | Last-login shows session connect time, not stale boot time | — |

## Per-release verification log

Append a section per tagged release noting which matrix rows were re-verified and on which hardware. Lets us catch silent regressions when a row stops being checked.

### v3.10.0 — 2026-04-27

Foundation scaffolding only — no collector changes. Verified:

- Windows 11 (build 26200): footer hint renders below table in full mode; absent in `--fast`; ANSI dim escapes when colors enabled. JSON contains `schema_version: 1`, `elevated: false`, `elevation_unlocks_more: true`. `--no-elevation-hint` suppresses the line cleanly.
- Library tests: 15 passed (8 pre-existing + 7 new for elevation footer logic and schema version).

Pending hardware verification (no collector changes that would affect them, but matrix entries should be stamped on next per-platform PR): macOS Intel/AS, all Linux distros, WSL2.

### v3.14.0 — 2026-05-10

Cross-platform stability and action syntax pass. Verified on local macOS Apple
Silicon during implementation; Linux and Windows hardware-specific behavior is
fixture-covered locally and left to the GitHub Actions matrix / real machines
for runtime validation.

- **Action syntax** — unit tests cover `tr300 update`, `tr300 --update`,
  `tr300 --json update`, `tr300 install`, `tr300 uninstall`, and mixed-action
  rejection.
- **Collector stability** — subprocess helper tests cover success and timeout
  behavior; collector parser fixtures cover macOS battery/sysctl/vm_stat/scutil,
  Linux resolver/route/ZFS/dmidecode paths, and Windows PowerShell fallback
  JSON on Windows CI.
- **Output stability** — integration tests parse JSON with `serde_json`, verify
  fixed-width ASCII table rows, assert `--fast` omits slow conditional rows, and
  confirm help documents both action forms.
- **Local gate** — `cargo fmt -- --check`, `cargo clippy --all-targets
  --workspace -- -D warnings`, `cargo test --workspace --all-targets`, and
  `cargo build --release --workspace` pass on this Mac.
- **Runtime smoke** — `./target/release/tr300 --fast --json | python3 -m
  json.tool` parses successfully, and `./target/release/tr300 --ascii` renders
  the fixed-width report.
- **Fast timing** — sorted 7-run local macOS `--fast` times:
  `0.17, 0.18, 0.20, 0.21, 0.21, 0.23, 0.24` seconds; median `0.21s`.
- **CI verification** — `master` CI run 25642712712 passed fmt, clippy, tests,
  release builds, security audit, dist plan, and auto-run speed gates on macOS
  ARM, Linux, and Windows. Release run 25642853066 passed and published the
  v3.14.0 GitHub Release with 20 assets.
- **Deferred** — admin-only Windows RDP history is not implemented in this pass;
  current Windows elevation wording is limited to BitLocker status.

### v3.14.1 — 2026-05-11

Release confidence patch after the v3.14.0 CI fix-forward. No new runtime
collector or renderer behavior.

- **Latest pre-bump CI verification** — `master` CI run 25643018578 passed on
  commit `5709f9a` across fmt, clippy, tests, release builds, security audit,
  dist plan, and auto-run speed gates on macOS ARM, Linux, and Windows.
- **Local gate before release prep** — `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`, and
  `cargo test --workspace --all-targets` passed on this Mac before bumping
  v3.14.1.
- **Release commit local gates** — repeated `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`,
  `cargo test --workspace --all-targets`, and
  `cargo build --release --workspace` on the v3.14.1 commit. Runtime smoke
  also passed: `./target/release/tr300 --version` printed `tr300 3.14.1`,
  and `./target/release/tr300 --fast --json | python3 -m json.tool` parsed.
- **CI verification** — `master` CI run 25645894617 passed on commit
  `3328a8e` across fmt, clippy, tests, release builds, security audit, dist
  plan, and auto-run speed gates on macOS ARM, Linux, and Windows.
- **Release verification** — release.yml run 25645999755 passed plan, six
  target artifact builds, global artifacts, host, and announce jobs. The
  v3.14.1 GitHub Release is non-draft, non-prerelease, and published with
  20 cargo-dist assets.

### v3.14.2 — 2026-05-11

Crates.io publication, ND-style updater strategy chain, install/release docs,
and project identity cleanup. Runtime report collection/rendering behavior is
unchanged outside `tr300 update`.

- **Local release gates** — `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`,
  `cargo test --workspace --all-targets`, `cargo package --locked --list`,
  `cargo publish --dry-run --locked`, and `~/.cargo/bin/dist plan` passed on
  this Mac before publishing. Package list contained 36 release files and
  excluded `.codex`, `.claude`, `.firecrawl`, `.github`, agent guides, and
  unrelated historical implementation files.
- **Update behavior tests** — unit tests cover cargo-first ordering on Unix and
  Windows, installer fallback ordering when cargo is unavailable, and JSON
  legacy `"method"` mapping vs precise `"strategy"` values.
- **CI verification** — `master` CI run 25647466576 passed on commit
  `a6c3841` across fmt, clippy, tests, release builds, security audit, dist
  plan, and auto-run speed gates on macOS ARM, Linux, and Windows.
- **Crates.io verification** — crates-publish run 25647553585 checked the
  exact CI-tested SHA, reran fmt/clippy/tests/package/dry-run, and published
  `tr-300` 3.14.2 to crates.io with license
  `PolyForm-Noncommercial-1.0.0`, binary `tr300`, and rust-version `1.95`.
  Initial run 25647407638 failed before publishing due the crates.io version
  check missing a descriptive data-access `User-Agent`; follow-up commit
  `a6c3841` fixed the workflow.
- **Release verification** — release.yml run 25647597021 passed plan, six
  target artifact builds, global artifacts, host, and announce jobs. The
  v3.14.2 GitHub Release is non-draft, non-prerelease, and published with
  20 cargo-dist assets.

### v3.15.1 — 2026-05-15

Patch — fix-forward of v3.15.0 release.yml WiX build failure. No runtime
behavior changes from v3.15.0.

**Local gates verified (Windows 11 25H2 build 26200.8457):**
- `cargo fmt --all -- --check` — clean
- `cargo clippy --all-targets --workspace -- -D warnings` — clean
- `cargo test --workspace --all-targets` — 79 passed (61 lib + 18 integration)
- `cargo package --locked --list` — 38 files (+1 from v3.15.0's 37 = `wix-corporate/corporate.wxs`)
- `cargo publish --dry-run --locked` — clean
- `cargo build --release --locked` — clean
- `./target/release/tr300 --version` → `tr300 3.15.1`

**WiX MSI builds verified locally with portable WiX 3.11.2.4516** —
downloaded `wix311-binaries.zip` from
[github.com/wixtoolset/wix3/releases/tag/wix3112rtm](https://github.com/wixtoolset/wix3/releases/tag/wix3112rtm),
extracted to a portable directory (no admin install):

- **Global MSI** via cargo-wix: `cargo wix --no-build --nocapture` →
  produces `target/wix/tr300-3.15.1-x86_64.msi` (1.9 MB), exit 0.
- **Corporate MSI** via bare WiX:
  `candle.exe -arch x64 -dVersion=3.15.1 -dCargoTargetBinDir=target/release ... wix-corporate/corporate.wxs`
  then `light.exe -sice:ICE38 -sice:ICE64 -sice:ICE91 -ext WixUIExtension ...`
  → produces `tr300-x86_64-pc-windows-msvc-corporate.msi` (1.9 MB),
  both exit codes 0.

**Path-classification unit tests** (from v3.15.0, unchanged): 4 tests
covering `classify_install_path()` for Program Files / LocalAppData /
.cargo\\bin / random paths all pass.

**Post-release CI verification (all five workflow runs green):**
- **master CI run 25902114185** on commit `b37e783` — fmt + clippy +
  tests + builds + speed gates green across Linux + macOS ARM + Windows
  (macOS ARM test flake non-blocking via existing `continue-on-error`
  knob from v3.14.5).
- **crates-publish run 25902206318** — published `tr300` 3.15.1 to
  crates.io at 2026-05-15 05:35:19 UTC from the CI-tested SHA.
- **release.yml run 25902253637** on tag `v3.15.1` — all 10 jobs green
  (plan + 6 build-local-artifacts + build-global-artifacts + host +
  announce); GitHub Release published 05:41:10 UTC with the initial 22
  cargo-dist assets (the Windows MSI build that failed for v3.15.0
  succeeded cleanly this time).
- **windows-installers.yml run 25902607841** — FAILED on the first
  workflow_dispatch retry with `candle.exe CNDL0103` because PowerShell
  parsed `-dVersion=3.15.1` as two tokens at the dots. Fixed in
  commit `5883627` by quoting all `-D` / `/D` define args.
- **windows-installers.yml run 25902740025** — SUCCESS on the second
  workflow_dispatch retry. Built and uploaded the 6 additional assets
  (Corporate MSI + Global EXE + Corporate EXE + their `.sha256`
  sidecars).

**Final v3.15.1 GitHub Release: 28 assets** (verified via
`gh release view v3.15.1`). All four first-class Windows installers
present (Global MSI, Corporate MSI, Global EXE setup, Corporate EXE
setup) plus 6 platform binary archives plus the cargo-dist
installer scripts plus legacy `tr-300-installer.*` aliases plus
source tarball plus metadata.

**Three fix-forward CI commits on master after the v3.15.1 release
commit `b37e783`:**
- `7715b93` — `windows-installers.yml` trigger swap (release.published
  → workflow_run + workflow_dispatch). Driven by v3.15.1 hitting the
  GITHUB_TOKEN loop-prevention rule that suppresses release.published
  downstream events.
- `5883627` — PowerShell `-D`/`/D` argument quoting fix. Driven by run
  25902607841 catching candle on `.15.1`.
- (Final docs commit recording all of the above)

**Pending verification (real Windows hardware):**
Same matrix as v3.15.0 (the 15-row install/upgrade/`tr300 update` grid
below). Now testable with actual installer downloads from the v3.15.1
GitHub Release.

### v3.15.0 — 2026-05-14

Four-installer Windows distribution model — adds Corporate MSI plus Global and
Corporate EXE installers (Inno Setup) to every release, with `tr300 update`
now MSI/EXE-aware via a `HKCU\Software\TR300\InstallSource` registry marker.
No runtime collector or renderer changes; the binary's behavior is identical
to v3.14.5 outside the update flow.

**Local gates verified:**
- `cargo check --all-targets` — clean (added `winreg = "0.52"` dependency).
- `cargo clippy --all-targets --workspace -- -D warnings` — clean.
- `cargo test --workspace --all-targets` — 61 library tests + 18 integration
  tests + 0 doc tests = 79 passed. New tests in `src/update.rs`:
  `install_origin_classify_program_files_is_msi_global`,
  `install_origin_classify_localappdata_is_msi_corporate`,
  `install_origin_classify_cargo_bin_is_cargo_or_installer`,
  `install_origin_classify_random_path_is_unknown`,
  `install_origin_json_ids_are_kebab_case`,
  `new_strategies_have_stable_json_ids`,
  `new_strategies_have_distinct_labels`, plus extended assertions in
  `json_method_maps_to_legacy_taxonomy` covering the four new variants.
- `cargo fmt --all -- --check` — clean.

**Manual install/upgrade matrix (Windows 11 25H2 build 26200.8457):**
The 4-installer × {fresh install, in-place upgrade, `tr300 update`} grid.
Rows marked "Pending" need a published v3.15.0 release to test against (the
update flow needs a `latest` to compare to). The local-build cases verify the
installer formats can be produced and run end-to-end on this host before
release.

| # | Scenario | Expected | Status |
|---|---|---|---|
| 1 | MSI Global fresh install (admin) | UAC → `C:\Program Files\tr300\bin\`. ARP shows "tr300 3.15.0". Registry marker = `msi-global`. | Pending hardware test |
| 2 | MSI Corporate fresh install (non-admin) | No UAC → `%LocalAppData%\Programs\tr300\bin\`. ARP shows "tr300 (Corporate Edition) 3.15.0". Marker = `msi-corporate`. | Pending hardware test |
| 3 | EXE Global fresh install (admin) | UAC → `C:\Program Files\tr300\bin\`. ARP shows "tr300 3.15.0" (Inno Setup product). Marker = `exe-global`. | Pending hardware test |
| 4 | EXE Corporate fresh install (non-admin) | No UAC → `%LocalAppData%\Programs\tr300\bin\`. ARP shows "tr300 (Corporate Edition) 3.15.0". Marker = `exe-corporate`. | Pending hardware test |
| 5–8 | In-place upgrade (3.15.0 → 3.15.1) of each | WiX `MajorUpgrade` (MSI) / Inno Setup AppId match (EXE) silently uninstalls old + installs new. | Pending v3.15.1 |
| 9–12 | `tr300 update` from each install | Reads registry → matching strategy → downloads installer → runs it. | Pending v3.15.1 |
| 13 | `tr300 update` on `cargo install` install (regression) | Path-based fallback returns CargoOrInstaller; legacy chain runs. Unchanged behavior. | ✓ unit-verified (`install_origin_classify_cargo_bin_is_cargo_or_installer` test) |
| 14 | Coexistence (install MSI + EXE of same edition) | Two ARP entries, last-installed marker wins. Documented in README as "pick one". | Pending hardware test |
| 15 | CI green | ci.yml passes on the release commit pre-tag. After tag push: release.yml uploads 22 cargo-dist assets; windows-installers.yml uploads 6 more (Corp MSI + Global EXE + Corp EXE + their .sha256). Total 28 release assets. | Pending tag push |

**Path-classification unit test coverage** (`src/update.rs::classify_install_path`):

```rust
classify("C:\\Program Files\\tr300\\bin\\tr300.exe")              → MsiGlobal
classify("c:\\PROGRAM FILES\\tr300\\BIN\\tr300.exe")              → MsiGlobal (case-insensitive)
classify("C:\\Users\\alice\\AppData\\Local\\Programs\\tr300\\bin\\tr300.exe") → MsiCorporate
classify("C:\\Users\\alice\\.cargo\\bin\\tr300.exe")              → CargoOrInstaller
classify("D:\\portable\\tr300\\tr300.exe")                         → Unknown
classify("C:\\Users\\alice\\Downloads\\tr300.exe")                 → Unknown
```

**Pending verification (post-release, real Windows hardware):**
- All four installers actually produce valid Windows Installer / Inno Setup
  artifacts in the CI build. Local verification deferred to the first CI run
  on the feature branch.
- UAC prompt behavior matches scope on real hardware (Global → prompts,
  Corporate → does not).
- SmartScreen "Windows protected your PC" on a fresh download of each EXE
  installer (unsigned binary). User clicks "More info → Run anyway" path
  documented in README.
- `gh release upload --clobber` re-run idempotency in the windows-installers.yml
  workflow (verified by simulating a failed-mid-flight upload).
- WiX MajorUpgrade across the v3.14.x perMachine MSI → v3.15.0 perMachine MSI
  upgrade. The UpgradeCode `5CD540A8-AD16-4B0F-8CE4-51FF641DE181` is unchanged
  from v3.13.1+, so MajorUpgrade should silently replace.

### v3.14.5 — 2026-05-14

Windows install error advisor + Display-formatted main()-level errors.
Verified on the same Windows 11 25H2 (build 26200.8457) host as v3.14.4,
unelevated user session.

- **Permission-denied write path.** Reproduced via
  `attrib +R "$PROFILE"` to force `fs::write` to fail with Windows
  error 5. `tr300 install` output (excerpt):
  ```
  tr300 install: Can't write to your PowerShell profile.

    Path:  C:\Users\hey\Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1
    Cause: Access is denied. (os error 5) (Windows error 5)

  Likely reasons (most common first):
    - Your organization restricts writes via Intune MDM, Active Directory Group
        Policy, AppLocker, or Windows Defender Application Control (WDAC). Ask
        IT to allow writes to:
            C:\Users\hey\Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1
    - Antivirus / EDR (Defender, CrowdStrike, SentinelOne, etc.) is treating the
        profile edit as suspicious. Add an exclusion for the path above.
    - The file or folder is owned by another user or by SYSTEM. From an admin
        PowerShell you can re-take ownership:
            takeown /F "..." /R

  Manual `tr300` still works from the prompt; only the auto-run on new shells is
  affected. After addressing the cause above, re-run `tr300 install`.

  Error: Platform operation failed: write profile: Access is denied. (os error 5)
  ```
  Exit code: 1. After `attrib -R` the next `tr300 install` succeeded.
- **OneDrive-vs-plain path branch.** Pure-function unit tests verify
  `looks_like_onedrive_path()` matches `\OneDrive\`,
  `\OneDrive - Acme Corp\`, and case-variant forms; non-OneDrive paths
  return false. The dispatch logic in `fail_install()` is direct
  conditional logic from there.
- **Happy path didn't regress.** `tr300 install` with the file writable
  produced the same "Modified PowerShell profile:" / "Installation
  complete!" output as v3.14.4, exit code 0.
- **Local gates.** `cargo fmt -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`,
  `cargo test --workspace` (54 lib + 18 integration + 1 doc — up from
  v3.14.4's 47 lib via 7 new path-inspection tests) all passed on this
  host.
- **Release pipeline (with macOS ARM workaround).** Six commits between
  the initial release commit and the green CI:
  - `06161b2` initial release commit — CI failed on Release Build (macOS
    ARM) at 0s, Test (macOS ARM) passed
  - `ff199d5` empty-commit retrigger — Test + Release Build (macOS ARM)
    both failed at 0s
  - `be8f2a0` empty-commit retrigger — Test (macOS ARM) failed at 0s,
    Release Build (macOS ARM) succeeded
  - `158dc2e` reverted the v3.14.5 main.rs Display-rendering change to
    isolate whether it was code-correlated; same Test (macOS ARM) failed
    at 0s pattern, Release Build (macOS ARM) succeeded — confirmed
    infrastructure, not code
  - `667e466` added `continue-on-error: ${{ matrix.os == 'macos-latest'
    }}` to ci.yml test + build matrix entries; workflow conclusion
    still failed because Auto-run speed (macOS ARM) also failed
    without the knob
  - `a21a4d1` extended the same knob to the speed job; **final green
    CI** (workflow conclusion = success despite macOS ARM Test +
    Auto-run-speed individual failures)
  - CI run 25850693664 succeeded; crates-publish run 25850823118
    published `tr300 3.14.5` to crates.io; tag `v3.14.5` push triggered
    release.yml run 25850864213 which built all 22 artifacts. GitHub
    Release v3.14.5 published non-draft non-prerelease.
  - The 0-second cargo abort pattern (cache restore succeeds, then
    cargo itself exits instantly without producing compile output) is
    structurally not a code-compilation failure. Linux + Windows green
    on every retry. v3.14.4 on a structurally similar tree passed
    cleanly hours earlier.

### v3.14.4 — 2026-05-14

Windows `tr300 install` execution-policy preflight. Verified on the same Windows
11 25H2 (build 26200.8457) host the user reported the original failure on,
under a non-admin session.

- **Reproduce the broken state** — `powershell -NoProfile -Command "Get-ExecutionPolicy -List"`
  returned `Undefined` at every scope (the resolved effective policy is
  `Restricted` on Windows Client when all scopes are Undefined). This matches
  the exact fresh-machine state the user reported.
- **Auto-fix path** — `./target/release/tr300.exe install` printed
  `Set PowerShell CurrentUser execution policy: Undefined -> RemoteSigned`,
  followed by the existing "Modified PowerShell profile:" /
  "Installation complete!" output. `Get-ExecutionPolicy -Scope CurrentUser`
  returned `RemoteSigned` after the install.
- **Fresh shell loads the profile** — `powershell -Command "exit 0"` (full
  profile load, no `-NoProfile`) printed the TR-300 fast-mode auto-run table
  with no `UnauthorizedAccess` / PSSecurityException. The exact failure mode
  the user reported is fixed end-to-end.
- **Idempotency** — re-running `tr300 install` with the policy already at
  `RemoteSigned` produced no policy-change message and no duplicated
  `# TR-300` markers in `$PROFILE`.
- **AllSigned not-downgraded** — set `CurrentUser` to `AllSigned`, ran
  `tr300 install`, observed the warning text ("PowerShell CurrentUser
  execution policy is 'AllSigned' — TR-300 will not change this." plus the
  remediation options) and confirmed `Get-ExecutionPolicy -Scope CurrentUser`
  was *still* `AllSigned` afterwards. The alias-write half still succeeded
  ("Installation complete!" printed); the auto-run won't fire under
  `AllSigned` without signing, as documented.
- **Local gates** — `cargo fmt -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`, and
  `cargo test --workspace` (47 lib + 18 integration + 1 doc) passed on this
  Windows host after the change. The clippy pass required moving the
  pre-existing `powershell_fallback_tests` module to the end of
  `src/collectors/platform/windows.rs` to satisfy
  `clippy::items_after_test_module`; the previous structure had the test
  module mid-file with ~270 lines of non-test items after it, and that lint
  had never tripped CI because clippy runs Linux-only and the file is
  `#[cfg(target_os = "windows")]`-gated.
- **GPO-locked path** — not verified on this non-domain machine. The
  fallback warning text is exercised at the unit level via the AllSigned
  path (same `TrySetResult::StillBlocked` rendering).
- **Release pipeline verified end-to-end.** CI run 25848439537 succeeded
  on commit `ac3fd34` across all 13 jobs (fmt, clippy, audit, dist-plan,
  tests on three platforms, release builds on three platforms, auto-run
  speed gates on three platforms). The previous commit `35fb65a` (a
  docs-only commit) had failed on macOS ARM in a flaky way; my commit's
  green macOS ARM result confirmed it was transient runner noise, not a
  code regression. Crates.io publish run 25848562250 then published
  `tr300 3.14.4` to crates.io from that same SHA. Tag `v3.14.4` push
  triggered release.yml run 25848716551 which built six target binaries
  (Linux x64 gnu/musl, Linux ARM64 gnu, macOS Intel, macOS ARM, Windows
  x64) plus the MSI installer and the shell/PowerShell installer
  scripts. GitHub Release published non-draft, non-prerelease with 22
  assets including the legacy `tr-300-installer.*` aliases for
  v3.14.2-and-earlier updater compatibility. `tr300 update --json` from
  the local v3.14.4 binary reported `latest_version=3.14.4` /
  `update_available=false`, confirming the release is discoverable via
  the GitHub API.

### v3.14.3 — 2026-05-11

Canonical crates.io package rename from the deleted `tr-300` package name to
`tr300`, plus matching self-update, library import path, installer URL, MSI
name, and release documentation updates.

- **Crates.io availability check** — `https://crates.io/api/v1/crates/tr300`
  returned 404 before release, confirming the corrected package name is
  available for creation.
- **Local release gates** — `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --workspace -- -D warnings`, and
  `cargo test --workspace --all-targets` passed on this Mac after the package
  rename. Test counts: 38 library tests and 18 integration tests.
- **Package verification** — `cargo package --locked --allow-dirty --list`
  listed the expected 36 release files, and
  `cargo publish --dry-run --locked --allow-dirty` packaged and verified
  `tr300 v3.14.3` successfully before the release commit. After committing,
  the strict `cargo package --locked --list` and
  `cargo publish --dry-run --locked` gates also passed.
- **cargo-dist verification** — `dist plan` passed and announced canonical
  `tr300-*` release artifacts, including `tr300-installer.sh`,
  `tr300-installer.ps1`, six platform archives, the Windows MSI, checksums,
  and source tarball. The checked-in release workflow adds legacy
  `tr-300-installer.*` aliases for v3.14.2 updater compatibility.
- **CI verification** — `master` CI run 25648618096 passed on commit
  `25305d8` across fmt, clippy, tests, release builds, security audit, dist
  plan, and auto-run speed gates on macOS ARM, Linux, and Windows.
- **Crates.io verification** — crates-publish run 25648707510 checked the
  exact CI-tested SHA, reran fmt/clippy/tests/package/dry-run, and published
  `tr300` 3.14.3 to crates.io with license
  `PolyForm-Noncommercial-1.0.0`, binary `tr300`, library target `tr300`,
  and rust-version `1.95`.
- **Release verification** — release.yml run 25648740343 passed plan, six
  target artifact builds, global artifacts, host, and announce jobs. The
  v3.14.3 GitHub Release is non-draft, non-prerelease, and published with
  22 cargo-dist assets: canonical `tr300-*` archives/installers/checksums,
  source assets, `dist-manifest.json`, and the legacy
  `tr-300-installer.sh` / `tr-300-installer.ps1` aliases.

### v3.11.0 — 2026-04-27

Windows accuracy + BitLocker (PR #4). Verified on Windows 11 25H2 (build 26200.8246), unelevated user session:

- **OS row** — was `Windows 11 (26200)`, now `Windows 11 25H2`. Registry-based detection working.
- **Kernel row** — was `26200`, now `26200.8246` (full build with UBR).
- **Last-login row** — was `Login tracking unavailable`, now real timestamp `Tue Apr 21 22:12` (matches uptime). WTSLogonTime returned 0 (console session quirk); fell back to GetTickCount64-derived boot time as designed.
- **CPU freq row** — still `1.4 GHz` on this host (machine is power-plan throttled at 1400 MHz; CPUID leaf 16h returns 0 on Meteor Lake; CallNtPowerInformation correctly reports 1400 MaxMhz). Implementation correct; will show higher values on machines with full performance power plan or older Intel chips where leaf 16h works.
- **Hypervisor row** — was `Hypervisor Present`, now `Bare Metal (Hyper-V/VBS)`. CPUID returned `Microsoft Hv` correctly; SMBIOS manufacturer disambiguated to "physical host with VBS active".
- **Encryption row** — absent on this user's unelevated session (Win32_EncryptableVolume returned access-denied as expected). Footer hint covers the gap. Will surface on Win11 Device Encryption laptops and admin sessions.
- **Architecture row** — `x86_64` (unchanged on x64 host running x64 binary; IsWow64Process2 implementation will activate on ARM64 hosts).
- **Footer hint** — still renders correctly with the BitLocker mention; wording was later narrowed to implemented BitLocker-only elevated data.
- Integration tests: 13 passed (1 new for JSON `encryption` key); library tests: 15 passed.

Pending verification (deferred or platform-locked):
- Windows 11 ARM64 host (C.2 IsWow64Process2 emulation annotation)
- Windows 11 with admin shell (BitLocker full method visible)
- Windows 11 with Device Encryption ON, unelevated (BitLocker row should appear)
- Windows 11 in a real Hyper-V VM (CPUID `Microsoft Hv` + Microsoft Corp manufacturer → `Hyper-V`, not `Bare Metal (Hyper-V/VBS)`)
- Windows running inside KVM / VMware / VirtualBox (CPUID-based hypervisor brand detection)

### v3.12.0 — 2026-04-28

Windows accuracy refinements (PR #4b). Verified on Windows 11 25H2 (build 26200.8246), unelevated user session:

- **MACHINE IP / DNS IP rows (C.4)** — `GetBestInterfaceEx`-driven adapter selection working. With no VPN active, `MACHINE IP` resolved to `10.1.0.85` (LAN adapter selected as default route by the kernel — correct). `DNS IP 1` resolved to `10.1.0.1` (LAN gateway DNS — correct). Falls through to legacy first-match order when `get_best_route_interface_index()` returns `None`. JSON output includes `network.machine_ip` and `network.dns_servers[]` populated by the same path.
- **UPTIME row (C.5)** — `detect_fast_startup()` correctly read `HiberbootEnabled = 1` from registry. `last_cold_boot_seconds()` parsed `Win32_OperatingSystem.LastBootUpTime` via `wmi::WMIDateTime` (early hand-written CIM datetime parser was discarded after testing — wmi crate's serde wrapper handles the format natively). On this session the cold-boot time and kernel session age aligned within 1 hour, so the parenthetical annotation correctly stayed dormant. The `(session: …)` annotation will activate on hosts where Shut Down + Boot used Fast Startup hibernation resume (annotation appears when divergence > 1h).
- **JSON `os.session_uptime_seconds` key** — present in every output, nullable per design. New integration test `test_json_includes_session_uptime_seconds_key` pins the contract.
- **`--fast` median timing** — unchanged from v3.11.x baseline (~308 ms). Phase B is full-mode-only; the C.5 WMI cold-boot query is gated on `mode == CollectMode::Full`.
- Integration tests: 14 passed (1 new for `os.session_uptime_seconds`); library tests: 15 passed.

Pending verification (deferred or platform-locked):
- Windows 11 with active VPN client (Tailscale, WireGuard, OpenVPN, Cisco AnyConnect): `MACHINE IP` should swap between LAN address and tunnel address as VPN toggles on/off
- Windows 11 host immediately after Shut Down + Boot (Fast Startup hibernation resume): `UPTIME` row should display `(session: …)` annotation with kernel-session age shorter than cold-boot age
- Windows 11 host immediately after Restart (cold boot, bypasses Fast Startup): annotation should NOT appear (sysinfo uptime ≈ WMI cold-boot time)
- Windows host with `IP Helper` service disabled: `GetBestInterfaceEx` should fail and the function should fall through to legacy first-match adapter ordering

### v3.13.0 — 2026-04-28

PR #5 partial — Windows polish. Verified on Windows 11 25H2 (build 26200.8246), unelevated user session, fully-charged Alienware laptop on AC:

- **BATTERY row (C.10 + C.10b)** — was `100% (Discharging (High))` (legacy WMI `Win32_Battery`'s confusing `BatteryStatus` mapping), now `AC Power` (clean: percentage at full charge is uninformative, just shows AC state). Native `GetSystemPowerStatus` call confirmed working — no COM round-trip overhead. The 5-state model also covers gaming-laptop "PSU undersized for peak GPU draw" → `X% (Plugged in)`, firmware-limited charging (ThinkPad battery longevity) → also `X% (Plugged in)`, and the historical off-AC `X% (Discharging)` / `(Critical)` / `(Low)` states.
- **CORES row (C.9)** — value unchanged (1 socket on this single-package CPU), but now via native `GetLogicalProcessorInformationEx` walking variable-length `SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX` records. ~10x faster than the WMI path it replaced.
- **GPU rows (C.8)** — three hardware adapters detected: Intel Arc Graphics, NVIDIA GeForce RTX 4070 Laptop GPU, Trigger 6 External Graphics. No "Microsoft Basic Render Driver" or other software adapters (registry-prefer path doesn't enumerate them; `filter_software_gpus` name-based filter is the second line of defense).
- **SHELL row (C.11)** — `bash` (we're in Git Bash). PSCore detection fell through correctly (no PowerShell 7+ installed on this host); legacy WinPS-5.x path works as before. The PSCore detection logic was unit-verified by inspecting the `reg query` output format.
- **TERMINAL row (C.12)** — was `Console`, now `Claude Code`. Parent-process walk via Toolhelp32 correctly traversed `tr300.exe → bash.exe → claude.exe` and matched the "Claude Code" label. Verified by manual `Get-Process` parent-walk in PowerShell which produced the same chain.
- **Elevation footer** — the Windows admin hint still renders correctly in v3.13.0 (feature shipped v3.10.0, no regression; wording was later narrowed to BitLocker-only). Suppressed by `--no-elevation-hint` flag and never rendered in `--fast` mode.
- **JSON additive keys** — `cpu.gpus` and existing keys all present; no new top-level keys added in v3.13.0 (no schema bump per MASTER_PLAN §4.9).
- **`--fast` median timing** — 338 ms (sorted-7 middle: 0.332, 0.333, 0.337, 0.338, 0.339, 0.376, 0.394). +30 ms vs v3.11 baseline ~308 ms. Within 100 ms budget per MASTER_PLAN §5; well under 1500 ms CI gate. Slight regression attributed to additional winapi feature bindings linked into the binary; full-mode collectors are equal-or-faster (C.9 saves ~30 ms via native socket count, C.10 saves ~40 ms via native battery, neither on the fast path).
- Integration tests: 14 passed (no new tests in v3.13.0; the existing test suite covers the additive changes); library tests: 15 passed.

Pending verification (deferred to future sessions):
- Windows 11 host with PowerShell 7+ installed (`HKLM\SOFTWARE\Microsoft\PowerShellCore\InstalledVersions\<GUID>` populated): SHELL row should show `PowerShell 7.x.y` instead of falling back to legacy 5.x detection
- Windows 11 host launched directly from Windows Terminal (without env-var inheritance loss): `WT_SESSION` env var path should match before the parent walk runs; verifies the env-var fast path
- Windows 11 host launched from WezTerm / Alacritty / Cursor / Tabby / Hyper / Ghostty / Kitty: parent walk should match the respective terminal label
- Gaming laptop running an active GPU-heavy load that exceeds AC brick wattage: BATTERY row should show `X% (Plugged in)` with percentage decreasing over time (validates the C.10b heuristic for the supplementing-from-battery case)
- ThinkPad / ASUS with battery-longevity firmware mode capping charge at 60-80%: BATTERY row should also show `X% (Plugged in)` (the same heuristic catches both the "PSU undersized" and "firmware limit" cases since they're indistinguishable from a single-snapshot SYSTEM_POWER_STATUS)
- Windows host with admin shell: BATTERY / CORES / GPU rows unchanged (no admin-gated behavior in v3.13.0)

### v3.13.1 — 2026-04-29

Release infrastructure fix (task #54). No runtime behavior changes — the binary is byte-identical to v3.13.0 modulo the version string. Verified on Windows 11 25H2 (build 26200.8246), unelevated user session:

- **Local build sanity** — `cargo fmt --check`, `cargo clippy --all-targets --workspace -- -D warnings`, `cargo test --workspace --all-targets`, `cargo build --release --workspace` all green. `target/release/tr300 --version` reports `3.13.1`. `--fast --json | head -5` parses; `--ascii` renders identically to v3.13.0.
- **`rust-toolchain.toml` doesn't break local development** — the file pins to `1.95`, the same minor that `Cargo.toml`'s `rust-version` already declares. Existing rustup-managed toolchains on the dev host satisfy the pin transparently.

Post-tag verification (run 25096833278 on tag `v3.13.1` → `086ef0a`):

- **`release.yml` succeeded across all 10 jobs** (vs 3/6 on v3.13.0):
  `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `x86_64-pc-windows-msvc` all green; `plan` + `build-global-artifacts` + `host` + `announce` no longer skipped.
- **`gh release view v3.13.1 -R QubeTX/qube-machine-report`** returns the v3.13.1 release with **20 assets**:
  6 platform binaries as `.tar.xz` + matching `.sha256` (12 files), Windows `.zip` + `.sha256` + `.msi` + `.msi.sha256` (4 files), `source.tar.gz` + `.sha256`, `dist-manifest.json`, `sha256.sum`, `tr-300-installer.sh`, `tr-300-installer.ps1`. **First successful GitHub Release publication since v3.10.0** — the README installer one-liner is unblocked.
- **Fix-forward note:** The first attempt (`c2e6a65`) had only `channel = "1.95"` and CI's Format + Clippy jobs failed with `error: 'cargo-fmt' is not installed for the toolchain '1.95-x86_64-unknown-linux-gnu'`. Root cause: rustup processes a rust-toolchain.toml with only the default profile (rustc + cargo + rust-std) and ignores any action-level `components:` field passed to `dtolnay/rust-toolchain@stable`. Resolved by `086ef0a` which adds `components = ["rustfmt", "clippy"]` to the file. Documented inline in `CLAUDE.md` § "MSRV policy v3.13.1+" and the auto-memory release-process reference. Anyone touching rust-toolchain.toml in the future MUST keep the components list populated unless they also remove the rustfmt/clippy CI jobs.
