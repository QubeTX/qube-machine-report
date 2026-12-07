// Self-update for TR-300
//
// Checks the GitHub releases API for a newer version and dispatches to an
// installer strategy that matches how this binary was installed. On Windows
// (v3.15.0+), the four first-class installers (MSI Global, MSI Corporate,
// EXE Global, EXE Corporate) write scoped HKCU\Software\TR300
// InstallSourceGlobal/InstallSourceCorporate markers plus the legacy
// InstallSource value, which `detect_install_origin()` reads to pick the
// matching MSI/EXE for in-place upgrade. Cargo, cargo-dist, and macOS PKG
// installs use their own durable metadata/receipt. Ambiguous or portable
// origins do not mutate the machine.

use crate::config::{Config, OutputFormat};
use crate::VERSION;

#[cfg(windows)]
use crate::trusted_process::windows_system_directory as trusted_windows_system_directory;

#[cfg(target_os = "macos")]
use crate::collectors::command::{run_prepared_output, CommandTimeout};

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(windows, target_os = "macos", test))]
mod staging;
#[cfg(any(windows, target_os = "macos", test))]
use staging::StagedInstaller;
#[cfg(all(windows, feature = "windows-setup"))]
mod arm_setup;
#[cfg(all(windows, feature = "windows-setup"))]
#[doc(hidden)]
pub use arm_setup::run_native_setup;

static JSON_UPDATE_MODE: AtomicBool = AtomicBool::new(false);

/// GitHub API endpoint for the latest release.
const RELEASES_URL: &str =
    "https://api.github.com/repos/QubeTX/qube-machine-report/releases/latest";

const RELEASE_DOWNLOAD_BASE: &str =
    "https://github.com/QubeTX/qube-machine-report/releases/download";
const SHELL_INSTALLER_ASSET: &str = "tr300-installer.sh";
const PS_INSTALLER_ASSET: &str = "tr300-installer.ps1";
const MSI_GLOBAL_ASSET: &str = "tr300-x86_64-pc-windows-msvc.msi";
const MSI_CORPORATE_ASSET: &str = "tr300-x86_64-pc-windows-msvc-corporate.msi";
const EXE_GLOBAL_ASSET: &str = "tr300-x86_64-pc-windows-msvc-setup.exe";
const EXE_CORPORATE_ASSET: &str = "tr300-x86_64-pc-windows-msvc-corporate-setup.exe";
const ARM_MSI_GLOBAL_ASSET: &str = "tr300-aarch64-pc-windows-msvc.msi";
const ARM_MSI_CORPORATE_ASSET: &str = "tr300-aarch64-pc-windows-msvc-corporate.msi";
const ARM_EXE_GLOBAL_ASSET: &str = "tr300-aarch64-pc-windows-msvc-setup.exe";
const ARM_EXE_CORPORATE_ASSET: &str = "tr300-aarch64-pc-windows-msvc-corporate-setup.exe";
const MAC_PKG_ASSET: &str = "tr300-universal-apple-darwin.pkg";
#[cfg(any(test, target_os = "macos"))]
const MAC_PKG_ID: &str = "com.qubetx.tr300.pkg";
#[cfg(any(test, target_os = "macos"))]
const MAC_BINARY_ID: &str = "com.qubetx.tr300";
#[cfg(any(test, target_os = "macos"))]
const MAC_TEAM_ID: &str = "M9D5379H93";

/// Crate name for cargo install.
const CRATE_NAME: &str = "tr300";

const MANUAL_INSTALL_URL: &str = "https://github.com/QubeTX/qube-machine-report#installation";
const RELEASES_PAGE: &str = "https://github.com/QubeTX/qube-machine-report/releases/latest";

/// Public docs and filenames stay versionless, but an update transaction pins
/// every downloaded byte to the immutable tag returned by the releases API.
fn release_asset_url(version: &str, asset: &str) -> String {
    format!("{RELEASE_DOWNLOAD_BASE}/v{version}/{asset}")
}

// ── Strategy types ─────────────────────────────────────────────────

/// Ordered candidate strategies for updating the binary.
///
/// For Windows MSI / EXE installer strategies (v3.15.0+), the runner picks
/// exactly one strategy based on `detect_install_origin()` and does NOT
/// fall back to a different installer type on failure — re-running a
/// different product would create coexistence problems (two ARP entries,
/// PATH ordering decides which wins). Cargo and cargo-dist users also get only
/// their detected channel; multiple launchers such as curl/wget may implement
/// that one channel, but no strategy crosses into another install method.
// The four MSI/EXE variants are only ever constructed by
// build_strategy_list() inside its #[cfg(windows)] block, so on non-Windows
// targets the dead_code lint flags them as never-constructed. The variants
// still need to exist on every platform so the label()/json_id()/json_method()
// match arms stay exhaustive and the try_strategy() dispatch arms compile.
// cfg_attr keeps Windows clippy strict (so missing wiring on Windows still
// trips the lint) while silencing it on Linux/macOS.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdateStrategy {
    Cargo,
    InstallerCurl,
    InstallerWget,
    InstallerPowerShell,
    /// Re-runs the Global perMachine MSI (UAC required, replaces v3.15.0+).
    MsiGlobal,
    /// Re-runs the Corporate perUser MSI (no UAC required).
    MsiCorporate,
    /// Re-runs the Global perMachine Inno Setup EXE (UAC required).
    ExeGlobal,
    /// Re-runs the Corporate perUser Inno Setup EXE (no UAC required).
    ExeCorporate,
    /// Opens the signed universal PKG directly and waits for Apple Installer.
    MacPkg,
}

impl UpdateStrategy {
    fn label(self) -> &'static str {
        match self {
            UpdateStrategy::Cargo => "cargo install",
            UpdateStrategy::InstallerCurl => "curl shell installer",
            UpdateStrategy::InstallerWget => "wget shell installer",
            UpdateStrategy::InstallerPowerShell => "PowerShell installer",
            UpdateStrategy::MsiGlobal => "Global MSI installer",
            UpdateStrategy::MsiCorporate => "Corporate MSI installer",
            UpdateStrategy::ExeGlobal => "Global EXE installer",
            UpdateStrategy::ExeCorporate => "Corporate EXE installer",
            UpdateStrategy::MacPkg => "macOS PKG installer",
        }
    }

    fn json_id(self) -> &'static str {
        match self {
            UpdateStrategy::Cargo => "cargo",
            UpdateStrategy::InstallerCurl => "installer_curl",
            UpdateStrategy::InstallerWget => "installer_wget",
            UpdateStrategy::InstallerPowerShell => "installer_powershell",
            UpdateStrategy::MsiGlobal => "msi_global",
            UpdateStrategy::MsiCorporate => "msi_corporate",
            UpdateStrategy::ExeGlobal => "exe_global",
            UpdateStrategy::ExeCorporate => "exe_corporate",
            UpdateStrategy::MacPkg => "mac_pkg",
        }
    }

    /// Backward-compatible label for the existing JSON `"method"` field.
    ///
    /// All MSI/EXE strategies map to `"installer"` to match the legacy
    /// taxonomy (anything that isn't `cargo install` was historically called
    /// an "installer"). External consumers looking for the specific installer
    /// type should read the precise `"strategy"` field instead.
    fn json_method(self) -> &'static str {
        if matches!(self, UpdateStrategy::Cargo) {
            "cargo"
        } else {
            "installer"
        }
    }

    #[cfg(windows)]
    fn from_global_worker_id(value: &str) -> Option<Self> {
        match value {
            "msi_global" => Some(Self::MsiGlobal),
            "exe_global" => Some(Self::ExeGlobal),
            _ => None,
        }
    }
}

/// Precise, cross-platform installation channel. An update never crosses from
/// one channel to another; ambiguous/portable installs fail safely with a
/// recovery link instead of creating a second copy.
// Each target constructs only its native subset, while shared matching/JSON
// code deliberately retains the complete cross-platform taxonomy.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstallChannel {
    MsiGlobal,
    MsiCorporate,
    ExeGlobal,
    ExeCorporate,
    PowerShellInstaller,
    ShellInstaller,
    Cargo,
    MacPkg,
    Unknown,
}

impl InstallChannel {
    fn json_id(self) -> &'static str {
        match self {
            Self::MsiGlobal => "msi-global",
            Self::MsiCorporate => "msi-corporate",
            Self::ExeGlobal => "exe-global",
            Self::ExeCorporate => "exe-corporate",
            Self::PowerShellInstaller => "powershell-installer",
            Self::ShellInstaller => "shell-installer",
            Self::Cargo => "cargo",
            // Preserve the v4.1.x public channel ID. The durable channel is the
            // com.qubetx.tr300.pkg receipt; v4.2.0 removes the DMG only from
            // the normal launch path, not from that installation identity.
            Self::MacPkg => "macos-dmg-pkg",
            Self::Unknown => "unknown",
        }
    }
}

/// Where this binary was installed from, on Windows.
///
/// Determines which installer `tr300 update` downloads and re-runs for an
/// in-place upgrade. First-class installers (the four MSI/EXE variants)
/// write a `HKCU\Software\TR300\InstallSource` registry marker on install;
/// `detect_install_origin()` reads that marker. Receipt/metadata detection
/// later distinguishes Cargo from cargo-dist without trusting the shared path.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum InstallOrigin {
    /// `C:\Program Files\tr300\bin\tr300.exe`, installed from wix/main.wxs.
    MsiGlobal,
    /// `%LocalAppData%\Programs\tr300\bin\tr300.exe`, from wix/corporate.wxs.
    MsiCorporate,
    /// `C:\Program Files\tr300\bin\tr300.exe`, from inno/global.iss.
    ExeGlobal,
    /// `%LocalAppData%\Programs\tr300\bin\tr300.exe`, from inno/corporate.iss.
    ExeCorporate,
    /// `~\.cargo\bin\tr300.exe` — installed via `cargo install` or the
    /// cargo-dist PowerShell installer. Receipt/Cargo metadata distinguishes
    /// the precise channel before strategy selection.
    CargoOrInstaller,
    /// Couldn't determine origin (custom install location, portable use,
    /// etc.). No update mutation is attempted.
    Unknown,
}

#[cfg(windows)]
impl InstallOrigin {
    /// String form for JSON output. Matches the registry marker values
    /// written by the installers; `cargo-or-installer` / `unknown` are
    /// synthesized by the path-based fallback.
    fn json_id(self) -> &'static str {
        match self {
            InstallOrigin::MsiGlobal => "msi-global",
            InstallOrigin::MsiCorporate => "msi-corporate",
            InstallOrigin::ExeGlobal => "exe-global",
            InstallOrigin::ExeCorporate => "exe-corporate",
            InstallOrigin::CargoOrInstaller => "cargo-or-installer",
            InstallOrigin::Unknown => "unknown",
        }
    }
}

#[derive(Debug)]
enum StrategyError {
    /// Required launcher/tool is unavailable or could not be spawned.
    Preflight(String),
    /// Strategy launched and exited non-zero.
    Runtime(String),
    /// A write, staged file, or launcher was blocked by endpoint/filesystem
    /// policy. Stop instead of trying more write-heavy strategies.
    PolicyBlocked(String),
}

#[cfg(windows)]
impl StrategyError {
    fn append(self, detail: impl AsRef<str>) -> Self {
        let detail = detail.as_ref();
        match self {
            Self::Preflight(message) => Self::Preflight(format!("{message}; {detail}")),
            Self::Runtime(message) => Self::Runtime(format!("{message}; {detail}")),
            Self::PolicyBlocked(message) => Self::PolicyBlocked(format!("{message}; {detail}")),
        }
    }

    fn message(&self) -> &str {
        match self {
            Self::Preflight(message) | Self::Runtime(message) | Self::PolicyBlocked(message) => {
                message
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AttemptKind {
    Skipped,
    Failed,
    Blocked,
}

#[derive(Debug)]
struct AttemptRecord {
    strategy: UpdateStrategy,
    kind: AttemptKind,
    message: String,
}

#[derive(Debug)]
struct UpdateFailure {
    attempts: Vec<AttemptRecord>,
}

// ── Color helpers ──────────────────────────────────────────────────

fn green(text: &str, config: &Config) -> String {
    if config.use_colors {
        format!("\x1b[32m{}\x1b[0m", text)
    } else {
        text.to_string()
    }
}

fn red(text: &str, config: &Config) -> String {
    if config.use_colors {
        format!("\x1b[31m{}\x1b[0m", text)
    } else {
        text.to_string()
    }
}

fn cyan(text: &str, config: &Config) -> String {
    if config.use_colors {
        format!("\x1b[36m{}\x1b[0m", text)
    } else {
        text.to_string()
    }
}

fn success_icon(config: &Config) -> &'static str {
    if config.use_unicode {
        "\u{2714}"
    } else {
        "[OK]"
    }
}

fn fail_icon(config: &Config) -> &'static str {
    if config.use_unicode {
        "\u{2718}"
    } else {
        "[FAIL]"
    }
}

// ── Public entry point ─────────────────────────────────────────────

/// Run the self-update flow. Returns an exit code (0 = success, 2 = error).
pub fn run(config: &Config) -> i32 {
    if config.format == OutputFormat::Json {
        return run_json();
    }

    println!();
    println!("  {} Checking for updates...", cyan("*", config));

    // Fetch latest version from GitHub
    let latest = match fetch_latest_version() {
        Ok(v) => v,
        Err(e) => {
            println!(
                "  {} {}",
                red(fail_icon(config), config),
                red(&format!("Failed to check for updates: {}", e), config),
            );
            return 2;
        }
    };

    let current = VERSION.to_string();

    let channel = detect_install_channel();
    if !update_needed(&current, &latest, channel) {
        println!(
            "  {} {}",
            green(success_icon(config), config),
            green(
                &format!("Already on the latest version (v{})", current),
                config
            ),
        );
        return 0;
    }

    println!(
        "  {} Update available: v{} {} v{}",
        cyan("*", config),
        current,
        cyan("->", config),
        latest,
    );

    let strategies = build_strategy_list(channel);
    if let Some(strategy) = strategies.first() {
        println!(
            "  {} Updating via {}...",
            cyan("*", config),
            strategy.label()
        );
    }
    println!();

    match execute_update(&latest, &strategies) {
        Ok(used) => {
            println!();
            println!(
                "  {} {}",
                green(success_icon(config), config),
                green(
                    &format!("Updated to v{} via {}", latest, used.label()),
                    config
                ),
            );
            0
        }
        Err(failure) => {
            println!();
            if failure.attempts.is_empty() {
                println!(
                    "  {} {}",
                    red(fail_icon(config), config),
                    red(
                        "No update was attempted because the installation channel is unknown or conflicting.",
                        config,
                    ),
                );
            } else {
                println!(
                    "  {} {}",
                    red(fail_icon(config), config),
                    red("Update failed. Strategies attempted:", config),
                );
                for record in &failure.attempts {
                    let kind = match record.kind {
                        AttemptKind::Skipped => "skipped",
                        AttemptKind::Failed => "failed",
                        AttemptKind::Blocked => "blocked",
                    };
                    println!(
                        "      · {} — {}: {}",
                        record.strategy.label(),
                        kind,
                        record.message
                    );
                }
            }
            println!();
            println!("  Your existing installation was left in place.");
            if let Some(asset) = recovery_asset_for_channel(channel) {
                println!(
                    "  Matching v{} installer: {}",
                    latest,
                    release_asset_url(&latest, asset)
                );
            }
            println!("  Fresh installer: {}", MANUAL_INSTALL_URL);
            println!("  Official latest release: {}", RELEASES_PAGE);
            2
        }
    }
}

// ── JSON output mode ───────────────────────────────────────────────

fn run_json() -> i32 {
    JSON_UPDATE_MODE.store(true, Ordering::Relaxed);
    let channel = detect_install_channel();
    let latest = match fetch_latest_version() {
        Ok(v) => v,
        Err(e) => {
            let mut payload = serde_json::json!({
                "action": "update",
                "success": false,
                "message": format!("Failed to check for updates: {}", e),
                "current_version": VERSION,
            });
            inject_update_context(&mut payload, channel, true);
            println!("{}", payload);
            return 2;
        }
    };

    let current = VERSION.to_string();
    let update_available = update_needed(&current, &latest, channel);

    if !update_available {
        let mut payload = serde_json::json!({
            "action": "update",
            "success": true,
            "message": "Already on the latest version",
            "current_version": current,
            "latest_version": latest,
            "update_available": false,
        });
        inject_update_context(&mut payload, channel, false);
        println!("{}", payload);
        return 0;
    }

    let strategies = build_strategy_list(channel);
    match execute_update(&latest, &strategies) {
        Ok(used) => {
            let mut payload = serde_json::json!({
                "action": "update",
                "success": true,
                "message": format!("Updated from v{} to v{}", current, latest),
                "current_version": current,
                "latest_version": latest,
                "update_available": true,
                "method": used.json_method(),
                "strategy": used.json_id(),
            });
            inject_update_context(&mut payload, channel, false);
            println!("{}", payload);
            0
        }
        Err(failure) => {
            let mut payload = update_failure_payload(&current, &latest, &failure, channel);
            inject_update_context(&mut payload, channel, true);
            println!("{}", payload);
            2
        }
    }
}

fn update_failure_payload(
    current: &str,
    latest: &str,
    failure: &UpdateFailure,
    channel: InstallChannel,
) -> serde_json::Value {
    let attempts: Vec<serde_json::Value> = failure
        .attempts
        .iter()
        .map(|record| {
            serde_json::json!({
                "strategy": record.strategy.json_id(),
                "result": match record.kind {
                    AttemptKind::Skipped => "skipped",
                    AttemptKind::Failed => "failed",
                    AttemptKind::Blocked => "blocked",
                },
                "message": record.message,
            })
        })
        .collect();
    let blocked = failure
        .attempts
        .iter()
        .any(|attempt| attempt.kind == AttemptKind::Blocked);
    let message = if failure.attempts.is_empty() {
        "Update not attempted because the installation channel is unknown or conflicting"
    } else {
        "Update failed; see attempts"
    };
    let mut payload = serde_json::json!({
        "action": "update",
        "success": false,
        "message": message,
        "current_version": current,
        "latest_version": latest,
        "update_available": true,
        "attempts": attempts,
        "manual_install_url": MANUAL_INSTALL_URL,
        "recovery_url": RELEASES_PAGE,
        "requires_user_action": true,
    });
    if let Some(asset) = recovery_asset_for_channel(channel) {
        payload["exact_installer_url"] =
            serde_json::Value::String(release_asset_url(latest, asset));
    }
    if blocked {
        payload["official_releases_url"] = serde_json::Value::String(RELEASES_PAGE.to_string());
    }
    payload
}

/// Add a top-level `install_origin` field to the JSON payload on Windows.
/// On other platforms this is a no-op — the field is Windows-only because
/// install-origin only meaningfully varies on Windows (where users have a
/// choice of MSI vs EXE installer, perMachine vs perUser scope).
#[cfg(windows)]
fn inject_install_origin(payload: &mut serde_json::Value) {
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "install_origin".to_string(),
            serde_json::Value::String(detect_install_origin().json_id().to_string()),
        );
    }
}

