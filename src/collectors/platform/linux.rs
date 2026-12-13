//! Linux-specific information collectors

use super::{CollectMode, PlatformInfo};
use crate::collectors::command::{run_system_stdout, run_system_stdout_no_args, CommandTimeout};
use std::env;
use std::fs;
use std::path::Path;

/// Collect Linux-specific information
/// Linux is already fast (reads /proc, env vars) — minimal skips in fast mode.
pub fn collect(mode: CollectMode) -> PlatformInfo {
    let hardware_details = get_hardware_details(mode, crate::is_elevated());
    let (gpu_readings, gpu_temp_celsius) =
        crate::gpu::linux::collect(crate::gpu::Depth::Summary(mode));

    PlatformInfo {
        os_build: None,
        desktop_environment: detect_desktop_environment(),
        display_server: detect_display_server(),
        boot_mode: if mode == CollectMode::Fast {
            None
        } else {
            detect_boot_mode()
        },
        virtualization: detect_virtualization(mode),
        windows_edition: None,
        macos_codename: None,
        gpus: gpu_readings.iter().map(|gpu| gpu.name.clone()).collect(),
        gpu_readings,
        architecture: get_architecture(),
        machine_model: get_machine_model(),
        cpu_core_topology: None,
        terminal: get_terminal(),
        shell: get_shell(),
        display_resolution: if mode == CollectMode::Fast {
            None
        } else {
            get_display_resolution()
        }, // xrandr subprocess
        battery: get_battery(), // Fast: reads /sys
        cpu_temp_celsius: get_cpu_temp_celsius(),
        gpu_temp_celsius,
        zfs_health: if mode == CollectMode::Fast {
            None
        } else {
            get_zfs_health()
        },
        motherboard: hardware_details.motherboard,
        bios: hardware_details.bios,
        ram_slots: hardware_details.ram_slots,
        locale: get_locale(), // Fast: reads env var
        encryption: if mode == CollectMode::Full {
            get_root_encryption()
        } else {
            None
        },
        elevation_unlocks_more: hardware_details.elevation_unlocks_more,
    }
}

/// Detect the desktop environment
fn detect_desktop_environment() -> Option<String> {
    // Check XDG_CURRENT_DESKTOP first
    if let Ok(de) = env::var("XDG_CURRENT_DESKTOP") {
        if !de.trim().is_empty() {
            return Some(de.trim().to_string());
        }
    }

    // Check DESKTOP_SESSION
    if let Ok(session) = env::var("DESKTOP_SESSION") {
        if !session.trim().is_empty() {
            return Some(session.trim().to_string());
        }
    }

    // Check for specific environment variables
    if env::var("GNOME_DESKTOP_SESSION_ID").is_ok() {
        return Some("GNOME".to_string());
    }

    if env::var("KDE_FULL_SESSION").is_ok() {
        return Some("KDE".to_string());
    }

    None
}

/// Detect the display server (X11 or Wayland)
fn detect_display_server() -> Option<String> {
    if let Ok(session_type) = env::var("XDG_SESSION_TYPE") {
        let session_type = session_type.to_ascii_lowercase();
        if matches!(session_type.as_str(), "x11" | "wayland") {
            return Some(session_type);
        }
    }

    if env::var("WAYLAND_DISPLAY").is_ok() {
        return Some("wayland".to_string());
    }

    if env::var("DISPLAY").is_ok() {
        return Some("x11".to_string());
    }

    None
}

/// Detect boot mode (UEFI or Legacy BIOS)
fn detect_boot_mode() -> Option<String> {
    if Path::new("/sys/firmware/efi").exists() {
        Some("UEFI".to_string())
    } else if sysinfo::System::cpu_arch()
        .as_deref()
        .is_some_and(|arch| matches!(arch, "x86" | "x86_64"))
    {
        Some("Legacy BIOS".to_string())
    } else {
        None
    }
}

/// Detect if running in a virtual machine
fn detect_virtualization(mode: CollectMode) -> Option<String> {
    if let Ok(osrelease) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        let lower = osrelease.to_lowercase();
        if lower.contains("microsoft-standard-wsl2") {
            return Some("WSL2".to_string());
        }
        if lower.contains("microsoft") {
            return Some("WSL".to_string());
        }
    }

    if Path::new("/.dockerenv").exists() {
        return Some("Docker".to_string());
    }
    if Path::new("/run/.containerenv").exists() || Path::new("/.containerenv").exists() {
        return Some("Podman".to_string());
    }
    if let Ok(container) = env::var("container") {
        if !container.is_empty() {
            return Some(container);
        }
    }
    if let Ok(cgroup) = fs::read_to_string("/proc/1/cgroup") {
        let lower = cgroup.to_lowercase();
        for (needle, label) in [
            ("docker", "Docker"),
            ("libpod", "Podman"),
            ("kubepods", "Kubernetes"),
            ("lxc", "LXC"),
            ("machine.slice", "systemd-nspawn"),
        ] {
            if lower.contains(needle) {
                return Some(label.to_string());
            }
        }
    }

    // Check /sys/class/dmi/id/product_name
    if let Ok(product) = fs::read_to_string("/sys/class/dmi/id/product_name") {
        let product = product.trim().to_lowercase();
        if product.contains("virtualbox") {
            return Some("VirtualBox".to_string());
        }
        if product.contains("vmware") {
            return Some("VMware".to_string());
        }
        if product.contains("qemu") || product.contains("kvm") {
            return Some("QEMU/KVM".to_string());
        }
        if product.contains("hyper-v") {
            return Some("Hyper-V".to_string());
        }
        if product.contains("amazon") {
            return Some("Amazon EC2".to_string());
        }
        if product.contains("google") {
            return Some("Google Compute Engine".to_string());
        }
    }

    if let Ok(vendor) = fs::read_to_string("/sys/class/dmi/id/sys_vendor") {
        let vendor = vendor.trim().to_lowercase();
        if vendor.contains("amazon") {
            return Some("Amazon EC2".to_string());
        }
        if vendor.contains("microsoft") {
            return Some("Hyper-V/Azure".to_string());
        }
        if vendor.contains("google") {
            return Some("Google Compute Engine".to_string());
        }
    }

    // Check /proc/cpuinfo for hypervisor flag
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        if cpuinfo.contains("hypervisor") {
            return Some("Virtual Machine".to_string());
        }
    }

    if mode == CollectMode::Full {
        if let Some(value) = run_system_stdout(
            "systemd-detect-virt",
            std::iter::empty::<&str>(),
            CommandTimeout::Normal,
        ) {
            let value = value.trim();
            if !value.is_empty() && value != "none" {
                return Some(value.to_string());
            }
        }
    }

    None
}