#[cfg(not(windows))]
fn inject_install_origin(_payload: &mut serde_json::Value) {
    // No-op on non-Windows; the field would always be the same value.
}

fn inject_update_context(
    payload: &mut serde_json::Value,
    channel: InstallChannel,
    requires_user_action: bool,
) {
    inject_install_origin(payload);
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "install_channel".to_string(),
            serde_json::Value::String(channel.json_id().to_string()),
        );
        obj.insert(
            "recovery_url".to_string(),
            serde_json::Value::String(RELEASES_PAGE.to_string()),
        );
        obj.insert(
            "requires_user_action".to_string(),
            serde_json::Value::Bool(requires_user_action),
        );
    }
}

// ── Version check ──────────────────────────────────────────────────

/// Turn a `ureq` error from the releases-API request into an actionable
/// message. The most common intermittent failure is GitHub's unauthenticated
/// rate limit (60 requests/hour per IP) — worth naming explicitly so a user
/// who "ran update and it didn't work" knows to just wait.
fn classify_fetch_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, ref resp) => {
            http_status_message(code, resp.header("x-ratelimit-remaining"))
        }
        ureq::Error::Transport(t) => format!("Network error reaching GitHub: {}", t),
    }
}

/// User-facing message for an HTTP error from the releases API. Pure +
/// testable (the live `ureq::Error` matching lives in `classify_fetch_error`).
fn http_status_message(code: u16, ratelimit_remaining: Option<&str>) -> String {
    if code == 403 && ratelimit_remaining == Some("0") {
        "GitHub API rate limit exceeded (unauthenticated requests are capped at 60/hour per IP). Wait for the limit to reset and try again, or update manually.".to_string()
    } else {
        format!(
            "GitHub API returned HTTP {} when checking for updates",
            code
        )
    }
}

/// Fetch the latest version tag from GitHub releases API.
fn fetch_latest_version() -> Result<String, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .build();

    let mut request = agent
        .get(RELEASES_URL)
        .set("User-Agent", &format!("tr300/{}", VERSION))
        .set("Accept", "application/vnd.github+json");
    if let Some(token) = github_api_token() {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let resp = request.call().map_err(classify_fetch_error)?;

    let body: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let tag = body["tag_name"]
        .as_str()
        .ok_or("Missing tag_name in response")?;

    // Strip leading 'v' if present, then reject malformed release tags rather
    // than letting a lossy numeric parser silently reinterpret them.
    let version = tag.strip_prefix('v').unwrap_or(tag);
    if parse_numeric_version(version).is_none() {
        return Err(format!(
            "Latest release has an invalid version tag: {tag:?}"
        ));
    }
    Ok(version.to_string())
}

/// Reuse a caller-provided GitHub token when one is already available (for
/// example in hosted validation). The value is never printed or persisted.
/// `GITHUB_TOKEN` is canonical; `GH_TOKEN` keeps GitHub CLI environments
/// convenient without changing update behavior for ordinary users.
fn github_api_token() -> Option<String> {
    ["GITHUB_TOKEN", "GH_TOKEN"].into_iter().find_map(|name| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

/// Strip any prerelease (`-rc.1`) or build-metadata (`+nightly.42`)
/// suffix from a semver string, returning just the `MAJOR.MINOR.PATCH`
/// portion.
///
/// The hand-rolled `is_newer` was previously silently dropping
/// non-numeric segments inside `filter_map`, which made
/// `"3.15.2-rc.1".split('.')` parse to `[3, 15, 1]` (the `2-rc` segment
/// failed to parse and the trailing `1` survived) — identical to
/// `"3.15.1"`. Users on a prerelease tag could end up stuck because
/// `is_newer` thought they were already on the latest. Truncating at
/// the first non-`[0-9.]` character is the simplest robust fix.
fn strip_prerelease_metadata(v: &str) -> &str {
    match v.find(|c: char| !c.is_ascii_digit() && c != '.') {
        Some(idx) => &v[..idx],
        None => v,
    }
}

/// Compare semver versions. Returns true if `latest` is newer than `current`.
///
/// Handles prerelease tags per the semver spec's general intent: a
/// prerelease of an upcoming version is considered NEWER than the
/// previous stable patch (`3.15.2-rc.1` > `3.15.1`), and a stable
/// release IS newer than any prerelease of the same triple
/// (`3.15.2` > `3.15.2-rc.1`). Two prereleases of the same triple are
/// treated as equal — we don't promote within a prerelease line because
/// GitHub's `/releases/latest` endpoint already filters prereleases
/// out, so the case is theoretical.
fn is_newer(current: &str, latest: &str) -> bool {
    let current_stripped = strip_prerelease_metadata(current);
    let latest_stripped = strip_prerelease_metadata(latest);

    let (Some(c), Some(l)) = (
        parse_numeric_version(current_stripped),
        parse_numeric_version(latest_stripped),
    ) else {
        return false;
    };

    // Pad shorter vec with zeros
    let len = c.len().max(l.len());
    for i in 0..len {
        let cv = c.get(i).copied().unwrap_or(0);
        let lv = l.get(i).copied().unwrap_or(0);
        if lv > cv {
            return true;
        }
        if lv < cv {
            return false;
        }
    }

    // Numeric parts equal. If the current binary is on a prerelease
    // of the same triple (e.g. `3.15.2-rc.1`) and the latest is the
    // stable release (`3.15.2`), the stable IS newer per semver
    // ordering. Inverse case (current stable, latest prerelease)
    // shouldn't happen via GitHub's `latest` endpoint.
    let current_has_suffix = current.len() != current_stripped.len();
    let latest_has_suffix = latest.len() != latest_stripped.len();
    current_has_suffix && !latest_has_suffix
}

fn parse_numeric_version(version: &str) -> Option<Vec<u64>> {
    let parts: Vec<u64> = version
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    (!parts.is_empty()).then_some(parts)
}

// ── Strategy ordering ───────────────────────────────────────────────

fn tool_exists(tool: &str) -> bool {
    let command = if matches!(tool, "cargo" | "rustup") {
        Some(Command::new(tool))
    } else {
        crate::trusted_process::system_command(tool).ok()
    };
    let Some(mut command) = command else {
        return false;
    };
    command.arg("--version");
    crate::collectors::command::run_prepared_output(
        command,
        crate::collectors::command::CommandTimeout::Slow,
    )
    .is_some_and(|output| output.status.success())
}

fn build_strategy_list(channel: InstallChannel) -> Vec<UpdateStrategy> {
    match channel {
        InstallChannel::MsiGlobal => vec![UpdateStrategy::MsiGlobal],
        InstallChannel::MsiCorporate => vec![UpdateStrategy::MsiCorporate],
        InstallChannel::ExeGlobal => vec![UpdateStrategy::ExeGlobal],
        InstallChannel::ExeCorporate => vec![UpdateStrategy::ExeCorporate],
        InstallChannel::Cargo => vec![UpdateStrategy::Cargo],
        InstallChannel::PowerShellInstaller => vec![UpdateStrategy::InstallerPowerShell],
        InstallChannel::ShellInstaller => {
            vec![UpdateStrategy::InstallerCurl, UpdateStrategy::InstallerWget]
        }
        InstallChannel::MacPkg => vec![UpdateStrategy::MacPkg],
        InstallChannel::Unknown => Vec::new(),
    }
}

// ── Platform-specific update execution ─────────────────────────────

/// Run `rustup update stable` if rustup is on PATH. Best-effort: any failure is
/// non-fatal (we let the subsequent `cargo install` surface the real error).
/// This keeps the user's toolchain in lock-step with whatever Rust version
/// tr300's MSRV (Cargo.toml `rust-version`) currently requires.
fn rustup_update_stable_best_effort() {
    if !tool_exists("rustup") {
        return;
    }
    eprintln!("Updating Rust toolchain (rustup update stable)…");
    let mut command = Command::new("rustup");
    command.args(["update", "stable"]);
    suppress_stdout_for_json(&mut command);
    let _ = command.status();
}

fn execute_update(
    latest: &str,
    strategies: &[UpdateStrategy],
) -> Result<UpdateStrategy, UpdateFailure> {
    execute_update_with(latest, strategies, try_strategy)
}

fn execute_update_with<F>(
    latest: &str,
    strategies: &[UpdateStrategy],
    mut attempt: F,
) -> Result<UpdateStrategy, UpdateFailure>
where
    F: FnMut(UpdateStrategy, &str) -> Result<(), StrategyError>,
{
    let mut attempts = Vec::new();
    for &strategy in strategies {
        match attempt(strategy, latest) {
            Ok(()) => return Ok(strategy),
            Err(StrategyError::Preflight(message)) => {
                eprintln!("  · skipped {}: {}", strategy.label(), message);
                attempts.push(AttemptRecord {
                    strategy,
                    kind: AttemptKind::Skipped,
                    message,
                });
            }
            Err(StrategyError::Runtime(message)) => {
                eprintln!("  · {} failed: {}", strategy.label(), message);
                attempts.push(AttemptRecord {
                    strategy,
                    kind: AttemptKind::Failed,
                    message,
                });
            }
            Err(StrategyError::PolicyBlocked(message)) => {
                eprintln!("  · {} blocked: {}", strategy.label(), message);
                attempts.push(AttemptRecord {
                    strategy,
                    kind: AttemptKind::Blocked,
                    message,
                });
                // A policy/antivirus block is a machine-level signal. Trying
                // another downloader or replacement method can repeat the
                // freeze and does not make an unsafe direct overwrite sound.
                break;
            }
        }
    }
    Err(UpdateFailure { attempts })
}

fn try_strategy(strategy: UpdateStrategy, latest: &str) -> Result<(), StrategyError> {
    #[cfg(windows)]
    if matches!(
        strategy,
        UpdateStrategy::MsiGlobal | UpdateStrategy::ExeGlobal
    ) {
        return with_elevated_windows_live_image_handoff(strategy, latest);
    }

    #[cfg(windows)]
    if matches!(
        strategy,
        UpdateStrategy::Cargo | UpdateStrategy::MsiCorporate | UpdateStrategy::ExeCorporate
    ) {
        return with_windows_live_image_handoff(|| try_strategy_inner(strategy, latest));
    }

    try_strategy_inner(strategy, latest)
}

fn try_strategy_inner(strategy: UpdateStrategy, latest: &str) -> Result<(), StrategyError> {
    match strategy {
        UpdateStrategy::Cargo => {
            rustup_update_stable_best_effort();
            run_command_status(
                "cargo",
                &[
                    "install",
                    CRATE_NAME,
                    "--version",
                    latest,
                    "--force",
                    "--locked",
                ],
            )?;
            // Cargo exit 0 doesn't guarantee the running binary changed (for
            // example another tr300 may be earlier on PATH). Verify and fail
            // this channel on mismatch; never switch to a prebuilt installer.
            verify_cargo_post_install(latest)
        }
        UpdateStrategy::InstallerCurl => {
            try_installer_curl(latest)?;
            verify_installer_post_install(latest, "shell installer")
        }
        UpdateStrategy::InstallerWget => {
            try_installer_wget(latest)?;
            verify_installer_post_install(latest, "shell installer")
        }
        UpdateStrategy::InstallerPowerShell => try_installer_powershell(latest),
        UpdateStrategy::MsiGlobal => try_msi_install(
            &release_asset_url(latest, native_asset(MSI_GLOBAL_ASSET)),
            latest,
        ),
        UpdateStrategy::MsiCorporate => try_msi_install(
            &release_asset_url(latest, native_asset(MSI_CORPORATE_ASSET)),
            latest,
        ),
        UpdateStrategy::ExeGlobal => try_exe_install(
            &release_asset_url(latest, native_asset(EXE_GLOBAL_ASSET)),
            latest,
        ),
        UpdateStrategy::ExeCorporate => try_exe_install(
            &release_asset_url(latest, native_asset(EXE_CORPORATE_ASSET)),
            latest,
        ),
        UpdateStrategy::MacPkg => try_macos_pkg_install(latest),
    }
}

/// Windows keeps a running executable image open. Cargo and user-scoped
/// installers therefore cannot replace `tr300.exe` while this process waits
/// for them. Rename the live image to a private sibling first (Windows permits
/// renaming an executing image), run and verify the same-channel strategy at
/// the original path, then let the newly installed binary delete the backup
/// after this process exits. A failed strategy restores the old image before
/// its error is reported.
#[cfg(windows)]
fn with_windows_live_image_handoff<F>(attempt: F) -> Result<(), StrategyError>
where
    F: FnOnce() -> Result<(), StrategyError>,
{
    let handoff = WindowsLiveImageHandoff::begin()?;
    handoff.finish(attempt())
}

/// A Global MSI/EXE lives under Program Files, so the ordinary updater cannot
/// rename its own locked image before replacement. Resolve the exact release
/// and channel in the unelevated parent, then request one UAC elevation for a
/// tightly-scoped worker. The parent remains alive to emit the single JSON
/// result; the worker performs the same rename/install/verify/rollback
/// transaction with an elevated token and never changes installer channels.
#[cfg(windows)]
fn with_elevated_windows_live_image_handoff(
    strategy: UpdateStrategy,
    latest: &str,
) -> Result<(), StrategyError> {
    let handoff = WindowsLiveImageHandoff::plan()?;
    let exit_code = launch_elevated_windows_update_worker(strategy, latest, &handoff.backup)?;
    match exit_code {
        0 => verify_post_install(latest).map_err(StrategyError::Runtime),
        3 => Err(StrategyError::PolicyBlocked(format!(
            "the elevated {} update worker was blocked by Windows or endpoint policy. Its safe transaction attempts to retain or restore the old executable; verify `tr300 --version` before retrying",
            strategy.label()
        ))),
        code => Err(StrategyError::Runtime(format!(
            "the elevated {} update worker exited with code {code}, so the transaction was not accepted as successful. It attempts to retain or restore the old executable; verify `tr300 --version` and use the matching tagged installer if the failure persists",
            strategy.label()
        ))),
    }
}

/// Hidden elevated-worker entry point. Only the two Global strategies are
/// accepted; the version must be a plain numeric release, the current product
/// registration must prove the same channel, and the backup must be a strict
/// private sibling of the running Program Files image.
#[cfg(windows)]
pub fn run_windows_update_worker(strategy_id: &str, latest: &str, backup: &std::path::Path) -> i32 {
    JSON_UPDATE_MODE.store(true, Ordering::Relaxed);
    let Some(strategy) = UpdateStrategy::from_global_worker_id(strategy_id) else {
        return 2;
    };
    if !is_worker_release_version(latest) {
        return 2;
    }
    let expected_origin = match strategy {
        UpdateStrategy::MsiGlobal => InstallOrigin::MsiGlobal,
        UpdateStrategy::ExeGlobal => InstallOrigin::ExeGlobal,
        _ => return 2,
    };
    if detect_install_origin() != expected_origin {
        eprintln!(
            "  · elevated update worker refused a channel or registration mismatch; the installation was not changed"
        );
        return 2;
    }

    let handoff = match WindowsLiveImageHandoff::begin_with_backup(backup) {
        Ok(handoff) => handoff,
        Err(error) => {
            eprintln!(
                "  · elevated update worker could not start safe handoff: {}",
                error.message()
            );
            return strategy_error_exit_code(&error);
        }
    };
    match handoff.finish(try_strategy_inner(strategy, latest)) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("  · elevated update worker failed: {}", error.message());
            strategy_error_exit_code(&error)
        }
    }
}

#[cfg(not(windows))]
pub fn run_windows_update_worker(
    _strategy_id: &str,
    _latest: &str,
    _backup: &std::path::Path,
) -> i32 {
    2
}

#[cfg(windows)]
fn strategy_error_exit_code(error: &StrategyError) -> i32 {
    if matches!(error, StrategyError::PolicyBlocked(_)) {
        3
    } else {
        2
    }
}

#[cfg(any(windows, test))]
fn is_worker_release_version(version: &str) -> bool {
    version.len() <= 64
        && version.split('.').count() == 3
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Select the trusted executable's own absolute directory for the UAC worker.
/// `ShellExecuteExW` otherwise inherits the caller's current directory into
/// the elevated process.
#[cfg(any(windows, test))]
fn windows_elevated_worker_directory(
    current_exe: &std::path::Path,
) -> Result<&std::path::Path, StrategyError> {
    let is_product = current_exe
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("tr300.exe"));
    current_exe
        .parent()
        .filter(|directory| current_exe.is_absolute() && directory.is_absolute() && is_product)
        .ok_or_else(|| {
            StrategyError::Preflight(
                "refused an elevated worker executable without its trusted absolute product directory"
                    .to_string(),
            )
        })
}

#[cfg(windows)]
fn launch_elevated_windows_update_worker(
    strategy: UpdateStrategy,
    latest: &str,
    backup: &std::path::Path,
) -> Result<u32, StrategyError> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::processthreadsapi::GetExitCodeProcess;
    use winapi::um::shellapi::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    use winapi::um::synchapi::WaitForSingleObject;
    use winapi::um::winbase::{INFINITE, WAIT_OBJECT_0};
    use winapi::um::winuser::SW_HIDE;

    if !matches!(
        strategy,
        UpdateStrategy::MsiGlobal | UpdateStrategy::ExeGlobal
    ) || !is_worker_release_version(latest)
    {
        return Err(StrategyError::Preflight(
            "refused an invalid elevated Global update request".to_string(),
        ));
    }
    let current = std::env::current_exe().map_err(|error| {
        StrategyError::Preflight(format!(
            "could not resolve the Global executable before requesting UAC: {error}"
        ))
    })?;
    validate_windows_update_backup(&current, backup)?;
    let worker_directory = windows_elevated_worker_directory(&current)?;

    let backup_text = backup.to_str().ok_or_else(|| {
        StrategyError::Preflight(
            "the Global update path cannot be represented safely in the worker command line"
                .to_string(),
        )
    })?;
    let parameters = format!(
        "update-worker --update-strategy {} --update-version {} --update-backup {}",
        strategy.json_id(),
        latest,
        windows_quote_command_arg(backup_text)
    );
    let verb: Vec<u16> = std::ffi::OsStr::new("runas")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let file: Vec<u16> = current.as_os_str().encode_wide().chain(Some(0)).collect();
    let parameters: Vec<u16> = std::ffi::OsStr::new(&parameters)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let worker_directory: Vec<u16> = worker_directory
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    info.hwnd = null_mut();
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.lpDirectory = worker_directory.as_ptr();
    info.nShow = SW_HIDE;

    let launched = unsafe { ShellExecuteExW(&mut info) };
    if launched == 0 {
        let code = unsafe { GetLastError() };
        let error = std::io::Error::from_raw_os_error(code as i32);
        let message = if code == 1223 {
            "UAC was cancelled; the Global installation was not changed".to_string()
        } else {
            format!(
                "could not start the elevated same-channel update worker (Windows error {code}: {error}); the Global installation was not changed"
            )
        };
        return if likely_endpoint_policy_error(&error) {
            Err(StrategyError::PolicyBlocked(message))
        } else {
            Err(StrategyError::Runtime(message))
        };
    }
    if info.hProcess.is_null() {
        return Err(StrategyError::Runtime(
            "Windows started the elevation request without returning a worker process handle; the update could not be verified".to_string(),
        ));
    }

    let wait = unsafe { WaitForSingleObject(info.hProcess, INFINITE) };
    if wait != WAIT_OBJECT_0 {
        unsafe { CloseHandle(info.hProcess) };
        return Err(StrategyError::Runtime(format!(
            "waiting for the elevated update worker failed (wait result {wait}); verify the retained installation before retrying"
        )));
    }
    let mut exit_code = 0u32;
    let got_exit = unsafe { GetExitCodeProcess(info.hProcess, &mut exit_code) };
    unsafe { CloseHandle(info.hProcess) };
    if got_exit == 0 {
        return Err(StrategyError::Runtime(
            "the elevated update worker finished but Windows did not return its exit code; the update could not be verified".to_string(),
        ));
    }
    Ok(exit_code)
}

#[cfg(any(windows, test))]
fn windows_quote_command_arg(value: &str) -> String {
    if !value.is_empty() && !value.chars().any(|ch| ch.is_whitespace() || ch == '"') {
        return value.to_string();
    }

    let mut quoted = String::from("\"");
    let mut backslashes = 0usize;
    for ch in value.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
            quoted.push('"');
            backslashes = 0;
        } else {
            quoted.push_str(&"\\".repeat(backslashes));
            backslashes = 0;
            quoted.push(ch);
        }
    }
    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(windows)]
fn validate_windows_update_backup(
    original: &std::path::Path,
    backup: &std::path::Path,
) -> Result<(), StrategyError> {
    let original_is_product = original
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("tr300.exe"));
    let same_parent =
        original
            .parent()
            .zip(backup.parent())
            .is_some_and(|(original_parent, backup_parent)| {
                original_parent
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&backup_parent.to_string_lossy())
            });
    let valid_name = backup
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_windows_update_backup_name);
    if !original.is_absolute()
        || !backup.is_absolute()
        || !original_is_product
        || !same_parent
        || !valid_name
        || std::fs::symlink_metadata(backup).is_ok()
    {
        return Err(StrategyError::Preflight(
            "refused an invalid or pre-existing Windows update backup path".to_string(),
        ));
    }
    Ok(())
}

// Prior update backups may be the only surviving bytes after incomplete
// rollback. Never sweep them based on age, PID, lock state, or paired-file
// presence. Only a verified successful transaction schedules its own cleanup.
#[cfg(windows)]
struct WindowsLiveImageHandoff {
    original: std::path::PathBuf,
    backup: std::path::PathBuf,
    report: Option<(std::path::PathBuf, std::path::PathBuf)>,
}

#[cfg(windows)]
impl WindowsLiveImageHandoff {
    fn plan() -> Result<Self, StrategyError> {
        let original = std::env::current_exe().map_err(|error| {
            StrategyError::Preflight(format!(
                "could not resolve the running executable for safe handoff: {error}"
            ))
        })?;
        let parent = original.parent().ok_or_else(|| {
            StrategyError::Preflight(
                "running executable has no parent directory for safe handoff".to_string(),
            )
        })?;
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let backup = parent.join(format!(
            ".tr300-update-backup-{}-{nonce}.exe",
            std::process::id()
        ));
        validate_windows_update_backup(&original, &backup)?;
        let report = Self::plan_report(&original, &backup)?;
        Ok(Self {
            original,
            backup,
            report,
        })
    }

    fn begin() -> Result<Self, StrategyError> {
        Self::plan()?.rename_live_image()
    }

    fn update_managed(
        self,
        receipt_path: &std::path::Path,
        install_and_verify: impl FnOnce(&str) -> Result<(), StrategyError>,
    ) -> Result<(), StrategyError> {
        // Both paths still exist here. Once the pair has been staged, asking
        // Windows to canonicalize the original executable can no longer bind
        // it to the installation named in the receipt.
        let receipt = std::fs::read(receipt_path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok());
        let prefix = receipt
            .as_ref()
            .and_then(crate::migrate::managed_receipt_prefix)
            .filter(|value| {
                let root = std::path::Path::new(value);
                root.is_absolute()
                    && self.original.is_file()
                    && crate::migrate::same_path(&root.join(r"bin\tr300.exe"), &self.original)
            })
            .ok_or_else(|| {
                StrategyError::Preflight("matching cargo-dist receipt is unavailable".into())
            })?;
        let staged = self.rename_live_image()?;
        staged.finish(install_and_verify(prefix))
    }

    fn begin_with_backup(backup: &std::path::Path) -> Result<Self, StrategyError> {
        let original = std::env::current_exe().map_err(|error| {
            StrategyError::Preflight(format!(
                "could not resolve the elevated worker executable: {error}"
            ))
        })?;
        validate_windows_update_backup(&original, backup)?;
        let report = Self::plan_report(&original, backup)?;
        Self {
            original,
            backup: backup.to_path_buf(),
            report,
        }
        .rename_live_image()
    }

    fn plan_report(
        original: &std::path::Path,
        backup: &std::path::Path,
    ) -> Result<Option<(std::path::PathBuf, std::path::PathBuf)>, StrategyError> {
        let report = crate::migrate::owned_report_sibling(original)
            .map_err(|error| StrategyError::Preflight(error.to_string()))?;
        let Some(report) = report else {
            return Ok(None);
        };
        let name = backup
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| StrategyError::Preflight("invalid update backup name".to_string()))?;
        let report_backup = backup.with_file_name(name.replacen(
            ".tr300-update-backup-",
            ".tr300-report-update-backup-",
            1,
        ));
        if std::fs::symlink_metadata(&report_backup).is_ok() {
            return Err(StrategyError::Preflight(
                "report update backup already exists".to_string(),
            ));
        }
        Ok(Some((report, report_backup)))
    }

    fn rename_live_image(self) -> Result<Self, StrategyError> {
        std::fs::rename(&self.original, &self.backup).map_err(|error| {
            let message = format!(
                "could not rename the running executable from {} to {} before the same-channel update: {error}. The old installation was left unchanged",
                self.original.display(),
                self.backup.display()
            );
            if likely_endpoint_policy_error(&error) {
                StrategyError::PolicyBlocked(message)
            } else {
                StrategyError::Runtime(message)
            }
        })?;
        if let Some((report, backup)) = &self.report {
            if let Err(error) = std::fs::rename(report, backup) {
                let restoration = std::fs::rename(&self.backup, &self.original);
                return Err(StrategyError::Runtime(format!(
                    "could not stage the report companion before updating: {error}; restoring tr300: {restoration:?}"
                )));
            }
        }
        Ok(self)
    }

    fn finish(self, result: Result<(), StrategyError>) -> Result<(), StrategyError> {
        match result {
            Ok(()) => {
                self.spawn_cleanup().map_err(|error| {
                    StrategyError::Runtime(format!(
                        "the update installed and verified the new binary, but could not start safe cleanup for {}: {error}",
                        self.backup.display()
                    ))
                })?;
                Ok(())
            }
            Err(error) => match self.rollback() {
                Ok(()) => Err(error.append("the renamed old executable was restored")),
                Err(rollback) => Err(error.append(format!(
                    "automatic rollback was incomplete: {rollback}; verify the installation before retrying. Any unrestored old executable is retained at {}",
                    self.backup.display()
                ))),
            },
        }
    }

    fn rollback(&self) -> std::io::Result<()> {
        let restore = |original: &std::path::Path, backup: &std::path::Path| {
            match std::fs::remove_file(original) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            std::fs::rename(backup, original)
        };
        // Attempt both restores even when one encounters a locked replacement.
        // Unrestored backup bytes remain for explicit recovery; later updates
        // never sweep another transaction's backups.
        let report_result = self
            .report
            .as_ref()
            .map(|(original, backup)| restore(original, backup))
            .unwrap_or_else(|| {
                let report = self.original.with_file_name("report.exe");
                match std::fs::symlink_metadata(&report) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(error),
                    Ok(_) => Err(std::io::Error::other(format!(
                        "report was absent before the update, but {} now exists; preserved the unproven new file. Rollback is incomplete; resolve this companion before retrying",
                        report.display()
                    ))),
                }
            });
        let tr300_result = restore(&self.original, &self.backup);
        match (tr300_result, report_result) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
            (Err(first), Err(second)) => Err(std::io::Error::other(format!("{first}; {second}"))),
        }
    }

    fn spawn_cleanup(&self) -> std::io::Result<()> {
        use std::os::windows::process::CommandExt;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        for backup in
            std::iter::once(&self.backup).chain(self.report.as_ref().map(|(_, backup)| backup))
        {
            Command::new(&self.original)
                .arg("update-cleanup")
                .arg("--update-backup")
                .arg(backup)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()?;
        }
        Ok(())
    }
}

/// Internal cleanup action used only by `WindowsLiveImageHandoff`. The newly
/// installed executable is in the same directory as the backup and polls until
/// the old updater releases its image handle. Strict sibling/name validation
/// prevents the hidden action from becoming an arbitrary-file deletion API.
#[cfg(windows)]
pub fn cleanup_windows_update_backup(backup: &std::path::Path) -> i32 {
    let Ok(current) = std::env::current_exe() else {
        return 2;
    };
    let same_parent =
        current
            .parent()
            .zip(backup.parent())
            .is_some_and(|(current_parent, backup_parent)| {
                current_parent
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&backup_parent.to_string_lossy())
            });
    let valid_name = backup
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_windows_any_update_backup_name);
    let current_is_product = current
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("tr300.exe"));
    if !backup.is_absolute() || !same_parent || !valid_name || !current_is_product {
        return 2;
    }

    for _ in 0..600 {
        match std::fs::remove_file(backup) {
            Ok(()) => return 0,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return 0,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
    2
}

#[cfg(any(windows, test))]
fn is_windows_any_update_backup_name(name: &str) -> bool {
    is_windows_update_backup_name(name)
        || name
            .strip_prefix(".tr300-report-update-backup-")
            .is_some_and(|suffix| {
                is_windows_update_backup_name(&format!(".tr300-update-backup-{suffix}"))
            })
}

#[cfg(any(windows, test))]
fn is_windows_update_backup_name(name: &str) -> bool {
    let Some(body) = name
        .strip_prefix(".tr300-update-backup-")
        .and_then(|name| name.strip_suffix(".exe"))
    else {
        return false;
    };
    let Some((pid, nonce)) = body.split_once('-') else {
        return false;
    };
    !pid.is_empty()
        && !nonce.is_empty()
        && pid.bytes().all(|byte| byte.is_ascii_digit())
        && nonce.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(not(windows))]
pub fn cleanup_windows_update_backup(_backup: &std::path::Path) -> i32 {
    2
}

fn recovery_asset_for_channel(channel: InstallChannel) -> Option<&'static str> {
    match channel {
        InstallChannel::MsiGlobal => Some(MSI_GLOBAL_ASSET),
        InstallChannel::MsiCorporate => Some(MSI_CORPORATE_ASSET),
        InstallChannel::ExeGlobal => Some(EXE_GLOBAL_ASSET),
        InstallChannel::ExeCorporate => Some(EXE_CORPORATE_ASSET),
        InstallChannel::PowerShellInstaller => Some(PS_INSTALLER_ASSET),
        InstallChannel::ShellInstaller => Some(SHELL_INSTALLER_ASSET),
        InstallChannel::MacPkg => Some(MAC_PKG_ASSET),
        InstallChannel::Cargo | InstallChannel::Unknown => None,
    }
    .map(native_asset)
}

fn arm64_windows_host() -> bool {
    #[cfg(windows)]
    {
        crate::collectors::platform::windows::machine_types()
            .is_some_and(|(_, native)| native == 0xaa64)
            || cfg!(target_arch = "aarch64")
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn native_asset(x64: &'static str) -> &'static str {
    windows_asset_for_host(x64, arm64_windows_host())
}

fn windows_asset_for_host(x64: &'static str, arm64: bool) -> &'static str {
    if !arm64 {
        return x64;
    }
    match x64 {
        MSI_GLOBAL_ASSET => ARM_MSI_GLOBAL_ASSET,
        MSI_CORPORATE_ASSET => ARM_MSI_CORPORATE_ASSET,
        EXE_GLOBAL_ASSET => ARM_EXE_GLOBAL_ASSET,
        EXE_CORPORATE_ASSET => ARM_EXE_CORPORATE_ASSET,
        other => other,
    }
}

fn update_needed(current: &str, latest: &str, channel: InstallChannel) -> bool {
    let emulated_x64 = cfg!(all(windows, target_arch = "x86_64")) && arm64_windows_host();
    update_needed_for_host(current, latest, channel, emulated_x64)
}

fn update_needed_for_host(
    current: &str,
    latest: &str,
    channel: InstallChannel,
    emulated_x64: bool,
) -> bool {
    is_newer(current, latest)
        || (current == latest
            && emulated_x64
            && matches!(
                channel,
                InstallChannel::PowerShellInstaller
                    | InstallChannel::MsiGlobal
                    | InstallChannel::MsiCorporate
                    | InstallChannel::ExeGlobal
                    | InstallChannel::ExeCorporate
            ))
}

fn run_command_status(launcher: &str, args: &[&str]) -> Result<(), StrategyError> {
    run_command_status_inner(launcher, args, None)
}

#[cfg(not(windows))]
fn run_command_status_with_env(
    launcher: &str,
    args: &[&str],
    env_name: &str,
    env_value: &str,
) -> Result<(), StrategyError> {
    run_command_status_inner(launcher, args, Some((env_name, env_value)))
}

fn run_command_status_inner(
    launcher: &str,
    args: &[&str],
    extra_env: Option<(&str, &str)>,
) -> Result<(), StrategyError> {
    // Cargo is the explicitly selected user toolchain. OS installer helpers
    // instead come from the protected system locations and environment.
    let mut command = if launcher == "cargo" {
        Command::new(launcher)
    } else {
        crate::trusted_process::system_command(launcher).map_err(|error| {
            StrategyError::Preflight(format!("trusted {launcher} is unavailable: {error}"))
        })?
    };
    command.args(args);
    if let Some((name, value)) = extra_env {
        command.env(name, value);
    }
    run_prepared_command_status(&mut command, launcher)
}

fn run_prepared_command_status(command: &mut Command, launcher: &str) -> Result<(), StrategyError> {
    suppress_stdout_for_json(command);
    match command.status() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(StrategyError::Preflight(
            format!("{} not on PATH", launcher),
        )),
        Err(e) if likely_endpoint_policy_error(&e) => Err(StrategyError::PolicyBlocked(format!(
            "endpoint security or execution policy blocked `{}`: {}. TR-300 stopped without trying another updater; the update was not reported as successful",
            launcher, e
        ))),
        Err(e) => Err(StrategyError::Preflight(format!("Failed to spawn {}: {}", launcher, e))),
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(StrategyError::Runtime(format!(
            "{} exited with code {}",
            launcher,
            status.code().unwrap_or(-1)
        ))),
    }
}

fn likely_endpoint_policy_error(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::PermissionDenied
            | std::io::ErrorKind::WouldBlock
            | std::io::ErrorKind::NotFound
    ) || matches!(
        error.raw_os_error(),
        // Windows: access denied, sharing/lock violation, virus detected or
        // removed, operation aborted, and operation cancelled by policy/UAC.
        Some(5 | 32 | 33 | 225 | 226 | 995 | 1223)
    )
}

#[cfg(any(windows, target_os = "macos"))]
fn prelaunch_installer_io_error(
    operation: &str,
    path: &std::path::Path,
    official_url: &str,
    error: std::io::Error,
) -> StrategyError {
    let detail = format!(
        "{} at {} failed: {}. The installer was not launched and the existing TR-300 installation was left in place",
        operation,
        path.display(),
        error
    );
    if likely_endpoint_policy_error(&error) {
        StrategyError::PolicyBlocked(format!(
            "{}. Endpoint security or filesystem policy may be responsible. Ask IT to allow the official asset or install it manually: {}",
            detail, official_url
        ))
    } else {
        StrategyError::Runtime(detail)
    }
}

#[cfg(unix)]
fn try_installer_curl(latest: &str) -> Result<(), StrategyError> {
    if !tool_exists("curl") {
        return Err(StrategyError::Preflight("curl not on PATH".into()));
    }
    if !tool_exists("bash") {
        return Err(StrategyError::Preflight("bash not on PATH".into()));
    }
    let script = format!(
        "set -euo pipefail; curl -q --proto '=https' --tlsv1.2 -fLsS {} | sh",
        release_asset_url(latest, SHELL_INSTALLER_ASSET)
    );
    let prefix = cargo_dist_install_prefix().ok_or_else(|| {
        StrategyError::Preflight("matching cargo-dist receipt is unavailable".into())
    })?;
    run_command_status_with_env(
        "bash",
        &["-p", "-c", &script],
        "CARGO_DIST_FORCE_INSTALL_DIR",
        &prefix,
    )
}

#[cfg(not(unix))]
fn try_installer_curl(_latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "curl installer is Unix-only".into(),
    ))
}

#[cfg(unix)]
fn try_installer_wget(latest: &str) -> Result<(), StrategyError> {
    if !tool_exists("wget") {
        return Err(StrategyError::Preflight("wget not on PATH".into()));
    }
    if !tool_exists("bash") {
        return Err(StrategyError::Preflight("bash not on PATH".into()));
    }
    let script = format!(
        "set -euo pipefail; wget --no-config -qO- {} | sh",
        release_asset_url(latest, SHELL_INSTALLER_ASSET)
    );
    let prefix = cargo_dist_install_prefix().ok_or_else(|| {
        StrategyError::Preflight("matching cargo-dist receipt is unavailable".into())
    })?;
    run_command_status_with_env(
        "bash",
        &["-p", "-c", &script],
        "CARGO_DIST_FORCE_INSTALL_DIR",
        &prefix,
    )
}

#[cfg(not(unix))]
fn try_installer_wget(_latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "wget installer is Unix-only".into(),
    ))
}

#[cfg(windows)]
fn trusted_windows_powershell() -> Result<std::path::PathBuf, StrategyError> {
    let launcher = trusted_windows_system_directory()
        .map_err(|error| {
            StrategyError::Preflight(format!(
                "could not resolve the trusted Windows system directory: {error}"
            ))
        })?
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if !launcher.is_file() {
        return Err(StrategyError::Preflight(format!(
            "trusted Windows PowerShell launcher is unavailable at {}",
            launcher.display()
        )));
    }
    Ok(launcher)
}

#[cfg(any(windows, test))]
fn windows_powershell_install_command(
    launcher: &std::path::Path,
    script: &str,
    prefix: &str,
) -> std::io::Result<Command> {
    let working_directory = launcher
        .parent()
        .filter(|directory| launcher.is_absolute() && directory.is_absolute())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "trusted Windows PowerShell path has no absolute system directory",
            )
        })?;
    let mut command = Command::new(launcher);
    crate::trusted_process::configure_environment(&mut command)?;
    let script = format!("$env:PSModulePath=[IO.Path]::Combine($PSHOME,'Modules'); {script}");
    command
        .current_dir(working_directory)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        // The wrapper and cargo-dist both give TR300_INSTALL_DIR priority
        // over CARGO_DIST_FORCE_INSTALL_DIR. Use the verified installation.
        .env_remove("TR300_INSTALL_DIR")
        .env("CARGO_DIST_FORCE_INSTALL_DIR", prefix);
    Ok(command)
}