/// Extract a GPU name from one `lspci` line.
///
/// Matches on the PCI **class** field (left of the first `": "`) — e.g.
/// `"VGA compatible controller"`, `"3D controller"`, `"Display controller"` —
/// rather than the whole line, so a non-GPU device whose *name* merely contains
/// "display" (e.g. an HDMI "Display Audio" controller) isn't misdetected as a
/// GPU. Splitting on the *first* `": "` is correct for default `lspci` output:
/// the bus address (`00:02.0`) contains a colon but never a colon-space, so the
/// first `": "` is always the class/device separator. Pure + testable.
pub(crate) fn parse_lspci_gpu_line(line: &str) -> Option<String> {
    let (class_part, device) = line.split_once(": ")?;
    let class = class_part.to_lowercase();
    if class.contains("vga")
        || class.contains("3d controller")
        || class.contains("display controller")
    {
        let name = device.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    None
}

pub(crate) fn raspberry_pi_gpu_from_compatible(compatible: &[u8]) -> Option<String> {
    let compatible = String::from_utf8_lossy(compatible);
    if compatible.contains("brcm,bcm2712") {
        Some("Broadcom VideoCore VII (V3D)".to_string())
    } else if compatible.contains("brcm,bcm2711") {
        Some("Broadcom VideoCore VI (V3D)".to_string())
    } else if compatible.contains("brcm,bcm2837") {
        Some("Broadcom VideoCore IV".to_string())
    } else {
        None
    }
}

/// Get system architecture
fn get_architecture() -> Option<String> {
    sysinfo::System::cpu_arch().or_else(|| {
        run_system_stdout("uname", ["-m"], CommandTimeout::Normal)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

fn get_machine_model() -> Option<String> {
    for path in [
        "/sys/firmware/devicetree/base/model",
        "/sys/class/dmi/id/product_name",
    ] {
        if let Ok(model) = fs::read_to_string(path) {
            let model = model.trim_matches(char::from(0)).trim();
            if !model.is_empty() && !is_placeholder(model) {
                return Some(model.to_string());
            }
        }
    }
    None
}

fn is_placeholder(value: &str) -> bool {
    let value = value.trim().to_ascii_lowercase();
    value.is_empty()
        || value.contains("to be filled")
        || value == "default string"
        || value == "system product name"
        || value == "system manufacturer"
        || value == "not specified"
        || value == "none"
}

/// Get terminal emulator name
fn get_terminal() -> Option<String> {
    for (var, label) in [
        ("KITTY_WINDOW_ID", "kitty"),
        ("WEZTERM_PANE", "WezTerm"),
        ("GHOSTTY_RESOURCES_DIR", "Ghostty"),
        ("ALACRITTY_LOG", "Alacritty"),
        ("KONSOLE_VERSION", "Konsole"),
        ("FOOT_PID", "foot"),
        ("TILIX_ID", "Tilix"),
        ("WT_SESSION", "Windows Terminal"),
    ] {
        if env::var(var).is_ok() {
            return Some(label.to_string());
        }
    }

    // Check TERM_PROGRAM first
    if let Ok(term) = env::var("TERM_PROGRAM") {
        if !term.trim().is_empty() {
            return Some(term.trim().to_string());
        }
    }

    // Check common terminal env vars
    if let Ok(term) = env::var("TERMINAL") {
        if !term.trim().is_empty() {
            return Some(term.trim().to_string());
        }
    }

    let pid = std::process::id();
    terminal_from_proc(Path::new("/proc"), pid).unwrap_or_else(|()| detect_terminal_from_ps(pid))
}

/// Get shell name and version
fn get_shell() -> Option<String> {
    let shell_path = env::var("SHELL").ok()?;
    let shell_name = Path::new(&shell_path)
        .file_name()?
        .to_string_lossy()
        .to_string();

    // Version probes use the configured protected shell with startup hooks disabled.
    let version_args: Option<&[&str]> = match shell_name.as_str() {
        "bash" => Some(&["--version", "-p"]),
        "zsh" => Some(&["-f", "--version"]),
        "fish" => Some(&["--no-config", "--version"]),
        _ => None,
    };
    let version_output = Path::new(&shell_path)
        .is_absolute()
        .then_some(version_args)
        .flatten()
        .and_then(|args| {
            crate::collectors::command::run_system_output(&shell_path, args, CommandTimeout::Normal)
        });

    if let Some(output) = version_output {
        let version_str = String::from_utf8_lossy(&output.stdout);
        if let Some(line) = version_str.lines().next() {
            // Extract version number
            for word in line.split_whitespace() {
                if word
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false)
                {
                    // Take just the version number part
                    let version: String = word
                        .chars()
                        .take_while(|c| c.is_ascii_digit() || *c == '.')
                        .collect();
                    if !version.is_empty() {
                        return Some(format!("{} {}", shell_name, version));
                    }
                }
            }
        }
    }

    Some(shell_name)
}

/// Get display resolution
fn get_display_resolution() -> Option<String> {
    // Try xrandr for X11
    if let Some(stdout) = run_system_stdout("xrandr", ["--current"], CommandTimeout::Slow) {
        for line in stdout.lines() {
            if line.contains(" connected") && line.contains('x') {
                // Find resolution pattern like "1920x1080+0+0"
                for word in line.split_whitespace() {
                    if word.contains('x')
                        && word
                            .chars()
                            .next()
                            .map(|c| c.is_ascii_digit())
                            .unwrap_or(false)
                    {
                        // Extract just the resolution part
                        let res: String = word
                            .chars()
                            .take_while(|c| c.is_ascii_digit() || *c == 'x')
                            .collect();
                        if res.contains('x') {
                            return Some(res);
                        }
                    }
                }
            }
        }
    }

    // Try wlr-randr for Wayland
    if let Some(stdout) = run_system_stdout_no_args("wlr-randr", CommandTimeout::Slow) {
        for line in stdout.lines() {
            if line.contains("current") {
                // Find resolution pattern
                for word in line.split_whitespace() {
                    if word.contains('x')
                        && word
                            .chars()
                            .next()
                            .map(|c| c.is_ascii_digit())
                            .unwrap_or(false)
                    {
                        return Some(word.to_string());
                    }
                }
            }
        }
    }

    None
}

/// Get battery status
fn get_battery() -> Option<String> {
    get_battery_in(Path::new("/sys/class/power_supply"))
}

/// Select and summarize the most plausible *system* battery under a
/// power_supply-class directory.
///
/// Hardening over the v3.14.0 type-only walk, which admitted phantom
/// supplies:
/// - `scope == "Device"` nodes are per-device batteries (wireless mice,
///   gamepads, HID peripherals), never the system pack. The old type-only walk
///   could admit this class of supply as a bogus laptop-style BATTERY row on a
///   headless SBC; the exact source of the historical report remains unproven.
/// - Capacity-only gauges with no measurement file (voltage/current/power)
///   are rejected by this conservative policy because the percentage cannot
///   be corroborated. Linux drivers may omit unsupported attributes, so this
///   can intentionally hide a legitimate capacity-only pack until physical
///   hardware evidence supports a narrower rule.
/// - `capacity` is cross-checked against available energy/charge live/full
///   pairs so a stale percentage cannot masquerade as a live reading.
/// - `read_dir` order is unspecified; candidates are sorted with `BAT*`
///   packs first so multi-supply selection is deterministic across boots.
fn get_battery_in(dir: &Path) -> Option<String> {
    let mut candidates: Vec<(bool, String)> = Vec::new();
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let supply_type = fs::read_to_string(dir.join(&name).join("type")).unwrap_or_default();
        if !supply_type.trim().eq_ignore_ascii_case("Battery") {
            continue;
        }
        candidates.push((name.to_ascii_uppercase().starts_with("BAT"), name));
    }
    // `BAT*`-named packs first, then everything else; each group alphabetical.
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    candidates
        .into_iter()
        .map(|(_, name)| dir.join(name))
        .find_map(|base| {
            is_plausible_system_battery(&base)
                .then(|| battery_summary_from_path(&base))
                .flatten()
        })
}

/// Eligibility gate for one power_supply node: scope, presence, measurement
/// corroboration, and capacity cross-validation. Absence of optional files
/// (scope/present) stays acceptable — mainline x86 batteries often omit them —
/// but positive contradicting evidence always rejects.
fn is_plausible_system_battery(base: &Path) -> bool {
    if fs::read_to_string(base.join("scope"))
        .map(|s| s.trim().eq_ignore_ascii_case("Device"))
        .unwrap_or(false)
    {
        return false;
    }
    if read_u64_from_file(base.join("present")) == Some(0) {
        return false;
    }
    // The power_supply ABI permits signed current/power readings (negative is
    // commonly used for discharge direction), while voltage/charge/energy
    // remain nonnegative quantities. Several mainline drivers expose only the
    // averaged form of a measurement. Any well-formed live reading, including
    // zero, corroborates the gauge within those type constraints.
    let nonnegative_measurement = [
        "voltage_now",
        "voltage_avg",
        "charge_now",
        "charge_avg",
        "energy_now",
        "energy_avg",
    ]
    .iter()
    .any(|attr| read_u64_from_file(base.join(attr)).is_some());
    let signed_flow = ["current_now", "current_avg", "power_now", "power_avg"]
        .iter()
        .any(|attr| read_i64_from_file(base.join(attr)).is_some());
    if !nonnegative_measurement && !signed_flow {
        return false;
    }
    // Cross-validate capacity against a charge/energy ratio from one unit
    // family when both exist. A disagreement beyond tolerance means stale or
    // mismatched data — reject rather than guess which side lies.
    let Some(capacity) = read_u64_from_file(base.join("capacity")) else {
        return true;
    };
    for (now_attr, full_attr) in [
        ("energy_now", "energy_full"),
        ("energy_avg", "energy_full"),
        ("charge_now", "charge_full"),
        ("charge_avg", "charge_full"),
    ] {
        if let (Some(now), Some(full)) = (
            read_u64_from_file(base.join(now_attr)),
            read_u64_from_file(base.join(full_attr)),
        ) {
            if full == 0 {
                return false;
            }
            let computed = (now.min(full) as f64 / full as f64 * 100.0).round() as u64;
            return computed.abs_diff(capacity) <= 20;
        }
    }
    true
}

// ── Thermal collection ──────────────────────────────────────────────
//
// Pure sysfs reads (microseconds) — safe for auto-run fast mode. CPU
// temperature prefers hwmon drivers that expose the package/die sensor
// (coretemp on Intel, k10temp/zenpower on AMD, cpu_thermal/soc_thermal on
// ARM SBCs such as the Raspberry Pi), then falls back to a cpu/soc-labeled
// thermal zone. GPU temperature reads amdgpu/nouveau/nvidia hwmon devices.

/// A reading is trusted only inside the physical plausibility window.
/// Sensor faults report absurd values; absence is better than nonsense.
fn plausible_temp(celsius: f64) -> bool {
    celsius.is_finite() && (-20.0..150.0).contains(&celsius)
}

fn get_cpu_temp_celsius() -> Option<f64> {
    let sys_root = Path::new("/sys");
    hwmon_cpu_temp_in(&sys_root.join("class/hwmon"))
        .or_else(|| thermal_zone_cpu_temp_in(&sys_root.join("class/thermal")))
}

/// Scan one hwmon device's tempN inputs. Returns `(priority, celsius)`:
/// priority 0 for an explicitly labeled package/die sensor, 1 for any other
/// available input. Within a priority, the hottest plausible healthy sensor
/// wins so directory/channel enumeration order cannot affect the result.
fn cpu_temp_in_dir(dir: &Path) -> Option<(u8, f64)> {
    let mut best: Option<(u8, f64)> = None;
    for (_, label, celsius) in hwmon_temperatures(dir) {
        let package_hit =
            label.contains("package") || matches!(label.as_str(), "tdie" | "tctl" | "cpu");
        let candidate = (u8::from(!package_hit), celsius);
        if best.is_none_or(|current| {
            candidate.0 < current.0 || (candidate.0 == current.0 && candidate.1 > current.1)
        }) {
            best = Some(candidate);
        }
    }
    best
}

/// Return one sample of every valid temperature channel, in channel order.
pub(crate) fn hwmon_temperatures(dir: &Path) -> Vec<(u32, String, f64)> {
    let mut channels: Vec<u32> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let number = name.strip_prefix("temp")?.strip_suffix("_input")?;
            if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            let channel = number.parse::<u32>().ok()?;
            (channel > 0).then_some(channel)
        })
        .collect();
    channels.sort_unstable();
    channels.dedup();
    let mut readings = Vec::new();
    for n in channels {
        if hwmon_temp_channel_faulted(dir, n) {
            continue;
        }
        let Some(milli) = read_i64_from_file(dir.join(format!("temp{n}_input"))) else {
            continue;
        };
        let celsius = milli as f64 / 1000.0;
        if !plausible_temp(celsius) {
            continue;
        }
        let label = fs::read_to_string(dir.join(format!("temp{n}_label")))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        readings.push((n, label, celsius));
    }
    readings
}