#[cfg(windows)]
fn try_installer_powershell(latest: &str) -> Result<(), StrategyError> {
    let script = format!(
        "$ErrorActionPreference='Stop'; irm {} | iex",
        release_asset_url(latest, PS_INSTALLER_ASSET)
    );
    let receipt = cargo_dist_receipt_path().ok_or_else(|| {
        StrategyError::Preflight("matching cargo-dist receipt is unavailable".into())
    })?;
    let launcher = trusted_windows_powershell()?;
    WindowsLiveImageHandoff::plan()?.update_managed(&receipt, |prefix| {
        let mut command =
            windows_powershell_install_command(&launcher, &script, prefix).map_err(|error| {
                StrategyError::Preflight(format!(
                    "could not prepare trusted Windows PowerShell: {error}"
                ))
            })?;
        run_prepared_command_status(&mut command, &launcher.to_string_lossy())?;
        verify_installer_post_install(latest, "PowerShell installer")
    })
}

#[cfg(not(windows))]
fn try_installer_powershell(_latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "PowerShell installer is Windows-only".into(),
    ))
}

// ── Windows MSI / EXE installer strategies (v3.15.0+) ──────────────

/// msiexec exit code returned when the install completed successfully
/// but a reboot is required to finalize a file replacement (Windows
/// Installer's Restart Manager couldn't replace a locked file in-place
/// and scheduled a `MoveFileEx`-style delete-on-reboot instead).
#[cfg(windows)]
const MSI_EXIT_REBOOT_REQUIRED: i32 = 3010;
#[cfg(windows)]
const MSI_EXIT_REBOOT_INITIATED: i32 = 1641;
/// Windows Installer policy explicitly forbids this installation.
#[cfg(windows)]
const MSI_EXIT_INSTALL_REJECTED_BY_POLICY: i32 = 1625;
#[cfg(any(windows, target_os = "macos"))]
const MAX_INSTALLER_BYTES: u64 = 256 * 1024 * 1024;
#[cfg(any(windows, target_os = "macos"))]
const MAX_SIDECAR_BYTES: u64 = 16 * 1024;

/// Download a file from `url` to `path` over HTTPS. Used by the MSI/EXE
/// strategies to fetch the matching installer into a private randomized
/// staging directory before launching it. TLS validation is enforced by
/// `ureq`; the caller then verifies the release sidecar to detect corruption
/// or an installer/sidecar mismatch. The sidecar is not an independent
/// signature and does not replace HTTPS origin authentication.
#[cfg(any(windows, target_os = "macos"))]
fn download_to_file(url: &str, path: &std::path::Path) -> Result<(), StrategyError> {
    use std::io::Read;

    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(120))
        .build();

    let resp = agent
        .get(url)
        .set("User-Agent", &format!("tr300/{}", VERSION))
        .call()
        .map_err(|e| StrategyError::Runtime(format!("Request failed: {}", e)))?;

    if resp
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length > MAX_INSTALLER_BYTES)
    {
        return Err(StrategyError::Runtime(format!(
            "Installer exceeds the {} MiB safety limit",
            MAX_INSTALLER_BYTES / 1024 / 1024
        )));
    }

    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            prelaunch_installer_io_error("creating the staged installer", path, url, error)
        })?;
    let reader = resp.into_reader();
    let mut reader = reader.take(MAX_INSTALLER_BYTES + 1);
    let write_result = std::io::copy(&mut reader, &mut file).and_then(|bytes| {
        if bytes > MAX_INSTALLER_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "installer exceeded the 256 MiB safety limit",
            ));
        }
        file.sync_all()
    });
    if let Err(error) = write_result {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(prelaunch_installer_io_error(
            "writing or syncing the staged installer",
            path,
            url,
            error,
        ));
    }
    Ok(())
}

/// Fetch the cargo-dist `.sha256` sidecar at `<url>.sha256` and return
/// the file contents.
///
/// Format: `<lowercase-64-char-hex>  *<filename>` per cargo-dist's
/// `dist-manifest.json` generation and the parallel implementation in
/// `.github/workflows/windows-installers.yml`. Tolerant of trailing
/// whitespace / missing asterisk via `parse_sha256_sidecar`.
#[cfg(any(windows, target_os = "macos"))]
fn fetch_sha256_sidecar(url: &str) -> Result<String, String> {
    use std::io::Read;

    let sidecar_url = format!("{}.sha256", url);
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(30))
        .build();
    let resp = agent
        .get(&sidecar_url)
        .set("User-Agent", &format!("tr300/{}", VERSION))
        .call()
        .map_err(|e| format!("Sidecar request failed ({}): {}", sidecar_url, e))?;
    let mut body = String::new();
    resp.into_reader()
        .take(MAX_SIDECAR_BYTES + 1)
        .read_to_string(&mut body)
        .map_err(|e| format!("Failed to read sidecar body: {}", e))?;
    if body.len() as u64 > MAX_SIDECAR_BYTES {
        return Err("SHA256 sidecar exceeded the 16 KiB safety limit".to_string());
    }
    Ok(body)
}

/// Extract the 64-char hex from a `.sha256` sidecar line. Returns
/// `None` when the first whitespace-separated token is not exactly
/// 64 hex characters.
#[cfg(any(windows, target_os = "macos", test))]
fn parse_sha256_sidecar(content: &str) -> Option<String> {
    content
        .split_whitespace()
        .next()
        .filter(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|s| s.to_lowercase())
}

/// Compute the SHA-256 of `path`, returning the lowercase hex.
#[cfg(test)]
fn compute_sha256(path: &std::path::Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

/// Fetch the `.sha256` sidecar, compute the SHA-256 of the downloaded
/// installer, refuse to proceed on mismatch.
///
/// Detects a corrupted download or a mismatch between the installer and its
/// published release sidecar. Because both files come from the same HTTPS
/// release origin, this is an integrity check rather than independent artifact
/// authentication; a future signed-release design would be a separate trust
/// layer.
#[cfg(any(windows, target_os = "macos"))]
fn verify_checksum(staged: &StagedInstaller, installer_url: &str) -> Result<(), StrategyError> {
    let installer_path = staged.path();
    eprintln!("  Verifying SHA256 checksum...");
    let sidecar_content = fetch_sha256_sidecar(installer_url).map_err(StrategyError::Runtime)?;
    let expected = parse_sha256_sidecar(&sidecar_content).ok_or_else(|| {
        StrategyError::Runtime(format!(
            "Malformed .sha256 sidecar from {}.sha256: {:?}",
            installer_url, sidecar_content
        ))
    })?;
    let actual = staged.seal_and_hash().map_err(|error| {
        prelaunch_installer_io_error(
            "reading the staged installer for checksum verification",
            installer_path,
            installer_url,
            error,
        )
    })?;
    checksum_verdict(&actual, &expected).map_err(StrategyError::Runtime)
}

/// Compare a computed SHA-256 against the expected sidecar hash, refusing on
/// mismatch. Separated from the network fetch + file read in `verify_checksum`
/// so the load-bearing refusal-on-mismatch is unit-testable on any target.
#[cfg(any(target_os = "windows", target_os = "macos", test))]
fn checksum_verdict(actual: &str, expected: &str) -> Result<(), String> {
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(format!(
            "SHA256 mismatch — refusing to run installer.\n         Expected: {}\n         Got:      {}\n         This indicates a corrupted or mismatched release asset.",
            expected, actual
        ))
    }
}

#[cfg(any(windows, target_os = "macos", test))]
fn finish_staged_attempt(
    staged: StagedInstaller,
    result: Result<(), StrategyError>,
) -> Result<(), StrategyError> {
    let staging_dir = staged
        .path()
        .parent()
        .unwrap_or_else(|| staged.path())
        .to_path_buf();
    match staged.close() {
        Ok(()) => result,
        Err(cleanup_error) => {
            let cleanup_note = format!(
                "staging cleanup at {} also failed: {}. Security software may still be holding the file; it is safe to remove that tr300-update directory after the scanner releases it",
                staging_dir.display(),
                cleanup_error
            );
            match result {
                // The installed version was already re-executed and verified.
                // A leftover temp directory must not turn a real update into a
                // false failure, but it should never be silent.
                Ok(()) => {
                    eprintln!("  · warning: {}", cleanup_note);
                    Ok(())
                }
                Err(StrategyError::Preflight(message)) => Err(StrategyError::Preflight(format!(
                    "{}; {}",
                    message, cleanup_note
                ))),
                Err(StrategyError::Runtime(message)) => Err(StrategyError::Runtime(format!(
                    "{}; {}",
                    message, cleanup_note
                ))),
                Err(StrategyError::PolicyBlocked(message)) => Err(StrategyError::PolicyBlocked(
                    format!("{}; {}", message, cleanup_note),
                )),
            }
        }
    }
}

/// Whether the freshly-installed `--version` string matches the expected
/// release tag. Both sides are stripped of any prerelease/build-metadata
/// suffix before comparison, and an empty `installed` never matches (covers
/// the `--version` parse failing). Pure + platform-independent.
fn post_install_version_ok(installed: &str, expected: &str) -> bool {
    let installed_stripped = strip_prerelease_metadata(installed);
    let expected_stripped = strip_prerelease_metadata(expected);
    !installed_stripped.is_empty() && installed_stripped == expected_stripped
}

/// Re-exec the running binary with `--version` and return the parsed version
/// (the last whitespace token of `tr300 X.Y.Z`). `None` if the spawn fails, the
/// process errors, or the output doesn't parse. Cross-platform — used by both
/// the Windows installer verify and the cargo-path verify.
fn reexec_installed_version() -> Option<String> {
    let exe = installed_tr300_path()?;
    let output = Command::new(&exe).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let v = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .last()
        .unwrap_or("")
        .trim()
        .to_string();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

fn installed_tr300_path() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    #[cfg(windows)]
    let exe = {
        let mut exe = exe;
        if exe
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_windows_update_backup_name)
        {
            exe.set_file_name("tr300.exe");
        }
        exe
    };
    Some(exe)
}

fn verify_report_post_install(expected: &str, label: &str) -> Result<(), StrategyError> {
    let tr300 = installed_tr300_path().ok_or_else(|| {
        StrategyError::Runtime(format!(
            "{label} reported success but the installed TR-300 path could not be resolved"
        ))
    })?;
    #[cfg(windows)]
    let report = tr300.with_file_name("report.exe");
    #[cfg(not(windows))]
    let report = tr300.with_file_name("report");

    let metadata = std::fs::symlink_metadata(&report).map_err(|error| {
        StrategyError::Runtime(format!(
            "{label} reported success but the packaged report command is missing at {}: {error}",
            report.display()
        ))
    })?;
    if !metadata.file_type().is_file() {
        return Err(StrategyError::Runtime(format!(
            "{label} reported success but the packaged report command is not a regular file: {}",
            report.display()
        )));
    }

    let output = Command::new(&report)
        .arg("--version")
        .output()
        .map_err(|error| {
            StrategyError::Runtime(format!(
                "{label} reported success but `{}` could not be run: {error}",
                report.display()
            ))
        })?;
    if !output.status.success() {
        return Err(StrategyError::Runtime(format!(
            "{label} reported success but `report --version` exited with {}",
            output.status
        )));
    }
    let version_output = String::from_utf8_lossy(&output.stdout);
    if !report_version_output_ok(&version_output, expected) {
        return Err(StrategyError::Runtime(format!(
            "{label} reported success but `report --version` did not identify the report companion at v{expected}"
        )));
    }

    // Verify the alias through read-only operations, never a nested update.
    let help_output = Command::new(&report)
        .arg("--help")
        .output()
        .map_err(|error| {
            StrategyError::Runtime(format!(
                "{label} reported success but the alias help could not be checked: {error}"
            ))
        })?;
    if !help_output.status.success()
        || !report_help_output_ok(&String::from_utf8_lossy(&help_output.stdout))
    {
        return Err(StrategyError::Runtime(
            "the packaged report command did not expose the complete TR-300 CLI".to_string(),
        ));
    }
    Ok(())
}

fn report_version_output_ok(output: &str, expected: &str) -> bool {
    let fields: Vec<_> = output.split_whitespace().collect();
    matches!(fields.as_slice(), ["tr300", version] if post_install_version_ok(version, expected))
}

fn report_help_output_ok(output: &str) -> bool {
    [
        "Usage: tr300",
        "[ACTION]",
        "--fast",
        "--json",
        "--report",
        "--install",
        "--update",
        "--uninstall",
    ]
    .iter()
    .all(|flag| output.contains(flag))
}

/// Confirm a pinned `cargo install tr300 --version ... --force --locked`
/// update actually landed.
///
/// Cargo can report success without replacing the running path when metadata
/// or PATH is inconsistent. Without this check, the updater would print
/// "Updated to vX" while `tr300 --version` is unchanged. Re-exec `--version`;
/// a mismatch fails this channel without falling into another one.
fn verify_cargo_post_install(expected: &str) -> Result<(), StrategyError> {
    match reexec_installed_version() {
        Some(installed) if post_install_version_ok(&installed, expected) => {
            verify_report_post_install(expected, "cargo install")
        }
        Some(installed) => Err(StrategyError::Runtime(format!(
            "cargo install reported success but `tr300 --version` still reports v{installed} (expected v{expected}). Another tr300 may be earlier on PATH; this Cargo-channel update stopped without switching installers."
        ))),
        None => Err(StrategyError::Runtime(
            "cargo install reported success but `tr300 --version` could not be run to confirm the new version; this Cargo-channel update stopped without switching installers.".to_string(),
        )),
    }
}

/// Confirm a cargo-dist shell/PowerShell installer actually replaced the
/// running installation. Installer exit code 0 alone is not sufficient: a
/// PATH conflict or locked destination can leave the old executable in place.
fn verify_installer_post_install(expected: &str, label: &str) -> Result<(), StrategyError> {
    #[cfg(windows)]
    verify_windows_native_pair().map_err(StrategyError::Runtime)?;
    match reexec_installed_version() {
        Some(installed) if post_install_version_ok(&installed, expected) => {
            verify_report_post_install(expected, label)
        }
        Some(installed) => Err(StrategyError::Runtime(format!(
            "{label} reported success but the running install still reports v{installed} (expected v{expected})"
        ))),
        None => Err(StrategyError::Runtime(format!(
            "{label} reported success but `tr300 --version` could not be run to verify v{expected}"
        ))),
    }
}

/// After the installer reports success, re-exec `<current_exe>
/// --version` and confirm the on-disk binary has been updated. Catches
/// the case where the installer exits 0 but the file replacement
/// didn't actually take effect (Restart Manager edge cases, MSI
/// re-running the SAME version, etc.).
///
/// Compares the post-install version against `expected` (the
/// `latest` tag from the GitHub releases API). Both are stripped of
/// any prerelease/build-metadata suffix before comparison so that
/// `tr300 3.15.4` matches `3.15.4` exactly even if the release tag
/// has a metadata suffix.
#[cfg(windows)]
fn verify_post_install(expected: &str) -> Result<(), String> {
    verify_windows_native_pair()?;
    let installed = reexec_installed_version()
        .ok_or_else(|| "Failed to run `tr300 --version` to confirm the install".to_string())?;
    if post_install_version_ok(&installed, expected) {
        verify_report_post_install(expected, "Windows installer").map_err(|error| match error {
            StrategyError::Preflight(message)
            | StrategyError::Runtime(message)
            | StrategyError::PolicyBlocked(message) => message,
        })
    } else {
        Err(format!(
            "Installer exited successfully but `tr300 --version` still reports v{} (expected v{}). The installed binary may be locked by another process — close other tr300 windows / shells and re-run, or reboot to let Windows finish a deferred file replace.",
            installed, expected
        ))
    }
}

#[cfg(windows)]
fn verify_windows_native_pair() -> Result<(), String> {
    use std::io::{Read, Seek, SeekFrom};
    let binary = installed_tr300_path().ok_or("Could not resolve the installed binary")?;
    let native = if arm64_windows_host() { 0xaa64 } else { 0x8664 };
    for path in [&binary, &binary.with_file_name("report.exe")] {
        let pe_machine = || -> std::io::Result<u16> {
            let mut file = std::fs::File::open(path)?;
            let mut dos = [0; 64];
            file.read_exact(&mut dos)?;
            if &dos[..2] != b"MZ" {
                return Err(std::io::Error::other("missing MZ signature"));
            }
            file.seek(SeekFrom::Start(
                u32::from_le_bytes(dos[60..].try_into().unwrap()) as u64,
            ))?;
            let mut pe = [0; 6];
            file.read_exact(&mut pe)?;
            if &pe[..4] != b"PE\0\0" {
                return Err(std::io::Error::other("missing PE signature"));
            }
            Ok(u16::from_le_bytes([pe[4], pe[5]]))
        };
        let actual = pe_machine()
            .map_err(|e| format!("Could not verify the installed {}: {e}", path.display()))?;
        if actual != native {
            return Err(format!(
                "{} has PE machine {actual:#06x}, expected native Windows machine {native:#06x}",
                path.display()
            ));
        }
    }
    Ok(())
}

/// Download the matching MSI, verify its SHA256, re-run it via
/// `msiexec /i /passive /norestart`, then re-exec the binary with
/// `--version` to confirm the file replacement actually took effect.
///
/// WiX `MajorUpgrade` in `wix/main.wxs` and `wix-corporate/corporate.wxs`
/// handles the uninstall-old-then-install-new step. The caller has already
/// moved the live image to a private sibling, so Restart Manager does not need
/// to terminate the updater to release the installed path. A deferred
/// delete/reboot still surfaces as 3010/1641 without claiming success.
#[cfg(any(windows, test))]
fn windows_system_executable_path(
    system_directory: &std::path::Path,
    executable: &str,
) -> std::path::PathBuf {
    system_directory.join(executable)
}

/// Resolve Windows Installer through the OS-owned system directory instead of
/// the current directory or PATH. The Global updater calls this after its
/// strict `runas` handoff, so a bare executable name here would otherwise let
/// a planted `msiexec.exe` inherit the elevated worker token.
#[cfg(windows)]
fn trusted_windows_msiexec_path() -> std::io::Result<std::path::PathBuf> {
    Ok(windows_system_executable_path(
        &trusted_windows_system_directory()?,
        "msiexec.exe",
    ))
}

#[cfg(any(windows, test))]
fn windows_msi_install_command(
    msiexec_path: &std::path::Path,
    installer_path: &std::path::Path,
) -> std::io::Result<Command> {
    let working_directory = msiexec_path
        .parent()
        .filter(|directory| directory.is_absolute())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "trusted Windows Installer path has no absolute system directory",
            )
        })?;
    let mut command = Command::new(msiexec_path);
    crate::trusted_process::configure_environment(&mut command)?;
    command
        .current_dir(working_directory)
        .arg("/i")
        .arg(installer_path)
        .args(["/passive", "/norestart"]);
    Ok(command)
}

/// Launch a downloaded Inno installer from its private staging directory.
/// The Global installer self-elevates, so inheriting a caller-controlled
/// current directory would carry that directory into the elevated process's
/// DLL search path.
#[cfg(any(windows, test))]
fn windows_exe_install_command(installer_path: &std::path::Path) -> std::io::Result<Command> {
    let working_directory = installer_path
        .parent()
        .filter(|directory| directory.is_absolute())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "staged Windows installer has no absolute private directory",
            )
        })?;
    let mut command = Command::new(installer_path);
    crate::trusted_process::configure_environment(&mut command)?;
    command.current_dir(working_directory).args([
        "/SILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/RESTARTEXITCODE=3010",
    ]);
    Ok(command)
}

#[cfg(windows)]
fn try_msi_install(url: &str, latest: &str) -> Result<(), StrategyError> {
    let staged = StagedInstaller::new("msi").map_err(|error| {
        prelaunch_installer_io_error(
            "creating a private update staging directory",
            std::path::Path::new("native installer staging"),
            url,
            error,
        )
    })?;
    let temp_path = staged.path();

    let result = (|| -> Result<(), StrategyError> {
        eprintln!("  Downloading MSI installer...");
        download_to_file(url, temp_path)?;

        verify_checksum(&staged, url)?;

        eprintln!("  Launching Windows Installer...");
        // /passive shows a progress dialog with no user interaction; /norestart
        // suppresses any reboot prompt (we don't need a reboot for a simple file
        // replace). For the Global perMachine MSI, msiexec triggers UAC before
        // doing anything; for the Corporate perUser MSI, it installs silently
        // into LocalAppData with no elevation prompt.
        let msiexec_path = trusted_windows_msiexec_path().map_err(|error| {
            let detail = format!(
                "resolving the trusted Windows Installer executable failed: {error}. The installer was not launched and the existing TR-300 installation was left in place"
            );
            if likely_endpoint_policy_error(&error) {
                StrategyError::PolicyBlocked(format!(
                    "{detail}. Endpoint security or filesystem policy may be responsible. Ask IT to allow the official asset or install it manually: {url}"
                ))
            } else {
                StrategyError::Runtime(detail)
            }
        })?;
        let mut command = windows_msi_install_command(&msiexec_path, temp_path).map_err(|error| {
            StrategyError::Runtime(format!(
                "preparing the trusted Windows Installer launch failed: {error}. The installer was not launched and the existing TR-300 installation was left in place"
            ))
        })?;
        suppress_stdout_for_json(&mut command);
        let status = command.status().map_err(|error| {
            prelaunch_installer_io_error("launching Windows Installer", temp_path, url, error)
        })?;

        let code = status.code().unwrap_or(-1);
        if code == MSI_EXIT_REBOOT_REQUIRED || code == MSI_EXIT_REBOOT_INITIATED {
            // Install completed but Restart Manager couldn't finalize a
            // file replace in-place. Surface this rather than silently
            // claiming success — `verify_post_install` would fail because
            // the on-disk binary is still old.
            return Err(StrategyError::Runtime(format!(
                "MSI install completed but requires a reboot to finalize (msiexec exit {}). Reboot, then verify with `tr300 --version`.",
                code
            )));
        }
        if code == MSI_EXIT_INSTALL_REJECTED_BY_POLICY {
            return Err(StrategyError::PolicyBlocked(format!(
                "Windows Installer rejected the update by system policy (msiexec exit {}). TR-300 stopped without trying another replacement method and will not claim success. Ask IT to approve the official installer: {}",
                MSI_EXIT_INSTALL_REJECTED_BY_POLICY, url
            )));
        }
        if !status.success() {
            return Err(StrategyError::Runtime(format!(
                "msiexec exited with code {} (likely user cancel, UAC denied, security software, or install error). The update was not verified; check the retained installation with `tr300 --version`",
                code,
            )));
        }

        verify_post_install(latest).map_err(StrategyError::Runtime)?;
        Ok(())
    })();

    finish_staged_attempt(staged, result)
}

/// Download the matching Inno Setup EXE installer, verify its SHA256,
/// re-run it with `/SILENT /SUPPRESSMSGBOXES /NORESTART`, then verify
/// the post-install version.
///
/// Inno Setup's AppId-based upgrade detection silently uninstalls the
/// old version before installing the new one. For the Global perMachine
/// EXE, `PrivilegesRequired=admin` in `inno/global.iss` triggers UAC
/// before any UI; the Corporate perUser EXE (`PrivilegesRequired=lowest`)
/// installs without elevation.
#[cfg(windows)]
fn try_exe_install(url: &str, latest: &str) -> Result<(), StrategyError> {
    let staged = StagedInstaller::new("exe").map_err(|error| {
        prelaunch_installer_io_error(
            "creating a private update staging directory",
            std::path::Path::new("native installer staging"),
            url,
            error,
        )
    })?;
    let temp_path = staged.path();

    let result = (|| -> Result<(), StrategyError> {
        eprintln!("  Downloading EXE installer...");
        download_to_file(url, temp_path)?;

        verify_checksum(&staged, url)?;

        eprintln!("  Launching Inno Setup installer...");
        // /SILENT shows a progress dialog but no wizard pages; /SUPPRESSMSGBOXES
        // suppresses non-critical message boxes; /NORESTART skips reboot prompts.
        let mut command = windows_exe_install_command(temp_path).map_err(|error| {
            StrategyError::Runtime(format!(
                "preparing the private Inno Setup launch failed: {error}. The installer was not launched and the existing TR-300 installation was left in place"
            ))
        })?;
        suppress_stdout_for_json(&mut command);
        let status = command.status().map_err(|error| {
            prelaunch_installer_io_error("launching the EXE installer", temp_path, url, error)
        })?;

        let code = status.code().unwrap_or(-1);
        if code == MSI_EXIT_REBOOT_REQUIRED {
            return Err(StrategyError::Runtime(
                "EXE install completed but requires a reboot to finalize. Reboot, then verify with `tr300 --version`.".to_string(),
            ));
        }
        if !status.success() {
            return Err(StrategyError::Runtime(format!(
                "EXE installer exited with code {} (likely user cancel, UAC denied, security software, or install error). The update was not verified; check the retained installation with `tr300 --version`",
                code,
            )));
        }

        verify_post_install(latest).map_err(StrategyError::Runtime)?;
        Ok(())
    })();

    finish_staged_attempt(staged, result)
}

fn suppress_stdout_for_json(command: &mut Command) {
    if JSON_UPDATE_MODE.load(Ordering::Relaxed) {
        command.stdout(std::process::Stdio::null());
    }
}

#[cfg(target_os = "macos")]
fn try_macos_pkg_install(latest: &str) -> Result<(), StrategyError> {
    let url = release_asset_url(latest, MAC_PKG_ASSET);
    let staged = StagedInstaller::new("pkg").map_err(|error| {
        prelaunch_installer_io_error(
            "creating a private update staging directory",
            std::path::Path::new("native installer staging"),
            &url,
            error,
        )
    })?;
    let pkg_path = staged.path().to_path_buf();

    let result = (|| -> Result<(), StrategyError> {
        eprintln!("  Downloading signed macOS PKG...");
        download_to_file(&url, &pkg_path)?;
        verify_checksum(&staged, &url)?;
        verify_macos_pkg_signature(&pkg_path)?;
        run_command_status(
            "xcrun",
            &["stapler", "validate", &pkg_path.to_string_lossy()],
        )?;
        run_command_status(
            "spctl",
            &[
                "--assess",
                "--type",
                "install",
                "--verbose=4",
                &pkg_path.to_string_lossy(),
            ],
        )?;
        eprintln!("  Opening Apple Installer; complete or cancel the prompts there...");
        run_command_status(
            "open",
            &["-W", "-a", "Installer", &pkg_path.to_string_lossy()],
        )?;
        run_command_status("pkgutil", &["--pkg-info", MAC_PKG_ID])?;
        verify_installer_post_install(latest, "macOS PKG installer")
    })();

    finish_staged_attempt(staged, result)
}

#[cfg(not(target_os = "macos"))]
fn try_macos_pkg_install(_latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "PKG installer is macOS-only".into(),
    ))
}

#[cfg(not(windows))]
fn try_msi_install(_url: &str, _latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "MSI installer is Windows-only".into(),
    ))
}

#[cfg(not(windows))]
fn try_exe_install(_url: &str, _latest: &str) -> Result<(), StrategyError> {
    Err(StrategyError::Preflight(
        "EXE installer is Windows-only".into(),
    ))
}

// ── Cross-platform install-channel detection ──────────────────────

fn cargo_dist_receipt_path() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        crate::migrate::cargo_dist_receipt_path(&crate::migrate::MigrateOptions::default())
    }
    #[cfg(not(windows))]
    {
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".config")))?;
        Some(config_home.join("tr300").join("tr300-receipt.json"))
    }
}

fn find_json_string<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    match value {
        serde_json::Value::Object(map) => map
            .get(key)
            .and_then(serde_json::Value::as_str)
            .or_else(|| map.values().find_map(|child| find_json_string(child, key))),
        serde_json::Value::Array(values) => {
            values.iter().find_map(|child| find_json_string(child, key))
        }
        _ => None,
    }
}

fn path_is_within(path: &std::path::Path, parent: &std::path::Path) -> bool {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let parent = parent
        .canonicalize()
        .unwrap_or_else(|_| parent.to_path_buf());
    #[cfg(windows)]
    {
        let path = path
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_ascii_lowercase();
        let parent = parent
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_ascii_lowercase();
        path == parent || path.starts_with(&format!("{parent}\\"))
    }
    #[cfg(not(windows))]
    {
        path.starts_with(parent)
    }
}

/// A cargo-dist receipt is trusted only when it names this app/provider and
/// its recorded prefix contains the executable that is actually running. Its
/// modification time is evidence for resolving a shared Cargo-bin path: the
/// newest explicit Cargo or cargo-dist install owns the channel.
fn cargo_dist_receipt_evidence() -> Option<std::time::SystemTime> {
    let path = cargo_dist_receipt_path()?;
    let Ok(contents) = std::fs::read_to_string(&path) else {
        return None;
    };
    let Ok(receipt) = serde_json::from_str::<serde_json::Value>(&contents) else {
        return None;
    };
    let Ok(exe) = std::env::current_exe() else {
        return None;
    };
    cargo_dist_receipt_matches(&receipt, &exe)
        .then(|| std::fs::metadata(path).ok()?.modified().ok())
        .flatten()
}

/// The official installer persists its --no-modify-path / environment choice
/// in the receipt before it hands off to automatic profile configuration.
#[cfg(unix)]
pub(crate) fn cargo_dist_modify_path(exe: &std::path::Path) -> bool {
    cargo_dist_receipt_path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .filter(|receipt| cargo_dist_receipt_matches(receipt, exe))
        .and_then(|receipt| receipt.get("modify_path")?.as_bool())
        .unwrap_or(true)
}

#[cfg(unix)]
fn cargo_dist_install_prefix() -> Option<String> {
    let contents = std::fs::read_to_string(cargo_dist_receipt_path()?).ok()?;
    let receipt: serde_json::Value = serde_json::from_str(&contents).ok()?;
    let exe = std::env::current_exe().ok()?;
    cargo_dist_receipt_matches(&receipt, &exe)
        .then(|| find_json_string(&receipt, "install_prefix").map(str::to_string))
        .flatten()
}

fn cargo_dist_receipt_matches(receipt: &serde_json::Value, exe: &std::path::Path) -> bool {
    if find_json_string(receipt, "source") != Some("cargo-dist") {
        return false;
    }
    if find_json_string(receipt, "app_name").or_else(|| find_json_string(receipt, "name"))
        != Some(CRATE_NAME)
    {
        return false;
    }
    let Some(prefix) = find_json_string(receipt, "install_prefix") else {
        return false;
    };
    path_is_within(exe, std::path::Path::new(prefix))
}

fn cargo_metadata_evidence() -> Option<std::time::SystemTime> {
    let home = std::env::var_os("CARGO_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|path| path.join(".cargo")))?;
    let Ok(exe) = std::env::current_exe() else {
        return None;
    };
    if !path_is_within(&exe, &home.join("bin")) {
        return None;
    }
    [".crates2.json", ".crates.toml"]
        .iter()
        .filter_map(|name| {
            let path = home.join(name);
            let contents = std::fs::read_to_string(&path).ok()?;
            contents.contains("tr300 ").then(|| {
                std::fs::metadata(path)
                    .ok()
                    .and_then(|metadata| metadata.modified().ok())
            })?
        })
        .max()
}

fn newest_metadata_channel(
    dist: Option<std::time::SystemTime>,
    cargo: Option<std::time::SystemTime>,
    dist_channel: InstallChannel,
) -> InstallChannel {
    match (dist, cargo) {
        (Some(_), None) => dist_channel,
        (None, Some(_)) => InstallChannel::Cargo,
        (Some(dist), Some(cargo)) if dist > cargo => dist_channel,
        (Some(dist), Some(cargo)) if cargo > dist => InstallChannel::Cargo,
        // Equal/coarse timestamps are conflicting evidence. Refuse to guess.
        _ => InstallChannel::Unknown,
    }
}

fn metadata_install_channel(dist_channel: InstallChannel) -> InstallChannel {
    newest_metadata_channel(
        cargo_dist_receipt_evidence(),
        cargo_metadata_evidence(),
        dist_channel,
    )
}

#[cfg(any(test, target_os = "macos"))]
fn pkgutil_field<'a>(output: &'a str, key: &str) -> Option<&'a str> {
    output.lines().find_map(|line| {
        let (candidate, value) = line.split_once(':')?;
        candidate
            .trim()
            .eq_ignore_ascii_case(key)
            .then(|| value.trim())
    })
}

#[cfg(any(test, target_os = "macos"))]
fn pkg_receipt_metadata_matches(
    package_info: &str,
    payload_files: &str,
    file_info: &str,
    expected_version: &str,
) -> bool {
    let package_id_matches = pkgutil_field(package_info, "package-id") == Some(MAC_PKG_ID);
    let package_version_matches = pkgutil_field(package_info, "version")
        .is_some_and(|version| post_install_version_ok(version, expected_version));
    // A pkgbuild component installed at `/` reports `location:` as either an
    // empty value (current macOS 15) or `/` on older releases.
    let package_location = pkgutil_field(package_info, "location");
    let package_scope_matches = pkgutil_field(package_info, "volume") == Some("/")
        && matches!(package_location, Some("") | Some("/"));

    let payload_matches = payload_files.lines().any(|line| {
        line.trim().trim_start_matches("./").trim_start_matches('/') == "usr/local/bin/tr300"
    });

    let owner_id =
        pkgutil_field(file_info, "pkgid").or_else(|| pkgutil_field(file_info, "package-id"));
    let owner_version =
        pkgutil_field(file_info, "pkg-version").or_else(|| pkgutil_field(file_info, "version"));
    let owner_matches = owner_id == Some(MAC_PKG_ID)
        && owner_version.is_some_and(|version| post_install_version_ok(version, expected_version))
        && pkgutil_field(file_info, "volume") == Some("/")
        && pkgutil_field(file_info, "path") == Some("/usr/local/bin/tr300");

    package_id_matches
        && package_version_matches
        && package_scope_matches
        && payload_matches
        && owner_matches
}

#[cfg(any(test, target_os = "macos"))]
fn mac_signature_metadata_matches(details: &str) -> bool {
    let identifier = format!("Identifier={MAC_BINARY_ID}");
    let team = format!("TeamIdentifier={MAC_TEAM_ID}");
    details.lines().any(|line| line.trim() == identifier)
        && details.lines().any(|line| line.trim() == team)
        && details.lines().any(|line| {
            line.trim()
                .starts_with("Authority=Developer ID Application:")
        })
}

#[cfg(any(test, target_os = "macos"))]
fn mac_pkg_signature_metadata_matches(details: &str) -> bool {
    let team = format!("({MAC_TEAM_ID})");
    details.lines().any(|line| {
        let line = line.trim();
        line.contains("Developer ID Installer:") && line.contains(&team)
    }) && details.lines().any(|line| {
        line.trim()
            .starts_with("Status: signed by a developer certificate")
    })
}

#[cfg(target_os = "macos")]
fn run_system_output<I, S>(
    program: &str,
    args: I,
    timeout: CommandTimeout,
) -> Option<std::process::Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let mut command = crate::trusted_process::system_command(program).ok()?;
    command.args(args);
    run_prepared_output(command, timeout)
}