/// A present fault attribute must explicitly say zero. Malformed or
/// unreadable fault state is treated conservatively as a bad channel.
fn hwmon_temp_channel_faulted(dir: &Path, n: u32) -> bool {
    match fs::read_to_string(dir.join(format!("temp{n}_fault"))) {
        Ok(value) => value.trim().parse::<i64>() != Ok(0),
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    }
}

fn hwmon_cpu_temp_in(hwmon_root: &Path) -> Option<f64> {
    const CPU_HWMON_NAMES: [&str; 5] = [
        "coretemp",
        "k10temp",
        "zenpower",
        "cpu_thermal",
        "soc_thermal",
    ];
    let mut best: Option<(u8, f64)> = None;
    for entry in fs::read_dir(hwmon_root).ok()?.flatten() {
        let name = fs::read_to_string(entry.path().join("name"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !CPU_HWMON_NAMES.contains(&name.as_str()) {
            continue;
        }
        if let Some(candidate) = cpu_temp_in_dir(&entry.path()) {
            if best.is_none_or(|current| {
                candidate.0 < current.0 || (candidate.0 == current.0 && candidate.1 > current.1)
            }) {
                best = Some(candidate);
            }
        }
    }
    best.map(|(_, t)| t)
}

fn thermal_zone_cpu_temp_in(thermal_root: &Path) -> Option<f64> {
    let mut zones: Vec<String> = fs::read_dir(thermal_root)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("thermal_zone"))
        .collect();
    zones.sort();
    let mut best: Option<f64> = None;
    for zone in zones {
        let dir = thermal_root.join(&zone);
        let zone_type = fs::read_to_string(dir.join("type"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        // x86_pkg_temp is the kernel's package-temp zone; cpu/soc cover the
        // SBC device-tree zones (Raspberry Pi exposes `cpu_thermal` here).
        let is_cpu =
            zone_type.contains("cpu") || zone_type.contains("soc") || zone_type == "x86_pkg_temp";
        if !is_cpu {
            continue;
        }
        if let Some(milli) = read_i64_from_file(dir.join("temp")) {
            let celsius = milli as f64 / 1000.0;
            if plausible_temp(celsius) && best.is_none_or(|current| celsius > current) {
                best = Some(celsius);
            }
        }
    }
    best
}

#[cfg(test)]
fn get_gpu_temp_celsius_in_hwmons(hwmon_root: &Path) -> Option<f64> {
    crate::gpu::linux::TemperatureSnapshot::default().legacy_hottest(hwmon_root, false)
}

/// Get system locale
fn get_locale() -> Option<String> {
    for var in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(value) = env::var(var) {
            if value.trim().is_empty() {
                continue;
            }
            return Some(value.trim().to_string());
        }
    }

    // Try locale command
    if let Some(stdout) = run_system_stdout_no_args("locale", CommandTimeout::Normal) {
        for line in stdout.lines() {
            if line.starts_with("LANG=") {
                let lang = line
                    .strip_prefix("LANG=")
                    .unwrap_or("")
                    .trim_matches(['\"', '\'']);
                if !lang.is_empty() {
                    return Some(lang.to_string());
                }
            }
        }
    }

    None
}

// Read only the current process and up to eight ancestors. A complete walk
// without a match needs no ps fallback. Restricted procfs or an exiting
// parent can make the walk incomplete, in which case keep the old probe.
fn terminal_from_proc(root: &Path, mut pid: u32) -> Result<Option<String>, ()> {
    for depth in 0..=8 {
        let stat = fs::read_to_string(root.join(pid.to_string()).join("stat")).map_err(|_| ())?;
        // proc_pid_stat(5): comm may itself contain spaces and parentheses.
        let (number, rest) = stat.split_once(" (").ok_or(())?;
        let (name, fields) = rest.rsplit_once(") ").ok_or(())?;
        if number.parse::<u32>() != Ok(pid) {
            return Err(());
        }
        if depth != 0 {
            if let Some(label) = terminal_label_from_process(name) {
                return Ok(Some(label));
            }
        }
        let parent = fields
            .split_whitespace()
            .nth(1)
            .ok_or(())?
            .parse::<u32>()
            .map_err(|_| ())?;
        if parent == 0 || parent == pid {
            break;
        }
        pid = parent;
    }
    Ok(None)
}

fn detect_terminal_from_ps(current_pid: u32) -> Option<String> {
    let stdout = run_system_stdout(
        "ps",
        ["-e", "-o", "pid=,ppid=,comm="],
        CommandTimeout::Normal,
    )?;
    let mut rows = Vec::new();
    for line in stdout.lines() {
        let mut parts = line.split_whitespace();
        let Some(pid) = parts.next().and_then(|p| p.parse::<u32>().ok()) else {
            continue;
        };
        let Some(ppid) = parts.next().and_then(|p| p.parse::<u32>().ok()) else {
            continue;
        };
        let comm = parts.collect::<Vec<_>>().join(" ");
        rows.push((pid, ppid, comm));
    }

    let mut pid = current_pid;
    for _ in 0..8 {
        let Some((_, parent_pid, _)) = rows.iter().find(|(row_pid, _, _)| *row_pid == pid) else {
            break;
        };
        let Some((_, _, parent_name)) = rows.iter().find(|(row_pid, _, _)| row_pid == parent_pid)
        else {
            break;
        };
        if let Some(label) = terminal_label_from_process(parent_name) {
            return Some(label);
        }
        if *parent_pid == 0 || *parent_pid == pid {
            break;
        }
        pid = *parent_pid;
    }
    None
}

fn terminal_label_from_process(process: &str) -> Option<String> {
    let base = Path::new(process)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(process);
    match base {
        "gnome-terminal" | "gnome-terminal-" => Some("GNOME Terminal".to_string()),
        "konsole" => Some("Konsole".to_string()),
        "xterm" => Some("xterm".to_string()),
        "alacritty" => Some("Alacritty".to_string()),
        "kitty" => Some("kitty".to_string()),
        "tilix" => Some("Tilix".to_string()),
        "terminator" => Some("Terminator".to_string()),
        "wezterm-gui" | "wezterm" => Some("WezTerm".to_string()),
        "ghostty" => Some("Ghostty".to_string()),
        "foot" => Some("foot".to_string()),
        "bash" | "zsh" | "fish" | "sh" | "nu" | "tr300" | "cargo" => None,
        _ => None,
    }
}

fn battery_summary_from_path(base: &Path) -> Option<String> {
    let capacity = read_u64_from_file(base.join("capacity"))?;
    if capacity > 100 {
        return None;
    }
    let status = fs::read_to_string(base.join("status"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    // A missing/empty status renders as a bare percentage — synthesizing
    // "(Unknown)" fabricated a state the kernel never reported.
    let mut summary = match status {
        Some(status) => format!("{}% ({})", capacity, status),
        None => format!("{}%", capacity),
    };

    // Health must be computed from a single unit family: energy_* is in µWh,
    // charge_* is in µAh. Mixing energy_full with charge_full_design (which can
    // happen if only one of each is exposed) yields a meaningless ratio, so
    // require both numerator and denominator from the same family.
    let health_pair = match (
        read_u64_from_file(base.join("energy_full")),
        read_u64_from_file(base.join("energy_full_design")),
    ) {
        (Some(full), Some(design)) => Some((full, design)),
        _ => match (
            read_u64_from_file(base.join("charge_full")),
            read_u64_from_file(base.join("charge_full_design")),
        ) {
            (Some(full), Some(design)) => Some((full, design)),
            _ => None,
        },
    };
    if let Some((full, design)) = health_pair {
        if let Some(health) = battery_health_percent(full, design) {
            summary.push_str(&format!("; health {}%", health));
        }
    }

    Some(summary)
}

/// Battery health percentage from a same-unit-family `(full, design)` pair.
/// Returns `None` for implausible readings (zero design, or a full charge more
/// than twice the design capacity — a sign of mismatched units or bad data).
/// Pure + testable.
fn battery_health_percent(full: u64, design: u64) -> Option<u8> {
    if design == 0 || full > design.saturating_mul(2) {
        return None;
    }
    Some(
        (full as f64 / design as f64 * 100.0)
            .clamp(0.0, 100.0)
            .round() as u8,
    )
}

fn read_u64_from_file(path: impl AsRef<Path>) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_i64_from_file(path: impl AsRef<Path>) -> Option<i64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn get_zfs_health() -> Option<String> {
    let stdout = run_system_stdout(
        "zpool",
        ["list", "-H", "-o", "health"],
        CommandTimeout::Slow,
    )?;
    aggregate_zfs_health(stdout.lines().map(str::trim).filter(|s| !s.is_empty()))
}

fn aggregate_zfs_health<I, S>(states: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut worst: Option<String> = None;
    for state in states {
        let state = state.as_ref().trim();
        if state.is_empty() {
            continue;
        }
        let selected = match (worst.as_deref(), state) {
            (None, s) => s,
            (Some(current), s) if zfs_rank(s) > zfs_rank(current) => s,
            (Some(current), _) => current,
        };
        worst = Some(selected.to_string());
    }
    worst
}

fn zfs_rank(state: &str) -> u8 {
    match state {
        "ONLINE" => 1,
        // Unknown/unparsed state ranks just above ONLINE so it surfaces as
        // "not clearly healthy" without masquerading as a specific DEGRADED.
        "DEGRADED" => 3,
        "FAULTED" | "OFFLINE" | "UNAVAIL" | "REMOVED" => 4,
        // A SUSPENDED pool has stopped servicing I/O — most severe.
        "SUSPENDED" => 5,
        _ => 2,
    }
}

#[derive(Default)]
struct LinuxHardwareDetails {
    motherboard: Option<String>,
    bios: Option<String>,
    ram_slots: Option<String>,
    elevation_unlocks_more: bool,
}

fn get_hardware_details(mode: CollectMode, elevated: bool) -> LinuxHardwareDetails {
    let mut details = LinuxHardwareDetails {
        motherboard: sysfs_summary(&[
            "/sys/class/dmi/id/board_vendor",
            "/sys/class/dmi/id/board_name",
            "/sys/class/dmi/id/board_version",
        ]),
        bios: sysfs_summary(&[
            "/sys/class/dmi/id/bios_vendor",
            "/sys/class/dmi/id/bios_version",
            "/sys/class/dmi/id/bios_date",
        ]),
        ..LinuxHardwareDetails::default()
    };

    if mode == CollectMode::Full && elevated {
        supplement_dmi(&mut details, get_dmidecode_summary);
        details.ram_slots = get_dmidecode_memory_summary();
    }

    details.elevation_unlocks_more = mode == CollectMode::Full
        && !elevated
        && Path::new("/sys/class/dmi/id").exists()
        && command_exists("dmidecode");
    details
}

// Each field below launches dmidecode. Never request a summary that an
// existing sysfs value would override, even when only one group is missing.
fn supplement_dmi(
    details: &mut LinuxHardwareDetails,
    summary: impl Fn(&[(&str, &str)]) -> Option<String>,
) {
    if details.motherboard.is_none() {
        details.motherboard = summary(&[
            ("baseboard-manufacturer", ""),
            ("baseboard-product-name", " "),
        ]);
    }
    if details.bios.is_none() {
        details.bios = summary(&[
            ("bios-vendor", ""),
            ("bios-version", " "),
            ("bios-release-date", " "),
        ]);
    }
}

fn sysfs_summary(paths: &[&str]) -> Option<String> {
    let mut values = Vec::new();
    for path in paths {
        if let Ok(value) = fs::read_to_string(path) {
            let value = value.trim();
            if !is_placeholder(value)
                && !values
                    .iter()
                    .any(|existing: &String| existing.eq_ignore_ascii_case(value))
            {
                values.push(value.to_string());
            }
        }
    }
    (!values.is_empty()).then(|| values.join(" "))
}

fn command_exists(command: &str) -> bool {
    crate::trusted_process::system_command(command).is_ok()
}

fn get_root_encryption() -> Option<String> {
    let root = run_system_stdout(
        "findmnt",
        ["-n", "-o", "SOURCE,FSTYPE", "/"],
        CommandTimeout::Normal,
    )?;
    let mut fields = root.split_whitespace();
    let source = fields.next()?;
    let filesystem = fields.next().unwrap_or_default();

    if filesystem.eq_ignore_ascii_case("zfs") {
        let encryption_root = run_system_stdout(
            "zfs",
            ["get", "-H", "-o", "value", "encryptionroot", source],
            CommandTimeout::Slow,
        )?;
        let value = encryption_root.trim();
        return (!value.is_empty() && value != "-")
            .then(|| "Root volume: ZFS native encryption".to_string());
    }

    if !source.starts_with("/dev/") {
        return None;
    }
    let stack = run_system_stdout(
        "lsblk",
        ["-s", "-n", "-o", "TYPE,FSTYPE", source],
        CommandTimeout::Normal,
    )?;
    stack
        .lines()
        .any(|line| {
            let lower = line.to_ascii_lowercase();
            lower.split_whitespace().any(|field| field == "crypt") || lower.contains("crypto_luks")
        })
        .then(|| "Root volume: LUKS/dm-crypt".to_string())
}

fn get_dmidecode_summary(fields: &[(&str, &str)]) -> Option<String> {
    let mut value = String::new();
    for (field, separator) in fields {
        let stdout = run_system_stdout("dmidecode", ["-s", *field], CommandTimeout::Slow)?;
        let part = stdout
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty() && *line != "Not Specified")?;
        if !value.is_empty() {
            value.push_str(separator);
        }
        value.push_str(part);
    }
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn get_dmidecode_memory_summary() -> Option<String> {
    let stdout = run_system_stdout("dmidecode", ["-t", "memory"], CommandTimeout::Slow)?;
    parse_dmidecode_memory_summary(&stdout)
}

fn parse_dmidecode_memory_summary(output: &str) -> Option<String> {
    let mut dimms = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in output.lines() {
        let starts_new_device = line.trim() == "Memory Device";
        if starts_new_device && !current.is_empty() {
            let parsed = parse_memory_device(&current);
            if let Some(dimm) = parsed {
                dimms.push(dimm);
            }
            current.clear();
        }
        current.push(line);
    }
    if !current.is_empty() {
        let parsed = parse_memory_device(&current);
        if let Some(dimm) = parsed {
            dimms.push(dimm);
        }
    }

    if dimms.is_empty() {
        return None;
    }

    let first = &dimms[0];
    let same = dimms.iter().all(|d| d == first);
    if same {
        Some(format!("{}x{}", dimms.len(), first))
    } else {
        Some(dimms.join(", "))
    }
}

fn parse_memory_device(lines: &[&str]) -> Option<String> {
    let mut size = None;
    let mut mem_type = None;
    let mut rated_speed = None;
    let mut configured_speed = None;
    let mut manufacturer = None;
    for line in lines {
        let trimmed = line.trim();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() || value == "No Module Installed" || value == "Not Specified" {
            continue;
        }
        match key {
            "Size" => size = Some(value.replace(' ', "")),
            "Type" => mem_type = Some(value.to_string()),
            "Speed" => rated_speed = Some(value.replace(' ', "")),
            "Configured Memory Speed" => configured_speed = Some(value.replace(' ', "")),
            "Manufacturer" => manufacturer = Some(value.to_string()),
            _ => {}
        }
    }
    let size = size?;
    let mut parts = vec![size];
    if let Some(mem_type) = mem_type {
        parts.push(mem_type);
    }
    if let Some(speed) = configured_speed.or(rated_speed) {
        parts.push(speed);
    }
    if let Some(manufacturer) = manufacturer {
        parts.push(manufacturer);
    }
    Some(parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_walk_skips_self_and_handles_unusual_names_and_missing_parents() {
        let root = tempfile::tempdir().unwrap();
        let write = |pid: u32, name: &str, parent: u32| {
            let dir = root.path().join(pid.to_string());
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("stat"), format!("{pid} ({name}) S {parent} 0 0")).unwrap();
        };
        write(9, "xterm", 8);
        write(8, "weird ) S 2 (", 7);
        assert_eq!(terminal_from_proc(root.path(), 9), Err(()));
        write(7, "kitty", 1);
        assert_eq!(terminal_from_proc(root.path(), 9), Ok(Some("kitty".into())));
        write(7, "bash", 0);
        assert_eq!(terminal_from_proc(root.path(), 9), Ok(None));
        write(7, "bash", 8);
        assert_eq!(terminal_from_proc(root.path(), 9), Ok(None));
        fs::write(root.path().join("7/stat"), "7 (bad) S x").unwrap();
        assert_eq!(terminal_from_proc(root.path(), 9), Err(()));
    }

    #[test]
    fn firmware_queries_only_fill_missing_groups() {
        let mut details = LinuxHardwareDetails {
            bios: Some("from sysfs".into()),
            ..Default::default()
        };
        supplement_dmi(&mut details, |fields| {
            assert_eq!(fields[0].0, "baseboard-manufacturer");
            Some("board".into())
        });
        supplement_dmi(&mut details, |_| panic!("no redundant firmware query"));
        assert_eq!(details.bios.as_deref(), Some("from sysfs"));
        assert_eq!(details.motherboard.as_deref(), Some("board"));
    }

    #[test]
    fn gpu_probe_ignores_path_and_working_directory_helpers() {
        if crate::collectors::command::test_helpers::is_probe_child() {
            let _ = crate::gpu::collect(crate::gpu::Depth::Detailed);
            return;
        }
        crate::collectors::command::test_helpers::assert_probe_ignores_path(
            "collectors::platform::linux::tests::gpu_probe_ignores_path_and_working_directory_helpers",
            &["lspci"],
        );
    }

    #[test]
    fn zfs_health_reports_worst_pool_state() {
        assert_eq!(
            aggregate_zfs_health(["ONLINE", "DEGRADED", "ONLINE"]),
            Some("DEGRADED".to_string())
        );
    }

    #[test]
    fn zfs_rank_orders_suspended_worst_and_unknown_below_degraded() {
        // SUSPENDED (I/O stopped) outranks FAULTED.
        assert!(zfs_rank("SUSPENDED") > zfs_rank("FAULTED"));
        assert_eq!(
            aggregate_zfs_health(["ONLINE", "FAULTED", "SUSPENDED"]),
            Some("SUSPENDED".to_string())
        );
        // A real DEGRADED takes precedence over an unparsed/unknown state, so
        // unknown never masquerades as DEGRADED severity.
        assert!(zfs_rank("WEIRD_STATE") < zfs_rank("DEGRADED"));
        assert_eq!(
            aggregate_zfs_health(["WEIRD_STATE", "DEGRADED"]),
            Some("DEGRADED".to_string())
        );
    }

    #[test]
    fn lspci_gpu_line_matches_class_not_device_name() {
        assert_eq!(
            parse_lspci_gpu_line(
                "00:02.0 VGA compatible controller: Intel Corporation Iris Xe Graphics (rev 0c)"
            ),
            Some("Intel Corporation Iris Xe Graphics (rev 0c)".to_string())
        );
        assert_eq!(
            parse_lspci_gpu_line(
                "01:00.0 3D controller: NVIDIA Corporation GA107M [GeForce RTX 3050]"
            ),
            Some("NVIDIA Corporation GA107M [GeForce RTX 3050]".to_string())
        );
        // An audio controller whose *name* contains "Display" is NOT a GPU.
        assert_eq!(
            parse_lspci_gpu_line("00:1f.3 Audio device: Intel Corporation Display Audio"),
            None
        );
        assert_eq!(
            parse_lspci_gpu_line("00:00.0 Host bridge: Intel Corporation Device 4601"),
            None
        );
    }

    #[test]
    fn raspberry_pi_device_tree_maps_supported_video_core_generations() {
        assert_eq!(
            raspberry_pi_gpu_from_compatible(b"raspberrypi,4-model-b\0brcm,bcm2711\0"),
            Some("Broadcom VideoCore VI (V3D)".to_string())
        );
        assert_eq!(
            raspberry_pi_gpu_from_compatible(b"raspberrypi,5-model-b\0brcm,bcm2712\0"),
            Some("Broadcom VideoCore VII (V3D)".to_string())
        );
        assert_eq!(raspberry_pi_gpu_from_compatible(b"vendor,board\0"), None);
    }

    #[test]
    fn machine_model_placeholders_are_rejected() {
        assert!(is_placeholder("To Be Filled By O.E.M."));
        assert!(is_placeholder("System Product Name"));
        assert!(is_placeholder(" default string "));
        assert!(!is_placeholder("Alienware m18 R2"));
        assert!(!is_placeholder("Raspberry Pi 4 Model B Rev 1.5"));
    }

    #[test]
    fn battery_health_percent_rejects_implausible_values() {
        assert_eq!(battery_health_percent(4800, 6000), Some(80));
        assert_eq!(battery_health_percent(6000, 6000), Some(100));
        // Zero design capacity → no health.
        assert_eq!(battery_health_percent(5000, 0), None);
        // Full more than 2x design → mismatched units / bad data → no health.
        assert_eq!(battery_health_percent(20000, 6000), None);
    }

    #[test]
    fn battery_summary_uses_one_capacity_unit_family() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("capacity"), "73\n").unwrap();
        fs::write(dir.path().join("status"), "Discharging\n").unwrap();
        fs::write(dir.path().join("energy_full"), "4800\n").unwrap();
        fs::write(dir.path().join("energy_full_design"), "6000\n").unwrap();
        // Deliberately incompatible charge-family data must not be mixed with
        // the complete energy pair above.
        fs::write(dir.path().join("charge_full"), "100\n").unwrap();
        fs::write(dir.path().join("charge_full_design"), "1000\n").unwrap();
        assert_eq!(
            battery_summary_from_path(dir.path()),
            Some("73% (Discharging); health 80%".to_string())
        );
    }

    #[test]
    fn battery_summary_rejects_invalid_capacity() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("capacity"), "255\n").unwrap();
        fs::write(dir.path().join("status"), "Unknown\n").unwrap();
        assert_eq!(battery_summary_from_path(dir.path()), None);
    }

    /// Build one synthetic power_supply node under a tempdir root.
    fn write_supply_node(root: &Path, name: &str, files: &[(&str, &str)]) {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        for (attr, contents) in files {
            fs::write(dir.join(attr), contents).unwrap();
        }
    }

    const BATTERY_TYPE: (&str, &str) = ("type", "Battery\n");

    #[test]
    fn battery_selector_rejects_device_scope_peripherals() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "hidpp_battery_0",
            &[
                BATTERY_TYPE,
                ("scope", "Device\n"),
                ("capacity", "30\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "3800000\n"),
            ],
        );
        // Corroborated and plausible except for scope=Device — a wireless
        // mouse battery must never render as the machine's BATTERY row.
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_requires_live_measurement() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[BATTERY_TYPE, ("capacity", "30\n"), ("status", "Unknown\n")],
        );
        // A capacity-only percentage is not enough evidence to distinguish a
        // system pack from a phantom/floating gauge under the conservative
        // selection policy.
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_accepts_corroborated_pack() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("capacity", "90\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
                ("energy_now", "4500\n"),
                ("energy_full", "5000\n"),
                ("energy_full_design", "6000\n"),
            ],
        );
        assert_eq!(
            get_battery_in(dir.path()),
            Some("90% (Discharging); health 83%".to_string())
        );
    }

    #[test]
    fn battery_selector_accepts_avg_only_measurement() {
        for (attr, value) in [
            ("voltage_avg", "11350000\n"),
            ("current_avg", "125000\n"),
            ("power_avg", "1418000\n"),
            ("charge_avg", "3200000\n"),
            ("energy_avg", "36500000\n"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            write_supply_node(
                dir.path(),
                "BAT0",
                &[
                    BATTERY_TYPE,
                    ("capacity", "64\n"),
                    ("status", "Discharging\n"),
                    (attr, value),
                ],
            );
            assert_eq!(
                get_battery_in(dir.path()),
                Some("64% (Discharging)".to_string()),
                "{attr} should corroborate a system battery"
            );
        }
    }

    #[test]
    fn battery_selector_accepts_signed_and_zero_flow_measurements() {
        for (attr, value) in [
            ("current_now", "-125000\n"),
            ("current_avg", "0\n"),
            ("power_now", "-320000\n"),
            ("power_avg", "0\n"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            write_supply_node(
                dir.path(),
                "BAT0",
                &[
                    BATTERY_TYPE,
                    ("capacity", "58\n"),
                    ("status", "Discharging\n"),
                    (attr, value),
                ],
            );
            assert_eq!(
                get_battery_in(dir.path()),
                Some("58% (Discharging)".to_string()),
                "{attr}={value:?} should corroborate a system battery"
            );
        }
    }

    #[test]
    fn battery_selector_rejects_device_scope_with_avg_measurement() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "hidpp_battery_1",
            &[
                BATTERY_TYPE,
                ("scope", "Device\n"),
                ("capacity", "71\n"),
                ("status", "Discharging\n"),
                ("current_avg", "-4000\n"),
            ],
        );
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_rejects_malformed_measurement() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("capacity", "77\n"),
                ("status", "Discharging\n"),
                ("current_now", "not-a-reading\n"),
            ],
        );
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_rejects_negative_nonnegative_measurements() {
        for attr in [
            "voltage_now",
            "voltage_avg",
            "charge_now",
            "charge_avg",
            "energy_now",
            "energy_avg",
        ] {
            let dir = tempfile::tempdir().unwrap();
            write_supply_node(
                dir.path(),
                "BAT0",
                &[
                    BATTERY_TYPE,
                    ("capacity", "73\n"),
                    ("status", "Discharging\n"),
                    (attr, "-1\n"),
                ],
            );
            assert_eq!(
                get_battery_in(dir.path()),
                None,
                "negative {attr} must not corroborate a system battery"
            );
        }
    }

    #[test]
    fn battery_selector_cross_validates_capacity_against_charge_ratio() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("capacity", "30\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
                ("energy_now", "4500\n"),
                ("energy_full", "5000\n"),
            ],
        );
        write_supply_node(
            dir.path(),
            "BAT1",
            &[
                BATTERY_TYPE,
                ("capacity", "88\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
                ("charge_now", "2200\n"),
                ("charge_full", "2500\n"),
            ],
        );
        // BAT0's capacity (30) contradicts its energy ratio (90) by 60 points
        // — stale data. The charge-family pair on BAT1 agrees (88 vs 88).
        assert_eq!(
            get_battery_in(dir.path()),
            Some("88% (Discharging)".to_string())
        );
    }

    #[test]
    fn battery_selector_cross_validates_capacity_against_avg_energy_ratio() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("capacity", "20\n"),
                ("status", "Discharging\n"),
                ("energy_avg", "4500\n"),
                ("energy_full", "5000\n"),
            ],
        );
        // Average-only corroboration must not bypass the existing capacity
        // safeguard: the live/full ratio is 90%, not the reported 20%.
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_cross_validates_capacity_against_avg_charge_ratio() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("capacity", "20\n"),
                ("status", "Discharging\n"),
                ("charge_avg", "4000\n"),
                ("charge_full", "5000\n"),
            ],
        );
        // The charge-family average/full ratio is 80%, so it must reject the
        // contradictory 20% capacity just like the energy-family path does.
        assert_eq!(get_battery_in(dir.path()), None);
    }

    #[test]
    fn battery_selector_prefers_bat_named_nodes_deterministically() {
        for peripheral_first in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let pack = [
                BATTERY_TYPE,
                ("capacity", "80\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
            ];
            let peripheral = [
                BATTERY_TYPE,
                ("scope", "System\n"),
                ("capacity", "42\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "3800000\n"),
            ];
            if peripheral_first {
                write_supply_node(dir.path(), "hidpp_battery_0", &peripheral);
                write_supply_node(dir.path(), "BAT0", &pack);
            } else {
                write_supply_node(dir.path(), "BAT0", &pack);
                write_supply_node(dir.path(), "hidpp_battery_0", &peripheral);
            }
            // read_dir order is unspecified; sorted selection must be stable.
            assert_eq!(
                get_battery_in(dir.path()),
                Some("80% (Discharging)".to_string())
            );
        }
    }

    #[test]
    fn battery_selector_skips_absent_packs() {
        let dir = tempfile::tempdir().unwrap();
        write_supply_node(
            dir.path(),
            "BAT0",
            &[
                BATTERY_TYPE,
                ("present", "0\n"),
                ("capacity", "55\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
            ],
        );
        write_supply_node(
            dir.path(),
            "BAT1",
            &[
                BATTERY_TYPE,
                ("capacity", "61\n"),
                ("status", "Discharging\n"),
                ("voltage_now", "11400000\n"),
            ],
        );
        assert_eq!(
            get_battery_in(dir.path()),
            Some("61% (Discharging)".to_string())
        );
    }

    #[test]
    fn battery_summary_without_status_is_bare_percent() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("capacity"), "42\n").unwrap();
        fs::write(dir.path().join("voltage_now"), "11400000\n").unwrap();
        assert_eq!(
            battery_summary_from_path(dir.path()),
            Some("42%".to_string())
        );
    }

    #[test]
    fn parses_dmidecode_memory_summary() {
        let output = r#"
Memory Device
	Size: 16 GB
	Type: DDR5
	Speed: 5600 MT/s
	Manufacturer: SK Hynix
Memory Device
	Size: 16 GB
	Type: DDR5
	Speed: 5600 MT/s
	Manufacturer: SK Hynix
"#;
        assert_eq!(
            parse_dmidecode_memory_summary(output),
            Some("2x16GB DDR5 5600MT/s SK Hynix".to_string())
        );
    }

    #[test]
    fn dmidecode_prefers_configured_memory_speed() {
        let output = r#"
Memory Device
	Size: 32 GB
	Type: DDR5
	Speed: 5600 MT/s
	Configured Memory Speed: 5200 MT/s
	Manufacturer: Micron
"#;
        assert_eq!(
            parse_dmidecode_memory_summary(output),
            Some("1x32GB DDR5 5200MT/s Micron".to_string())
        );
    }

    #[test]
    fn hwmon_cpu_temp_prefers_package_label() {
        let root = tempfile::tempdir().unwrap();
        let coretemp = root.path().join("hwmon0");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "45500\n").unwrap();
        fs::write(coretemp.join("temp2_input"), "50000\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(45.5));
    }

    #[test]
    fn hwmon_cpu_temp_ignores_non_cpu_devices_and_garbage() {
        let root = tempfile::tempdir().unwrap();
        let nvme = root.path().join("hwmon0");
        fs::create_dir_all(&nvme).unwrap();
        fs::write(nvme.join("name"), "nvme\n").unwrap();
        fs::write(nvme.join("temp1_input"), "42000\n").unwrap();
        // A CPU device with an implausible reading is rejected outright.
        let coretemp = root.path().join("hwmon1");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "999999\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), None);
    }

    #[test]
    fn hwmon_cpu_temp_accepts_signed_millidegrees() {
        let root = tempfile::tempdir().unwrap();
        let coretemp = root.path().join("hwmon0");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "-10000\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(-10.0));
    }

    #[test]
    fn hwmon_cpu_temp_skips_faulted_and_malformed_channels() {
        let root = tempfile::tempdir().unwrap();
        let coretemp = root.path().join("hwmon0");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "90000\n").unwrap();
        fs::write(coretemp.join("temp1_fault"), "1\n").unwrap();
        fs::write(coretemp.join("temp2_label"), "Package id 1\n").unwrap();
        fs::write(coretemp.join("temp2_input"), "85000\n").unwrap();
        fs::write(coretemp.join("temp2_fault"), "unknown\n").unwrap();
        fs::write(coretemp.join("temp3_label"), "Package id 2\n").unwrap();
        fs::write(coretemp.join("temp3_input"), "47000\n").unwrap();
        fs::write(coretemp.join("temp3_fault"), "0\n").unwrap();
        fs::write(coretemp.join("temp4_input"), "not-a-temperature\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(47.0));
    }

    #[test]
    fn hwmon_cpu_temp_rejects_only_faulted_channel() {
        let root = tempfile::tempdir().unwrap();
        let coretemp = root.path().join("hwmon0");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "55000\n").unwrap();
        fs::write(coretemp.join("temp1_fault"), "1\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), None);
    }

    #[test]
    fn hwmon_cpu_temp_discovers_high_numbered_channels_and_honors_faults() {
        let root = tempfile::tempdir().unwrap();
        let coretemp = root.path().join("hwmon0");
        fs::create_dir_all(&coretemp).unwrap();
        fs::write(coretemp.join("name"), "coretemp\n").unwrap();
        fs::write(coretemp.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(coretemp.join("temp1_input"), "45000\n").unwrap();
        fs::write(coretemp.join("temp17_label"), "Package id 1\n").unwrap();
        fs::write(coretemp.join("temp17_input"), "72000\n").unwrap();

        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(72.0));

        fs::write(coretemp.join("temp17_fault"), "1\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(45.0));
    }

    #[test]
    fn hwmon_cpu_temp_chooses_hottest_package_across_devices() {
        for hotter_in_first_name in [true, false] {
            let root = tempfile::tempdir().unwrap();
            for (name, temp) in if hotter_in_first_name {
                [("hwmon0", "71000\n"), ("hwmon9", "43000\n")]
            } else {
                [("hwmon0", "43000\n"), ("hwmon9", "71000\n")]
            } {
                let device = root.path().join(name);
                fs::create_dir_all(&device).unwrap();
                fs::write(device.join("name"), "coretemp\n").unwrap();
                fs::write(device.join("temp1_label"), "Package id 0\n").unwrap();
                fs::write(device.join("temp1_input"), temp).unwrap();
            }
            assert_eq!(hwmon_cpu_temp_in(root.path()), Some(71.0));
        }
    }

    #[test]
    fn hwmon_cpu_temp_recognizes_soc_thermal() {
        let root = tempfile::tempdir().unwrap();
        let soc = root.path().join("hwmon0");
        fs::create_dir_all(&soc).unwrap();
        fs::write(soc.join("name"), "soc_thermal\n").unwrap();
        fs::write(soc.join("temp1_input"), "52123\n").unwrap();
        assert_eq!(hwmon_cpu_temp_in(root.path()), Some(52.123));
    }

    #[test]
    fn thermal_zone_fallback_matches_pi_style_cpu_zones() {
        let root = tempfile::tempdir().unwrap();
        let acpitz = root.path().join("thermal_zone0");
        fs::create_dir_all(&acpitz).unwrap();
        fs::write(acpitz.join("type"), "acpitz\n").unwrap();
        fs::write(acpitz.join("temp"), "40000\n").unwrap();
        let cpu_zone = root.path().join("thermal_zone1");
        fs::create_dir_all(&cpu_zone).unwrap();
        // Raspberry Pi exposes its SoC sensor as `cpu_thermal`.
        fs::write(cpu_zone.join("type"), "cpu_thermal\n").unwrap();
        fs::write(cpu_zone.join("temp"), "52123\n").unwrap();
        assert_eq!(thermal_zone_cpu_temp_in(root.path()), Some(52.123));
    }

    #[test]
    fn thermal_zone_fallback_chooses_hottest_cpu_zone() {
        for hotter_in_first_name in [true, false] {
            let root = tempfile::tempdir().unwrap();
            for (name, temp) in if hotter_in_first_name {
                [("thermal_zone0", "68000\n"), ("thermal_zone9", "41000\n")]
            } else {
                [("thermal_zone0", "41000\n"), ("thermal_zone9", "68000\n")]
            } {
                let zone = root.path().join(name);
                fs::create_dir_all(&zone).unwrap();
                fs::write(zone.join("type"), "cpu_thermal\n").unwrap();
                fs::write(zone.join("temp"), temp).unwrap();
            }
            assert_eq!(thermal_zone_cpu_temp_in(root.path()), Some(68.0));
        }
    }

    #[test]
    fn gpu_hwmon_temp_reads_amdgpu_device() {
        let root = tempfile::tempdir().unwrap();
        let amdgpu = root.path().join("hwmon3");
        fs::create_dir_all(&amdgpu).unwrap();
        fs::write(amdgpu.join("name"), "amdgpu\n").unwrap();
        fs::write(amdgpu.join("temp1_input"), "38000\n").unwrap();
        assert_eq!(get_gpu_temp_celsius_in_hwmons(root.path()), Some(38.0));
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(get_gpu_temp_celsius_in_hwmons(empty.path()), None);
    }

    #[test]
    fn gpu_hwmon_temp_chooses_hottest_channel_across_devices() {
        for hotter_in_first_name in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let (first_temp, second_temp) = if hotter_in_first_name {
                ("73000\n", "61000\n")
            } else {
                ("61000\n", "73000\n")
            };
            let amdgpu = root.path().join("hwmon0");
            fs::create_dir_all(&amdgpu).unwrap();
            fs::write(amdgpu.join("name"), "amdgpu\n").unwrap();
            fs::write(amdgpu.join("temp1_input"), "42000\n").unwrap();
            fs::write(amdgpu.join("temp2_input"), first_temp).unwrap();

            let nouveau = root.path().join("hwmon9");
            fs::create_dir_all(&nouveau).unwrap();
            fs::write(nouveau.join("name"), "nouveau\n").unwrap();
            fs::write(nouveau.join("temp1_input"), second_temp).unwrap();

            assert_eq!(get_gpu_temp_celsius_in_hwmons(root.path()), Some(73.0));
        }
    }

    #[test]
    fn gpu_hwmon_temp_ignores_hotter_faulted_channel() {
        let root = tempfile::tempdir().unwrap();
        let amdgpu = root.path().join("hwmon0");
        fs::create_dir_all(&amdgpu).unwrap();
        fs::write(amdgpu.join("name"), "amdgpu\n").unwrap();
        fs::write(amdgpu.join("temp1_input"), "95000\n").unwrap();
        fs::write(amdgpu.join("temp1_fault"), "1\n").unwrap();
        fs::write(amdgpu.join("temp2_input"), "60000\n").unwrap();
        fs::write(amdgpu.join("temp2_fault"), "0\n").unwrap();

        let nouveau = root.path().join("hwmon9");
        fs::create_dir_all(&nouveau).unwrap();
        fs::write(nouveau.join("name"), "nouveau\n").unwrap();
        fs::write(nouveau.join("temp1_input"), "70000\n").unwrap();

        assert_eq!(get_gpu_temp_celsius_in_hwmons(root.path()), Some(70.0));
    }
}