#[cfg(target_os = "macos")]
fn verify_macos_pkg_signature(path: &std::path::Path) -> Result<(), StrategyError> {
    let output = run_system_output(
        "pkgutil",
        ["--check-signature", &path.to_string_lossy()],
        CommandTimeout::Custom(std::time::Duration::from_secs(10)),
    )
    .ok_or_else(|| StrategyError::Preflight("pkgutil is unavailable or timed out".into()))?;
    if !output.status.success() {
        return Err(StrategyError::Runtime(
            "pkgutil rejected the downloaded installer signature".into(),
        ));
    }
    let mut details = String::from_utf8_lossy(&output.stdout).into_owned();
    details.push_str(&String::from_utf8_lossy(&output.stderr));
    if !mac_pkg_signature_metadata_matches(&details) {
        return Err(StrategyError::Runtime(format!(
            "downloaded PKG is not signed by the expected TR-300 Developer ID Installer team {MAC_TEAM_ID}"
        )));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn pkgutil_text(args: &[&str]) -> Option<String> {
    let output = run_system_output(
        "pkgutil",
        args,
        CommandTimeout::Custom(std::time::Duration::from_secs(5)),
    )?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

#[cfg(target_os = "macos")]
fn mac_binary_signature_matches_current_product() -> bool {
    let path = "/usr/local/bin/tr300";
    let timeout = CommandTimeout::Custom(std::time::Duration::from_secs(5));
    let verified = run_system_output("codesign", ["--verify", "--strict", path], timeout)
        .is_some_and(|output| output.status.success());
    if !verified {
        return false;
    }

    let Some(display) = run_system_output("codesign", ["-d", "--verbose=4", path], timeout) else {
        return false;
    };
    display.status.success()
        && String::from_utf8(display.stderr)
            .ok()
            .is_some_and(|details| mac_signature_metadata_matches(&details))
}

/// A native package owns shell registrations and a startup runtime in addition
/// to the public commands. A portable two-file uninstall would strand them.
#[cfg(target_os = "macos")]
pub(crate) fn mac_pkg_owns_uninstall_path(executable: &std::path::Path) -> bool {
    let pkg_path = std::path::Path::new("/usr/local/bin/tr300");
    if executable != pkg_path
        && !matches!((executable.canonicalize(), pkg_path.canonicalize()), (Ok(exe), Ok(pkg)) if exe == pkg)
    {
        return false;
    }
    pkgutil_text(&["--files", MAC_PKG_ID]).is_some_and(|files| {
        files.lines().any(|line| {
            line.trim_start_matches("./").trim_start_matches('/') == "usr/local/bin/tr300"
        })
    })
}

#[cfg(target_os = "macos")]
fn mac_pkg_receipt_matches_current_exe() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let expected = std::path::Path::new("/usr/local/bin/tr300");
    if exe.canonicalize().unwrap_or(exe)
        != expected.canonicalize().unwrap_or_else(|_| expected.into())
    {
        return false;
    }

    let Some(package_info) = pkgutil_text(&["--pkg-info", MAC_PKG_ID]) else {
        return false;
    };
    let Some(payload_files) = pkgutil_text(&["--files", MAC_PKG_ID]) else {
        return false;
    };
    let Some(file_info) = pkgutil_text(&["--file-info", "/usr/local/bin/tr300"]) else {
        return false;
    };
    if !pkg_receipt_metadata_matches(&package_info, &payload_files, &file_info, VERSION) {
        return false;
    }

    // Current macOS no longer exposes pkgutil's historical --verify command.
    // Receipt/file ownership plus the product's strict Developer ID signature
    // proves that this running binary belongs to the PKG channel.
    mac_binary_signature_matches_current_product()
}

#[cfg(windows)]
fn detect_install_channel() -> InstallChannel {
    match detect_install_origin() {
        InstallOrigin::MsiGlobal => InstallChannel::MsiGlobal,
        InstallOrigin::MsiCorporate => InstallChannel::MsiCorporate,
        InstallOrigin::ExeGlobal => InstallChannel::ExeGlobal,
        InstallOrigin::ExeCorporate => InstallChannel::ExeCorporate,
        InstallOrigin::CargoOrInstaller | InstallOrigin::Unknown => {
            metadata_install_channel(InstallChannel::PowerShellInstaller)
        }
    }
}

#[cfg(not(windows))]
fn detect_install_channel() -> InstallChannel {
    #[cfg(target_os = "macos")]
    if mac_pkg_receipt_matches_current_exe() {
        return InstallChannel::MacPkg;
    }
    metadata_install_channel(InstallChannel::ShellInstaller)
}

// ── Windows install-origin detection (v3.15.0+) ────────────────────

/// Read the `HKCU\Software\TR300\InstallSource` registry value written by
/// the four first-class installers on install. The caller still validates its
/// edition scope against the running executable path because markers can be
/// stale when installations coexist or are manually moved.
/// Returns `None` if the key is missing, the value is missing, the value
/// type isn't a string, or the value content doesn't match a known variant.
#[cfg(windows)]
fn parse_install_source_marker(value: &str) -> Option<InstallOrigin> {
    match value {
        "msi-global" => Some(InstallOrigin::MsiGlobal),
        "msi-corporate" => Some(InstallOrigin::MsiCorporate),
        "exe-global" => Some(InstallOrigin::ExeGlobal),
        "exe-corporate" => Some(InstallOrigin::ExeCorporate),
        _ => None,
    }
}

#[cfg(windows)]
fn read_install_source_value(name: &str) -> Option<InstallOrigin> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey("Software\\TR300").ok()?;
    let value: String = key.get_value(name).ok()?;
    parse_install_source_marker(&value)
}

#[cfg(windows)]
fn read_install_source_marker(exe_path: &str) -> Option<InstallOrigin> {
    let scoped = if is_global_install_path(exe_path) {
        read_install_source_value("InstallSourceGlobal")
    } else if is_corporate_install_path(exe_path) {
        read_install_source_value("InstallSourceCorporate")
    } else {
        None
    };
    scoped.or_else(|| read_install_source_value("InstallSource"))
}

/// Determine how this binary was installed on Windows.
///
/// Strategy:
/// 1. Consult Add/Remove Programs for one registration whose product family,
///    scope and recorded destination match the running executable. Competing
///    owners stop the update, even if an older per-account marker survives.
/// 2. If there is no registration, accept a scoped delivery marker only at
///    the exact Global or Corporate default executable path.
/// 3. A `.cargo\bin` path is classified only as the broad historical
///    `CargoOrInstaller`; receipt/metadata detection later resolves the
///    precise channel.
///
/// A marker-free Program Files or LocalAppData install is deliberately
/// `Unknown`: those paths identify edition scope but cannot distinguish MSI
/// from Inno EXE. Guessing would risk a cross-format update and duplicate
/// uninstall registrations, so the update performs no mutation.
#[cfg(windows)]
pub(crate) fn detect_install_origin() -> InstallOrigin {
    let Ok(exe) = std::env::current_exe() else {
        return InstallOrigin::Unknown;
    };
    let exe = exe.to_string_lossy();
    // A previous user's delivery marker can outlive a machine-wide upgrade.
    // The registered package is authoritative for the verified destination.
    match detect_registered_installer(&exe) {
        Ok(Some(origin)) => return origin,
        Err(()) => return InstallOrigin::Unknown,
        Ok(None) => {}
    }
    if let Some(origin) = read_install_source_marker(&exe) {
        // One HKCU marker can outlive an old/coexisting install. Trust it only
        // when its edition scope matches the binary that is actually running.
        let scope_matches = match origin {
            InstallOrigin::MsiGlobal | InstallOrigin::ExeGlobal => is_global_install_path(&exe),
            InstallOrigin::MsiCorporate | InstallOrigin::ExeCorporate => {
                is_corporate_install_path(&exe)
            }
            InstallOrigin::CargoOrInstaller | InstallOrigin::Unknown => false,
        };
        if scope_matches {
            return origin;
        }
    }
    classify_install_path(&exe)
}

/// Recover a missing marker only when Add/Remove Programs contains exactly one
/// registered installer family whose scope and install location match the
/// executable that is running. Coexisting or malformed registrations remain
/// Unknown; guessing here would violate the no-cross-channel update contract.
#[cfg(windows)]
fn detect_registered_installer(exe_path: &str) -> Result<Option<InstallOrigin>, ()> {
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };
    use winreg::RegKey;

    let global = is_global_install_path(exe_path);
    let running = std::path::Path::new(exe_path);
    if !running
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("tr300.exe"))
    {
        return Ok(None);
    }
    if !running
        .parent()
        .and_then(std::path::Path::file_name)
        .is_some_and(|name| name.eq_ignore_ascii_case("bin"))
    {
        return Ok(None);
    }
    let corporate_default = !global && is_corporate_install_path(exe_path);

    let roots = [
        ("hkcu", RegKey::predef(HKEY_CURRENT_USER)),
        ("hklm", RegKey::predef(HKEY_LOCAL_MACHINE)),
    ];
    let views = [KEY_READ | KEY_WOW64_64KEY, KEY_READ | KEY_WOW64_32KEY];
    let mut candidates = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (root_name, root) in roots {
        if global && root_name != "hklm" {
            continue;
        }
        for view in views {
            let Ok(uninstall) = root.open_subkey_with_flags(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
                view,
            ) else {
                continue;
            };
            for name in uninstall.enum_keys().filter_map(Result::ok) {
                let Ok(entry) = uninstall.open_subkey_with_flags(&name, view) else {
                    continue;
                };
                let display: String = entry.get_value("DisplayName").unwrap_or_default();
                if display
                    != if global {
                        "tr300"
                    } else {
                        "tr300 (Corporate Edition)"
                    }
                {
                    continue;
                }
                let install_location: String =
                    entry.get_value("InstallLocation").unwrap_or_default();
                let uninstall_string: String =
                    entry.get_value("UninstallString").unwrap_or_default();
                let windows_installer: u32 = entry.get_value("WindowsInstaller").unwrap_or(0);
                if !global && windows_installer != 1 && (root_name != "hkcu" || !corporate_default)
                {
                    continue;
                }
                if !install_location.is_empty() {
                    let registered_bin = std::path::Path::new(&install_location).join("bin");
                    if !running
                        .parent()
                        .is_some_and(|bin| crate::migrate::same_path(bin, &registered_bin))
                    {
                        continue;
                    }
                } else if !global
                    && !corporate_default
                    && !crate::migrate::corporate_product_owns_report(
                        &name,
                        &running.with_file_name("report.exe"),
                    )
                {
                    // A custom folder needs an exact registered destination
                    // even for a product in the expected upgrade family.
                    continue;
                }
                if !global && windows_installer == 1 {
                    // A Corporate MSI can appear in either hive. Bind the
                    // matching ARP record to the actual Windows Installer
                    // family, including its EXE-delivered packages.
                    let products = crate::migrate::msi_related_products(
                        crate::migrate::CORPORATE_MSI_UPGRADE,
                    )?;
                    if !products.iter().any(|code| code.eq_ignore_ascii_case(&name)) {
                        continue;
                    }
                }
                let Some(origin) = classify_registered_installer_entry(
                    global,
                    &display,
                    &install_location,
                    &uninstall_string,
                    windows_installer == 1,
                ) else {
                    continue;
                };
                let comments: String = entry.get_value("Comments").unwrap_or_default();
                let origin = if windows_installer == 1 && comments == "TR-300 native ARM64 setup" {
                    if global {
                        InstallOrigin::ExeGlobal
                    } else {
                        InstallOrigin::ExeCorporate
                    }
                } else {
                    origin
                };
                // Registry redirection can expose the same product identity in
                // both enumeration views. Count that product once, but retain
                // genuinely distinct product keys as conflicting evidence.
                if !seen.insert((name.to_ascii_lowercase(), origin)) {
                    continue;
                }
                // Preserve duplicate registrations as conflicting evidence.
                // Two products of the same family are still ambiguous; the
                // updater must not collapse them into one guessed channel.
                candidates.push(origin);
            }
        }
    }
    match candidates.as_slice() {
        [] => Ok(None),
        [owner] => Ok(Some(*owner)),
        _ => Err(()),
    }
}

#[cfg(windows)]
fn classify_registered_installer_entry(
    global: bool,
    display: &str,
    install_location: &str,
    uninstall_string: &str,
    windows_installer: bool,
) -> Option<InstallOrigin> {
    let expected_display = if global {
        "tr300"
    } else {
        "tr300 (Corporate Edition)"
    };
    if display != expected_display {
        return None;
    }

    if windows_installer {
        // MSI commonly leaves ARP InstallLocation empty. The exact edition
        // display identity plus the running executable's already-established
        // scope and WindowsInstaller flag identify the format without guessing.
        return Some(if global {
            InstallOrigin::MsiGlobal
        } else {
            InstallOrigin::MsiCorporate
        });
    }

    let registration_text = format!("{install_location} {uninstall_string}").to_ascii_lowercase();
    let path_matches = if global {
        registration_text.contains("\\program files\\tr300")
    } else {
        registration_text.contains("\\appdata\\local\\programs\\tr300")
    };
    path_matches.then_some(if global {
        InstallOrigin::ExeGlobal
    } else {
        InstallOrigin::ExeCorporate
    })
}

/// Pure-function half of `detect_install_origin()` for unit testing.
/// Lowercased substring match handles drive-letter casing and Windows path
/// case-insensitivity. Order matters: check more-specific paths first.
#[cfg(windows)]
fn classify_install_path(exe_path: &str) -> InstallOrigin {
    let lower = exe_path.to_lowercase();
    if lower.contains("\\.cargo\\bin\\") {
        InstallOrigin::CargoOrInstaller
    } else {
        // Program Files and LocalAppData paths identify the edition scope but
        // cannot distinguish MSI from Inno EXE. Choosing either would risk a
        // cross-format update, so ambiguous/missing-marker installs do not
        // mutate the machine.
        InstallOrigin::Unknown
    }
}

#[cfg(windows)]
fn is_global_install_path(exe_path: &str) -> bool {
    crate::trusted_process::windows_program_files_x64().is_ok_and(|dir| {
        crate::migrate::same_path(
            std::path::Path::new(exe_path),
            &dir.join(r"tr300\bin\tr300.exe"),
        )
    })
}

#[cfg(windows)]
fn is_corporate_install_path(exe_path: &str) -> bool {
    crate::trusted_process::windows_known_folder(&winapi::um::knownfolders::FOLDERID_LocalAppData)
        .is_ok_and(|dir| {
            crate::migrate::same_path(
                std::path::Path::new(exe_path),
                &dir.join(r"Programs\tr300\bin\tr300.exe"),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arm64_windows_update_preserves_channel_and_migrates_an_emulated_pair_once() {
        for (x64, arm64) in [
            (MSI_GLOBAL_ASSET, ARM_MSI_GLOBAL_ASSET),
            (MSI_CORPORATE_ASSET, ARM_MSI_CORPORATE_ASSET),
            (EXE_GLOBAL_ASSET, ARM_EXE_GLOBAL_ASSET),
            (EXE_CORPORATE_ASSET, ARM_EXE_CORPORATE_ASSET),
        ] {
            assert_eq!(windows_asset_for_host(x64, true), arm64);
            assert_eq!(windows_asset_for_host(x64, false), x64);
        }
        for channel in [
            InstallChannel::MsiGlobal,
            InstallChannel::MsiCorporate,
            InstallChannel::ExeGlobal,
            InstallChannel::ExeCorporate,
            InstallChannel::PowerShellInstaller,
        ] {
            assert!(update_needed_for_host("5.4.0", "5.4.0", channel, true));
            assert!(!update_needed_for_host("5.4.0", "5.4.0", channel, false));
            assert!(!update_needed_for_host("5.4.0", "5.3.0", channel, true));
        }
        for channel in [InstallChannel::Cargo, InstallChannel::Unknown] {
            assert!(!update_needed_for_host("5.4.0", "5.4.0", channel, true));
        }
    }

    #[cfg(windows)]
    #[test]
    fn incomplete_rollback_recovery_survives_later_update_attempts() {
        for fail_report in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let first = paired_handoff_fixture(directory.path())
                .rename_live_image()
                .unwrap();
            let (report, report_backup) = first.report.as_ref().unwrap();
            let (blocked, recovery, expected): (_, _, &[u8]) = if fail_report {
                (report, report_backup, b"old report")
            } else {
                (&first.original, &first.backup, b"old tr300")
            };
            std::fs::create_dir(blocked).unwrap();
            assert!(first.rollback().is_err());
            assert_eq!(std::fs::read(recovery).unwrap(), expected);

            // Resolve only the deliberate test obstruction, then exercise a
            // later transaction with distinct backup names in the same folder.
            // Recovery from either failed payload must remain byte-for-byte.
            std::fs::remove_dir(blocked).unwrap();
            std::fs::write(blocked, b"replacement for retry").unwrap();
            let second = WindowsLiveImageHandoff {
                original: first.original.clone(),
                backup: directory.path().join(".tr300-update-backup-3-4.exe"),
                report: Some((
                    report.clone(),
                    directory.path().join(".tr300-report-update-backup-3-4.exe"),
                )),
            }
            .rename_live_image()
            .unwrap();
            assert!(second
                .finish(Err(StrategyError::Runtime(
                    "simulated retry failure".to_string()
                )))
                .is_err());
            assert_eq!(std::fs::read(recovery).unwrap(), expected);
        }
    }

    #[cfg(windows)]
    fn paired_handoff_fixture(directory: &std::path::Path) -> WindowsLiveImageHandoff {
        let original = directory.join("tr300.exe");
        let report = directory.join("report.exe");
        std::fs::write(&original, b"old tr300").unwrap();
        std::fs::write(&report, b"old report").unwrap();
        WindowsLiveImageHandoff {
            original,
            backup: directory.join(".tr300-update-backup-1-2.exe"),
            report: Some((
                report,
                directory.join(".tr300-report-update-backup-1-2.exe"),
            )),
        }
    }

    #[cfg(windows)]
    #[test]
    fn managed_update_binds_the_installed_prefix_before_renaming_the_pair() {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().join("custom managed prefix");
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let handoff = paired_handoff_fixture(&bin);
        let receipt = fixture.path().join("tr300-receipt.json");
        let registered = serde_json::json!({
            "provider": {"source": "cargo-dist"},
            "source": {"app_name": "tr300"},
            "install_prefix": root,
            "binaries": ["tr300.exe", "report.exe"]
        });
        std::fs::write(&receipt, registered.to_string()).unwrap();
        let result = handoff.update_managed(&receipt, |prefix| {
            assert_eq!(std::path::Path::new(prefix), root);
            assert!(!bin.join("tr300.exe").exists());
            assert!(!bin.join("report.exe").exists());
            for name in ["tr300.exe", "report.exe"] {
                std::fs::write(bin.join(name), b"unverified candidate").unwrap();
            }
            Err(StrategyError::Runtime("fixture verification failed".into()))
        });
        assert!(matches!(result, Err(StrategyError::Runtime(_))));
        assert_eq!(std::fs::read(bin.join("tr300.exe")).unwrap(), b"old tr300");
        assert_eq!(
            std::fs::read(bin.join("report.exe")).unwrap(),
            b"old report"
        );
    }

    #[cfg(windows)]
    #[test]
    fn managed_update_rejects_an_unrelated_prefix_or_receipt_before_staging() {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().join("managed");
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let receipt = fixture.path().join("receipt.json");
        for (provider, app, prefix) in [
            ("cargo-dist", "tr300", fixture.path()),
            ("other", "tr300", root.as_path()),
            ("cargo-dist", "other", root.as_path()),
        ] {
            let handoff = paired_handoff_fixture(&bin);
            let backup = handoff.backup.clone();
            let contents = serde_json::json!({
                "provider": {"source": provider}, "source": {"app_name": app}, "install_prefix": prefix
            });
            std::fs::write(&receipt, contents.to_string()).unwrap();
            let result =
                handoff.update_managed(&receipt, |_| panic!("unexpected installer launch"));
            assert!(
                matches!(result, Err(StrategyError::Preflight(ref message)) if !message.contains("restored"))
            );
            assert!(!backup.exists());
            assert_eq!(std::fs::read(bin.join("tr300.exe")).unwrap(), b"old tr300");
            assert_eq!(
                std::fs::read(bin.join("report.exe")).unwrap(),
                b"old report"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn managed_update_uses_the_wrapper_receipt_directory() {
        const EXPECTED: &str = "TR300_TEST_EXPECTED_RECEIPT_ROOT";
        if let Some(root) = std::env::var_os(EXPECTED) {
            let path = std::path::Path::new(&root)
                .join("tr300")
                .join("tr300-receipt.json");
            assert_eq!(cargo_dist_receipt_path().as_ref(), Some(&path));
            return;
        }
        let fixture = tempfile::tempdir().unwrap();
        let local = fixture.path().join("LocalAppData");
        let xdg = fixture.path().join("custom config");
        for (config, expected) in [(Some(&xdg), &xdg), (None, &local)] {
            let mut test = std::process::Command::new(std::env::current_exe().unwrap());
            test.args([
                "--exact",
                "update::tests::managed_update_uses_the_wrapper_receipt_directory",
            ])
            .env("LOCALAPPDATA", &local)
            .env_remove("XDG_CONFIG_HOME")
            .env(EXPECTED, expected);
            if let Some(config) = config {
                test.env("XDG_CONFIG_HOME", config);
            }
            let output = test.output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stdout)
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn update_rollback_reports_a_new_unproven_report_without_deleting_it() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join("tr300.exe");
        let report = directory.path().join("report.exe");
        std::fs::write(&original, b"old tr300").unwrap();
        let handoff = WindowsLiveImageHandoff {
            original: original.clone(),
            backup: directory.path().join(".tr300-update-backup-1-2.exe"),
            report: None,
        }
        .rename_live_image()
        .unwrap();
        std::fs::write(&original, b"new tr300").unwrap();
        std::fs::write(&report, b"new unproven report").unwrap();
        let error = handoff.rollback().unwrap_err();
        assert!(error.to_string().contains("Rollback is incomplete"));
        assert_eq!(std::fs::read(&original).unwrap(), b"old tr300");
        assert_eq!(std::fs::read(&report).unwrap(), b"new unproven report");
    }

    #[cfg(windows)]
    #[test]
    fn paired_update_handoff_restores_both_payloads_after_failure() {
        let directory = tempfile::tempdir().unwrap();
        let handoff = paired_handoff_fixture(directory.path())
            .rename_live_image()
            .unwrap();
        assert!(!handoff.original.exists());
        let report = &handoff.report.as_ref().unwrap().0;
        assert!(!report.exists());
        std::fs::write(&handoff.original, b"new tr300").unwrap();
        std::fs::write(report, b"new report").unwrap();
        handoff.rollback().unwrap();
        assert_eq!(std::fs::read(&handoff.original).unwrap(), b"old tr300");
        assert_eq!(std::fs::read(report).unwrap(), b"old report");
    }

    #[cfg(windows)]
    #[test]
    fn paired_update_handoff_restores_report_even_if_tr300_restore_fails() {
        let directory = tempfile::tempdir().unwrap();
        let handoff = paired_handoff_fixture(directory.path())
            .rename_live_image()
            .unwrap();
        std::fs::create_dir(&handoff.original).unwrap();
        assert!(handoff.rollback().is_err());
        assert_eq!(
            std::fs::read(&handoff.report.as_ref().unwrap().0).unwrap(),
            b"old report"
        );
        assert_eq!(std::fs::read(&handoff.backup).unwrap(), b"old tr300");
    }

    #[cfg(windows)]
    #[test]
    fn paired_update_handoff_restores_tr300_when_report_staging_fails() {
        let directory = tempfile::tempdir().unwrap();
        let handoff = paired_handoff_fixture(directory.path());
        std::fs::remove_file(&handoff.report.as_ref().unwrap().0).unwrap();
        assert!(handoff.rename_live_image().is_err());
        assert_eq!(
            std::fs::read(directory.path().join("tr300.exe")).unwrap(),
            b"old tr300"
        );
    }

    #[test]
    fn cleanup_accepts_only_strict_report_backup_names() {
        assert!(is_windows_any_update_backup_name(
            ".tr300-report-update-backup-1-2.exe"
        ));
        for name in [
            "report.exe",
            ".tr300-report-update-backup-x-2.exe",
            ".tr300-report-update-backup-1-2.cmd",
            "../.tr300-report-update-backup-1-2.exe",
        ] {
            assert!(!is_windows_any_update_backup_name(name));
        }
    }

    #[test]
    fn report_verification_requires_the_delegated_tr300_version() {
        assert!(report_version_output_ok("tr300 4.4.0\n", "4.4.0"));
        for output in ["report 4.4.0", "tr300 4.3.12", "other tr300 4.4.0", "tr300"] {
            assert!(!report_version_output_ok(output, "4.4.0"));
        }
    }

    #[test]
    fn report_verification_requires_maintenance_help_without_running_actions() {
        let help = "Usage: tr300 [ACTION] --fast --json --report --install --update --uninstall";
        assert!(report_help_output_ok(help));
        for action in ["[ACTION]", "--install", "--update", "--uninstall"] {
            assert!(!report_help_output_ok(&help.replace(action, "")));
        }
    }

    #[test]
    fn release_asset_urls_pin_the_resolved_tag_without_versioning_the_filename() {
        assert_eq!(
            release_asset_url("4.1.0", MSI_GLOBAL_ASSET),
            "https://github.com/QubeTX/qube-machine-report/releases/download/v4.1.0/tr300-x86_64-pc-windows-msvc.msi"
        );
        assert!(!MSI_GLOBAL_ASSET.contains("4.1.0"));
    }

    #[test]
    fn every_recognized_channel_has_a_non_crossing_strategy() {
        assert_eq!(
            build_strategy_list(InstallChannel::MsiGlobal),
            vec![UpdateStrategy::MsiGlobal]
        );
        assert_eq!(
            build_strategy_list(InstallChannel::Cargo),
            vec![UpdateStrategy::Cargo]
        );
        assert_eq!(
            build_strategy_list(InstallChannel::MacPkg),
            vec![UpdateStrategy::MacPkg]
        );
        assert_eq!(
            build_strategy_list(InstallChannel::PowerShellInstaller),
            vec![UpdateStrategy::InstallerPowerShell]
        );
        assert!(build_strategy_list(InstallChannel::Unknown).is_empty());
    }

    #[test]
    fn cargo_dist_receipt_requires_provider_app_and_matching_prefix() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let exe = bin.join(if cfg!(windows) { "tr300.exe" } else { "tr300" });
        std::fs::write(&exe, b"fixture").unwrap();
        let receipt = serde_json::json!({
            "install_prefix": root.path().to_string_lossy(),
            "provider": {"source": "cargo-dist", "version": "0.31.0"},
            "source": {"app_name": "tr300"}
        });
        assert!(cargo_dist_receipt_matches(&receipt, &exe));

        let wrong_app = serde_json::json!({
            "install_prefix": root.path().to_string_lossy(),
            "provider": {"source": "cargo-dist"},
            "source": {"app_name": "different-app"}
        });
        assert!(!cargo_dist_receipt_matches(&wrong_app, &exe));
    }

    #[test]
    fn mac_pkg_receipt_requires_exact_payload_version_and_file_ownership() {
        let package_info = "\
package-id: com.qubetx.tr300.pkg\n\
version: 4.1.0\n\
volume: /\n\
location: \n";
        let payload = "usr\nusr/local\nusr/local/bin\nusr/local/bin/tr300\n";
        let file_info = "\
volume: /\n\
path: /usr/local/bin/tr300\n\
pkgid: com.qubetx.tr300.pkg\n\
pkg-version: 4.1.0\n";

        assert!(pkg_receipt_metadata_matches(
            package_info,
            payload,
            file_info,
            "4.1.0"
        ));
        assert!(pkg_receipt_metadata_matches(
            &package_info.replace("location: ", "location: /"),
            payload,
            file_info,
            "4.1.0"
        ));
        assert!(!pkg_receipt_metadata_matches(
            package_info,
            payload,
            file_info,
            "4.0.1"
        ));
        assert!(!pkg_receipt_metadata_matches(
            package_info,
            "usr/local/bin/another-tool\n",
            file_info,
            "4.1.0"
        ));
        assert!(!pkg_receipt_metadata_matches(
            package_info,
            payload,
            &file_info.replace("com.qubetx.tr300.pkg", "com.example.shadow"),
            "4.1.0"
        ));
        assert!(!pkg_receipt_metadata_matches(
            &package_info.replace("location: ", "location: Library"),
            payload,
            file_info,
            "4.1.0"
        ));
    }

    #[test]
    fn mac_pkg_origin_requires_product_developer_id_signature_metadata() {
        let details = "\
Identifier=com.qubetx.tr300\n\
Authority=Developer ID Application: ES Development LLC (M9D5379H93)\n\
TeamIdentifier=M9D5379H93\n";
        assert!(mac_signature_metadata_matches(details));
        assert!(!mac_signature_metadata_matches(
            &details.replace("com.qubetx.tr300", "com.example.shadow")
        ));
        assert!(!mac_signature_metadata_matches(
            &details.replace("M9D5379H93", "DIFFERENT1")
        ));
        assert!(!mac_signature_metadata_matches(
            &details.replace("Developer ID Application:", "Apple Development:")
        ));
    }

    #[test]
    fn newest_shared_path_metadata_represents_the_latest_install_intent() {
        use std::time::{Duration, SystemTime};

        let older = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
        let newer = SystemTime::UNIX_EPOCH + Duration::from_secs(20);
        assert_eq!(
            newest_metadata_channel(
                Some(newer),
                Some(older),
                InstallChannel::PowerShellInstaller,
            ),
            InstallChannel::PowerShellInstaller
        );
        assert_eq!(
            newest_metadata_channel(Some(older), Some(newer), InstallChannel::ShellInstaller,),
            InstallChannel::Cargo
        );
        assert_eq!(
            newest_metadata_channel(Some(newer), Some(newer), InstallChannel::ShellInstaller,),
            InstallChannel::Unknown
        );
        assert_eq!(
            newest_metadata_channel(None, Some(newer), InstallChannel::ShellInstaller),
            InstallChannel::Cargo
        );
    }

    #[test]
    fn json_method_maps_to_legacy_taxonomy() {
        assert_eq!(UpdateStrategy::Cargo.json_method(), "cargo");
        assert_eq!(UpdateStrategy::InstallerCurl.json_method(), "installer");
        assert_eq!(UpdateStrategy::InstallerWget.json_method(), "installer");
        assert_eq!(
            UpdateStrategy::InstallerPowerShell.json_method(),
            "installer"
        );
        // New v3.15.0+ MSI/EXE strategies map to "installer" in the legacy
        // `method` field. External consumers wanting the specific installer
        // type should read the precise `strategy` field instead.
        assert_eq!(UpdateStrategy::MsiGlobal.json_method(), "installer");
        assert_eq!(UpdateStrategy::MsiCorporate.json_method(), "installer");
        assert_eq!(UpdateStrategy::ExeGlobal.json_method(), "installer");
        assert_eq!(UpdateStrategy::ExeCorporate.json_method(), "installer");
    }

    #[test]
    fn new_strategies_have_stable_json_ids() {
        // These IDs are part of the public JSON contract; renaming them is a
        // schema break. Keep them in lockstep with the README Self-Update
        // section and docs/architecture-decisions.md.
        assert_eq!(UpdateStrategy::MsiGlobal.json_id(), "msi_global");
        assert_eq!(UpdateStrategy::MsiCorporate.json_id(), "msi_corporate");
        assert_eq!(UpdateStrategy::ExeGlobal.json_id(), "exe_global");
        assert_eq!(UpdateStrategy::ExeCorporate.json_id(), "exe_corporate");
        assert_eq!(UpdateStrategy::MacPkg.json_id(), "mac_pkg");
        // The receipt-backed channel does not change when the transport
        // wrapper disappears from the normal update path.
        assert_eq!(InstallChannel::MacPkg.json_id(), "macos-dmg-pkg");
    }

    #[test]
    fn mac_pkg_recovery_uses_the_direct_versionless_filename() {
        assert_eq!(
            recovery_asset_for_channel(InstallChannel::MacPkg),
            Some("tr300-universal-apple-darwin.pkg")
        );
        assert_eq!(
            release_asset_url("4.2.0", MAC_PKG_ASSET),
            "https://github.com/QubeTX/qube-machine-report/releases/download/v4.2.0/tr300-universal-apple-darwin.pkg"
        );
        assert!(!MAC_PKG_ASSET.contains("4.2.0"));
    }

    #[test]
    fn mac_pkg_signature_requires_installer_identity_and_expected_team() {
        let valid = "Package fixture:\n   Status: signed by a developer certificate issued by Apple for distribution\n   Certificate Chain:\n    1. Developer ID Installer: Emmett Shanahan (M9D5379H93)\n";
        assert!(mac_pkg_signature_metadata_matches(valid));
        assert!(!mac_pkg_signature_metadata_matches(
            &valid.replace("M9D5379H93", "OTHERTEAM1")
        ));
        assert!(!mac_pkg_signature_metadata_matches(&valid.replace(
            "Developer ID Installer:",
            "Developer ID Application:"
        )));
        assert!(!mac_pkg_signature_metadata_matches(&valid.replace(
            "Status: signed by a developer certificate issued by Apple for distribution",
            "Status: no signature"
        )));
    }

    #[test]
    fn new_strategies_have_distinct_labels() {
        // Labels feed into the text-mode "Updating via X..." line.
        // Verify each one is distinct (otherwise users can't tell which
        // installer is being downloaded from text output alone).
        let labels = [
            UpdateStrategy::MsiGlobal.label(),
            UpdateStrategy::MsiCorporate.label(),
            UpdateStrategy::ExeGlobal.label(),
            UpdateStrategy::ExeCorporate.label(),
            UpdateStrategy::Cargo.label(),
            UpdateStrategy::InstallerPowerShell.label(),
            UpdateStrategy::InstallerCurl.label(),
            UpdateStrategy::InstallerWget.label(),
            UpdateStrategy::MacPkg.label(),
        ];
        let unique: std::collections::HashSet<_> = labels.iter().collect();
        assert_eq!(
            unique.len(),
            labels.len(),
            "all strategy labels must be unique"
        );
    }

    #[cfg(windows)]
    #[test]
    fn install_origin_classify_program_files_without_marker_is_unknown() {
        assert_eq!(
            classify_install_path(r"C:\Program Files\tr300\bin\tr300.exe"),
            InstallOrigin::Unknown,
        );
        // Case-insensitive: drive letter or "Program Files" capitalization
        // shouldn't change the verdict.
        assert_eq!(
            classify_install_path(r"c:\PROGRAM FILES\tr300\BIN\tr300.exe"),
            InstallOrigin::Unknown,
        );
    }

    #[cfg(windows)]
    #[test]
    fn install_origin_classify_localappdata_without_marker_is_unknown() {
        assert_eq!(
            classify_install_path(r"C:\Users\alice\AppData\Local\Programs\tr300\bin\tr300.exe"),
            InstallOrigin::Unknown,
        );
    }

    #[cfg(windows)]
    #[test]
    fn install_origin_classify_cargo_bin_is_cargo_or_installer() {
        assert_eq!(
            classify_install_path(r"C:\Users\alice\.cargo\bin\tr300.exe"),
            InstallOrigin::CargoOrInstaller,
        );
    }

    #[cfg(windows)]
    #[test]
    fn install_origin_classify_random_path_is_unknown() {
        assert_eq!(
            classify_install_path(r"D:\portable\tr300\tr300.exe"),
            InstallOrigin::Unknown,
        );
        assert_eq!(
            classify_install_path(r"C:\Users\alice\Downloads\tr300.exe"),
            InstallOrigin::Unknown,
        );
    }

    #[cfg(windows)]
    #[test]
    fn install_origin_json_ids_are_kebab_case() {
        // The JSON id matches the literal registry marker value written by
        // the installers. Keep these in lockstep with wix/main.wxs,
        // wix/corporate.wxs, inno/global.iss, inno/corporate.iss.
        assert_eq!(InstallOrigin::MsiGlobal.json_id(), "msi-global");
        assert_eq!(InstallOrigin::MsiCorporate.json_id(), "msi-corporate");
        assert_eq!(InstallOrigin::ExeGlobal.json_id(), "exe-global");
        assert_eq!(InstallOrigin::ExeCorporate.json_id(), "exe-corporate");
        assert_eq!(
            InstallOrigin::CargoOrInstaller.json_id(),
            "cargo-or-installer"
        );
        assert_eq!(InstallOrigin::Unknown.json_id(), "unknown");
    }

    #[cfg(windows)]
    #[test]
    fn arp_recovery_accepts_msi_without_install_location_but_not_wrong_edition() {
        assert_eq!(
            classify_registered_installer_entry(true, "tr300", "", "MsiExec.exe /I{GUID}", true),
            Some(InstallOrigin::MsiGlobal)
        );
        assert_eq!(
            classify_registered_installer_entry(
                false,
                "tr300 (Corporate Edition)",
                "",
                "MsiExec.exe /I{GUID}",
                true,
            ),
            Some(InstallOrigin::MsiCorporate)
        );
        assert_eq!(
            classify_registered_installer_entry(
                true,
                "tr300 (Corporate Edition)",
                "",
                "MsiExec.exe /I{GUID}",
                true,
            ),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    fn arp_recovery_requires_matching_inno_path() {
        assert_eq!(
            classify_registered_installer_entry(
                true,
                "tr300",
                r"C:\Program Files\tr300\",
                r#""C:\Program Files\tr300\unins000.exe""#,
                false,
            ),
            Some(InstallOrigin::ExeGlobal)
        );
        assert_eq!(
            classify_registered_installer_entry(
                true,
                "tr300",
                r"D:\portable\tr300\",
                r#""D:\portable\tr300\unins000.exe""#,
                false,
            ),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires an installed Corporate package on a disposable runner"]
    fn installed_corporate_package_recovers_its_registered_channel() {
        let exe = std::env::var("TR300_TEST_INSTALLED_COMMAND").unwrap();
        let channel = std::env::var("TR300_TEST_INSTALLED_CHANNEL").unwrap();
        assert_eq!(
            detect_registered_installer(&exe)
                .unwrap()
                .map(InstallOrigin::json_id),
            Some(channel.as_str())
        );
        let exe = std::path::Path::new(&exe);
        assert_eq!(
            crate::migrate::owned_report_sibling(exe).unwrap(),
            Some(exe.with_file_name("report.exe"))
        );
        let unrelated = tempfile::tempdir().unwrap();
        let foreign_bin = unrelated.path().join("bin");
        std::fs::create_dir(&foreign_bin).unwrap();
        std::fs::write(foreign_bin.join("tr300.exe"), []).unwrap();
        assert_eq!(
            detect_registered_installer(foreign_bin.join("tr300.exe").to_str().unwrap()).unwrap(),
            None
        );
    }

    #[test]
    fn test_is_newer_basic() {
        assert!(is_newer("1.0.0", "2.0.0"));
        assert!(is_newer("1.0.0", "1.1.0"));
        assert!(is_newer("1.0.0", "1.0.1"));
        assert!(!is_newer("2.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn test_is_newer_different_lengths() {
        assert!(is_newer("1.0", "1.0.1"));
        assert!(!is_newer("1.0.1", "1.0"));
    }

    #[test]
    fn malformed_versions_are_not_lossily_reinterpreted() {
        assert_eq!(parse_numeric_version("3.18.0"), Some(vec![3, 18, 0]));
        assert_eq!(parse_numeric_version("3.foo.1"), None);
        assert_eq!(parse_numeric_version("3..1"), None);
        assert_eq!(parse_numeric_version(""), None);
        assert!(!is_newer("3.17.0", "3.foo.1"));
        assert!(!is_newer("broken", "3.18.0"));
    }

    #[test]
    fn test_is_newer_major_versions() {
        assert!(is_newer("3.8.0", "4.0.0"));
        assert!(!is_newer("4.0.0", "3.99.99"));
    }

    #[test]
    fn strip_prerelease_metadata_handles_prereleases() {
        // Before v3.15.4 the hand-rolled parser silently dropped the
        // `-rc.1` segment via filter_map, mapping this to [3, 15, 1].
        // Stripping the suffix first gives the correct [3, 15, 2].
        assert_eq!(strip_prerelease_metadata("3.15.2-rc.1"), "3.15.2");
        assert_eq!(strip_prerelease_metadata("3.15.2-alpha.10"), "3.15.2");
    }

    #[test]
    fn strip_prerelease_metadata_handles_build_metadata() {
        assert_eq!(strip_prerelease_metadata("3.15.2+nightly.42"), "3.15.2");
        assert_eq!(strip_prerelease_metadata("3.15.2+sha.abc123"), "3.15.2");
    }

    #[test]
    fn strip_prerelease_metadata_leaves_clean_version_alone() {
        assert_eq!(strip_prerelease_metadata("3.15.2"), "3.15.2");
        assert_eq!(strip_prerelease_metadata("1.0"), "1.0");
        assert_eq!(strip_prerelease_metadata(""), "");
    }

    #[test]
    fn post_install_version_ok_matches_after_stripping() {
        // Exact match — the happy path after a successful in-place upgrade.
        assert!(post_install_version_ok("3.16.0", "3.16.0"));
        // Installed string carries a build-metadata suffix the release tag lacks.
        assert!(post_install_version_ok("3.16.0+sha.abc123", "3.16.0"));
        // Mismatch — installer exited 0 but the file replacement didn't take.
        assert!(!post_install_version_ok("3.15.3", "3.16.0"));
        // Empty installed string (e.g. `--version` output failed to parse).
        assert!(!post_install_version_ok("", "3.16.0"));
    }

    #[test]
    fn checksum_verdict_accepts_match_and_refuses_mismatch() {
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        // Exact match passes.
        assert!(checksum_verdict(hash, hash).is_ok());
        // Case-insensitive match passes (sidecars may be upper/lower case).
        assert!(checksum_verdict(&hash.to_uppercase(), hash).is_ok());
        // A mismatch is REFUSED — this is the load-bearing corruption/asset
        // mismatch guard, so it must never silently pass.
        let err = checksum_verdict("deadbeef", hash).unwrap_err();
        assert!(err.contains("SHA256 mismatch"), "err: {err}");
    }

    #[test]
    fn staged_installers_use_unique_private_directories_and_cleanup() {
        let first = StagedInstaller::new("msi").unwrap();
        let second = StagedInstaller::new("msi").unwrap();
        let first_dir = first.path().parent().unwrap().to_path_buf();
        let second_dir = second.path().parent().unwrap().to_path_buf();

        assert_ne!(first_dir, second_dir);
        assert_eq!(
            first.path().extension().and_then(|ext| ext.to_str()),
            Some("msi")
        );
        std::fs::write(first.path(), b"payload").unwrap();
        assert!(first.path().is_file());

        drop(first);
        assert!(!first_dir.exists());
        drop(second);
        assert!(!second_dir.exists());
    }

    #[test]
    fn windows_msi_command_uses_an_explicit_system_path_not_a_planted_name() {
        let fixture = tempfile::tempdir().unwrap();
        let system_directory = fixture.path().join("Windows").join("System32");
        let planted_directory = fixture.path().join("search-path-plant");
        std::fs::create_dir_all(&system_directory).unwrap();
        std::fs::create_dir_all(&planted_directory).unwrap();

        let trusted = windows_system_executable_path(&system_directory, "msiexec.exe");
        let planted = planted_directory.join("msiexec.exe");
        std::fs::write(&trusted, b"trusted fixture").unwrap();
        std::fs::write(&planted, b"planted fixture").unwrap();

        let installer = fixture.path().join("candidate.msi");
        let command = windows_msi_install_command(&trusted, &installer).unwrap();
        assert!(trusted.is_absolute());
        assert_eq!(command.get_program(), trusted.as_os_str());
        assert_eq!(command.get_current_dir(), Some(system_directory.as_path()));
        assert_ne!(command.get_program(), planted.as_os_str());
        assert_ne!(command.get_program(), std::ffi::OsStr::new("msiexec.exe"));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            vec![
                std::ffi::OsStr::new("/i"),
                installer.as_os_str(),
                std::ffi::OsStr::new("/passive"),
                std::ffi::OsStr::new("/norestart"),
            ]
        );
    }

    #[test]
    fn windows_powershell_command_ignores_planted_launchers_and_preserves_install_context() {
        let fixture = tempfile::tempdir().unwrap();
        let directory = fixture.path().join("WindowsPowerShell").join("v1.0");
        let planted = fixture.path().join("caller-controlled");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::create_dir_all(&planted).unwrap();
        for name in ["powershell.exe", "pwsh.exe"] {
            std::fs::write(planted.join(name), b"hostile launcher").unwrap();
        }
        let launcher = directory.join("powershell.exe");
        let prefix = fixture.path().join("install prefix");
        let script = "$ErrorActionPreference='Stop'; Write-Output 'probe'";
        let command =
            windows_powershell_install_command(&launcher, script, prefix.to_str().unwrap())
                .unwrap();
        assert_eq!(command.get_program(), launcher.as_os_str());
        assert_eq!(command.get_current_dir(), Some(directory.as_path()));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &format!("$env:PSModulePath=[IO.Path]::Combine($PSHOME,'Modules'); {script}")
            ]
            .map(std::ffi::OsStr::new)
        );
        assert!(command
            .get_envs()
            .any(|(name, value)| name == "CARGO_DIST_FORCE_INSTALL_DIR"
                && value == Some(prefix.as_os_str())));
        assert!(command
            .get_envs()
            .any(|(name, value)| name == "TR300_INSTALL_DIR" && value.is_none()));
        assert!(windows_powershell_install_command(
            std::path::Path::new("powershell.exe"),
            script,
            "prefix"
        )
        .is_err());
    }

    #[cfg(windows)]
    #[test]
    fn trusted_windows_powershell_runs_with_a_hostile_search_path() {
        let fixture = tempfile::tempdir().unwrap();
        for name in ["powershell.exe", "pwsh.exe"] {
            std::fs::write(fixture.path().join(name), b"must not execute").unwrap();
        }
        let launcher = trusted_windows_powershell().unwrap();
        assert!(launcher.is_absolute());
        assert!(launcher.starts_with(trusted_windows_system_directory().unwrap()));
        let mut command = windows_powershell_install_command(
            &launcher,
            "[Console]::Write('trusted-launcher-probe')",
            fixture.path().to_str().unwrap(),
        )
        .unwrap();
        command.env("PATH", fixture.path());
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "trusted-launcher-probe"
        );
    }

    #[test]
    fn windows_exe_command_uses_private_staging_directory_not_planted_cwd() {
        let fixture = tempfile::tempdir().unwrap();
        let staging_directory = fixture.path().join("private-staging");
        let planted_directory = fixture.path().join("caller-controlled");
        std::fs::create_dir_all(&staging_directory).unwrap();
        std::fs::create_dir_all(&planted_directory).unwrap();
        let installer = staging_directory.join("installer.exe");
        let planted = planted_directory.join("installer.exe");
        std::fs::write(&installer, b"trusted fixture").unwrap();
        std::fs::write(&planted, b"planted fixture").unwrap();

        let command = windows_exe_install_command(&installer).unwrap();
        assert_eq!(command.get_program(), installer.as_os_str());
        assert_eq!(command.get_current_dir(), Some(staging_directory.as_path()));
        assert_ne!(command.get_current_dir(), Some(planted_directory.as_path()));
        assert_ne!(command.get_program(), planted.as_os_str());
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            vec![
                std::ffi::OsStr::new("/SILENT"),
                std::ffi::OsStr::new("/SUPPRESSMSGBOXES"),
                std::ffi::OsStr::new("/NORESTART"),
                std::ffi::OsStr::new("/RESTARTEXITCODE=3010"),
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn trusted_windows_msiexec_is_the_absolute_native_system_copy() {
        let path = trusted_windows_msiexec_path().unwrap();
        assert!(path.is_absolute());
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("msiexec.exe")
        );
        assert!(
            path.is_file(),
            "missing Windows Installer at {}",
            path.display()
        );

        let command =
            windows_msi_install_command(&path, std::path::Path::new("candidate.msi")).unwrap();
        assert_eq!(command.get_program(), path.as_os_str());
        assert_eq!(command.get_current_dir(), path.parent());
    }

    #[test]
    fn explicit_staging_cleanup_preserves_a_verified_success() {
        let staged = StagedInstaller::new("exe").unwrap();
        let staging_dir = staged.path().parent().unwrap().to_path_buf();
        std::fs::write(staged.path(), b"payload").unwrap();

        assert!(finish_staged_attempt(staged, Ok(())).is_ok());
        assert!(!staging_dir.exists());
    }

    #[test]
    fn endpoint_policy_io_errors_are_classified_conservatively() {
        assert!(likely_endpoint_policy_error(&std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "blocked"
        )));
        assert!(likely_endpoint_policy_error(
            &std::io::Error::from_raw_os_error(225)
        ));
        assert!(!likely_endpoint_policy_error(&std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "bad payload"
        )));
    }

    #[test]
    fn endpoint_policy_block_stops_fallback_chain() {
        let strategies = [UpdateStrategy::Cargo, UpdateStrategy::InstallerCurl];
        let mut calls = 0;
        let failure = execute_update_with("4.0.0", &strategies, |_strategy, _latest| {
            calls += 1;
            Err(StrategyError::PolicyBlocked(
                "simulated endpoint policy block".to_string(),
            ))
        })
        .expect_err("a policy block must fail the update");

        assert_eq!(calls, 1, "no second write strategy should be attempted");
        assert_eq!(failure.attempts.len(), 1);
        assert_eq!(failure.attempts[0].kind, AttemptKind::Blocked);
        assert!(failure.attempts[0].message.contains("endpoint policy"));

        let payload =
            update_failure_payload("3.17.0", "4.0.0", &failure, InstallChannel::MsiGlobal);
        assert_eq!(payload["success"], false);
        assert_eq!(payload["attempts"][0]["result"], "blocked");
        assert_eq!(payload["manual_install_url"], MANUAL_INSTALL_URL);
        assert_eq!(payload["official_releases_url"], RELEASES_PAGE);
        assert_eq!(
            payload["exact_installer_url"],
            release_asset_url("4.0.0", native_asset(MSI_GLOBAL_ASSET))
        );
    }

    #[test]
    fn ordinary_update_failure_has_manual_url_without_policy_specific_url() {
        let failure = UpdateFailure {
            attempts: vec![AttemptRecord {
                strategy: UpdateStrategy::Cargo,
                kind: AttemptKind::Failed,
                message: "simulated ordinary failure".to_string(),
            }],
        };
        let payload = update_failure_payload("3.17.0", "4.0.0", &failure, InstallChannel::Cargo);
        assert_eq!(payload["attempts"][0]["result"], "failed");
        assert_eq!(payload["manual_install_url"], MANUAL_INSTALL_URL);
        assert!(payload.get("official_releases_url").is_none());
        assert!(payload.get("exact_installer_url").is_none());
    }

    #[test]
    fn unknown_channel_failure_explains_safe_no_mutation() {
        let failure = UpdateFailure { attempts: vec![] };
        let payload = update_failure_payload("3.17.0", "4.0.0", &failure, InstallChannel::Unknown);
        assert!(payload["message"]
            .as_str()
            .unwrap()
            .contains("not attempted"));
        assert_eq!(payload["attempts"], serde_json::json!([]));
        assert!(payload.get("exact_installer_url").is_none());
    }

    #[test]
    fn http_status_message_explains_rate_limit() {
        // 403 with the rate-limit-exhausted header → the explicit message.
        assert!(http_status_message(403, Some("0")).contains("rate limit"));
        // 403 without the exhausted header → generic HTTP message.
        assert!(http_status_message(403, None).contains("HTTP 403"));
        // Other error codes → generic HTTP message.
        assert!(http_status_message(500, None).contains("HTTP 500"));
    }

    #[test]
    fn post_install_version_ok_drives_cargo_verify_logic() {
        // The cargo-path verify (verify_cargo_post_install) treats a matching
        // re-exec version as success and a stale one as fall-through; the
        // decision is post_install_version_ok, re-pinned here for the cargo
        // path specifically (crates.io lag → installed stays old).
        assert!(post_install_version_ok("3.16.0", "3.16.0"));
        assert!(!post_install_version_ok("3.15.3", "3.16.0"));
    }

    #[test]
    fn is_newer_treats_prerelease_of_higher_triple_as_newer() {
        // Stable user on 3.15.1, prerelease of 3.15.2 published. The
        // pre-v3.15.4 parser said both were [3, 15, 1] (the `2-rc`
        // segment failed to parse, the trailing `1` survived).
        // Correct semver intent: 3.15.2-rc.1 is "approaching 3.15.2"
        // and IS newer than 3.15.1.
        assert!(is_newer("3.15.1", "3.15.2-rc.1"));
    }

    #[test]
    fn is_newer_treats_stable_as_newer_than_prerelease_of_same_triple() {
        // User on 3.15.2-rc.1 (manually installed prerelease), stable
        // 3.15.2 lands. Per semver, the stable IS newer than its own
        // prerelease. Pre-v3.15.4 parser said both were equal,
        // stranding the user.
        assert!(is_newer("3.15.2-rc.1", "3.15.2"));
    }

    #[test]
    fn is_newer_treats_two_prereleases_of_same_triple_as_equal() {
        // Theoretical case — GitHub /releases/latest filters prereleases
        // out so we shouldn't see this in practice. The conservative
        // "equal → not newer" verdict means tr300 reports "already on
        // latest" and the user can manually pick.
        assert!(!is_newer("3.15.2-rc.1", "3.15.2-rc.2"));
    }

    #[test]
    fn is_newer_handles_build_metadata_as_equal_when_triples_match() {
        // Build metadata MUST be ignored per semver §10. Stripping
        // it before comparison achieves this.
        assert!(!is_newer("3.15.2", "3.15.2+sha.deadbeef"));
        assert!(!is_newer("3.15.2+nightly.41", "3.15.2+nightly.42"));
    }

    #[test]
    fn parse_sha256_sidecar_accepts_cargo_dist_format() {
        // cargo-dist publishes lines like:
        //   "<hex>  *<filename>"  (two spaces, asterisk-prefixed name)
        // (per the parallel implementation in
        // .github/workflows/windows-installers.yml:215-220).
        let line = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789  *tr300-x86_64-pc-windows-msvc.msi";
        assert_eq!(
            parse_sha256_sidecar(line).as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"),
        );
    }

    #[test]
    fn parse_sha256_sidecar_accepts_no_asterisk_variant() {
        // Some sha256sum invocations omit the asterisk binary-mode
        // marker — accept either form.
        let line = "1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef tr300.msi";
        assert_eq!(
            parse_sha256_sidecar(line).as_deref(),
            Some("1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef"),
        );
    }

    #[test]
    fn parse_sha256_sidecar_normalizes_to_lowercase() {
        let line = "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  *foo.msi";
        assert_eq!(
            parse_sha256_sidecar(line).as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"),
        );
    }

    #[test]
    fn parse_sha256_sidecar_rejects_wrong_length() {
        // Too short.
        assert_eq!(parse_sha256_sidecar("abcdef  *foo.msi"), None);
        // Too long.
        let too_long = format!("{}0  *foo.msi", "a".repeat(64));
        assert_eq!(parse_sha256_sidecar(&too_long), None);
        // Empty.
        assert_eq!(parse_sha256_sidecar(""), None);
    }

    #[test]
    fn parse_sha256_sidecar_rejects_non_hex_chars() {
        // 64 chars but `g` is not a hex digit.
        let bad = format!("{}  *foo.msi", "g".repeat(64));
        assert_eq!(parse_sha256_sidecar(&bad), None);
    }

    #[test]
    fn compute_sha256_matches_known_value() {
        // Empty file → known SHA256 of the empty input.
        let dir = std::env::temp_dir().join(format!("tr300-update-tests-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("empty.bin");
        std::fs::write(&path, b"").unwrap();
        let hash = compute_sha256(&path).unwrap();
        assert_eq!(
            hash,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn windows_live_image_cleanup_accepts_only_private_sibling_names() {
        assert!(is_windows_update_backup_name(
            ".tr300-update-backup-123-456.exe"
        ));
        assert!(!is_windows_update_backup_name("tr300.exe"));
        assert!(!is_windows_update_backup_name(
            ".tr300-update-backup-123-456.dll"
        ));
        assert!(!is_windows_update_backup_name(
            "other-update-backup-123-456.exe"
        ));
        assert!(!is_windows_update_backup_name(
            ".tr300-update-backup--456.exe"
        ));
        assert!(!is_windows_update_backup_name(
            ".tr300-update-backup-123-other.exe"
        ));
    }

    #[test]
    fn elevated_worker_accepts_only_plain_three_part_release_versions() {
        assert!(is_worker_release_version("4.1.3"));
        assert!(is_worker_release_version("10.20.300"));
        assert!(!is_worker_release_version("4.1"));
        assert!(!is_worker_release_version("v4.1.3"));
        assert!(!is_worker_release_version("4.1.3-rc.1"));
        assert!(!is_worker_release_version(
            "4.1.3 --update-strategy exe_global"
        ));
    }

    #[test]
    fn elevated_worker_quotes_windows_paths_without_changing_argument_boundaries() {
        assert_eq!(
            windows_quote_command_arg(r"C:\Program Files\tr300\bin\.tr300-update-backup-12-34.exe"),
            r#""C:\Program Files\tr300\bin\.tr300-update-backup-12-34.exe""#
        );
        assert_eq!(windows_quote_command_arg("msi_global"), "msi_global");
        assert_eq!(windows_quote_command_arg(""), r#""""#);
        assert_eq!(windows_quote_command_arg(r#"a\"b"#), r#""a\\\"b""#);
    }

    #[test]
    fn elevated_worker_uses_trusted_product_directory_not_caller_cwd() {
        let fixture = tempfile::tempdir().unwrap();
        let product_directory = fixture
            .path()
            .join("Program Files")
            .join("tr300")
            .join("bin");
        let planted_directory = fixture.path().join("caller-controlled");
        std::fs::create_dir_all(&product_directory).unwrap();
        std::fs::create_dir_all(&planted_directory).unwrap();
        let current_exe = product_directory.join("tr300.exe");

        let directory = windows_elevated_worker_directory(&current_exe).unwrap();
        assert_eq!(directory, product_directory);
        assert_ne!(directory, planted_directory);
        assert!(windows_elevated_worker_directory(std::path::Path::new("tr300.exe")).is_err());
        assert!(windows_elevated_worker_directory(&product_directory.join("other.exe")).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn elevated_worker_accepts_only_global_strategy_ids() {
        assert_eq!(
            UpdateStrategy::from_global_worker_id("msi_global"),
            Some(UpdateStrategy::MsiGlobal)
        );
        assert_eq!(
            UpdateStrategy::from_global_worker_id("exe_global"),
            Some(UpdateStrategy::ExeGlobal)
        );
        assert_eq!(UpdateStrategy::from_global_worker_id("msi_corporate"), None);
        assert_eq!(UpdateStrategy::from_global_worker_id("cargo"), None);
    }

    #[cfg(windows)]
    #[test]
    fn elevated_worker_backup_must_be_unused_private_absolute_sibling() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "tr300-worker-path-tests-{}-{nonce}",
            std::process::id()
        ));
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let original = dir.join("tr300.exe");
        std::fs::write(&original, b"fixture").unwrap();
        let valid = dir.join(".tr300-update-backup-123-456.exe");
        assert!(validate_windows_update_backup(&original, &valid).is_ok());
        assert!(validate_windows_update_backup(
            &original,
            std::path::Path::new(".tr300-update-backup-123-456.exe")
        )
        .is_err());
        assert!(validate_windows_update_backup(&original, &dir.join("arbitrary.exe")).is_err());
        assert!(validate_windows_update_backup(
            &original,
            &other.join(".tr300-update-backup-123-456.exe")
        )
        .is_err());
        std::fs::write(&valid, b"occupied").unwrap();
        assert!(validate_windows_update_backup(&original, &valid).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
