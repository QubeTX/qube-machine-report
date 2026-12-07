//! On-demand GPU diagnostics. A missing measurement is distinct from an idle GPU.

use crate::config::{Config, OutputFormat};
use crate::{CollectMode, Result};
use serde::Serialize;
use std::io::Write;

#[cfg(target_os = "linux")]
pub(crate) mod linux;
#[cfg(target_os = "macos")]
pub(crate) mod macos;
#[cfg(any(windows, target_os = "linux"))]
mod nvidia;
#[cfg(windows)]
pub(crate) mod windows;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Depth {
    Summary(CollectMode),
    Detailed,
}

/// Values describe one adapter at collection time. Memory quantities are bytes.
#[non_exhaustive]
#[derive(Debug, Default, Clone, Serialize)]
pub struct Adapter {
    pub name: String,
    pub driver: Option<String>,
    pub driver_version: Option<String>,
    pub pci_address: Option<String>,
    pub dedicated_total_bytes: Option<u64>,
    pub dedicated_used_bytes: Option<u64>,
    pub shared_limit_bytes: Option<u64>,
    pub shared_used_bytes: Option<u64>,
    pub unified_memory: Option<bool>,
    pub utilization_percent: Option<f64>,
    pub utilization_source: Option<String>,
    pub temperature_c: Option<f64>,
    pub junction_temperature_c: Option<f64>,
    pub graphics_clock_mhz: Option<f64>,
    pub memory_clock_mhz: Option<f64>,
    pub tile_clocks: Vec<TileClock>,
    pub power_w: Option<f64>,
    /// The amdgpu SoC sensor can include CPU power on an APU.
    pub power_scope: Option<String>,
    pub fan_rpm: Option<u64>,
    pub performance_state: Option<String>,
    pub clock_limits: Option<ClockLimits>,
    pub gpu_cores: Option<u64>,
    pub metal: Option<String>,
    pub displays: Vec<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, Serialize)]
pub struct TileClock {
    pub tile: u32,
    pub gt: u32,
    pub mhz: u64,
}

#[non_exhaustive]
#[derive(Debug, Clone, Default, Serialize)]
pub struct ClockLimits {
    pub software_power: Option<bool>,
    pub software_thermal: Option<bool>,
    pub hardware_thermal: Option<bool>,
}

impl Adapter {
    pub(crate) fn named(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}

pub(crate) fn collect(depth: Depth) -> Vec<Adapter> {
    #[cfg(windows)]
    return windows::collect(depth);
    #[cfg(target_os = "linux")]
    return linux::collect(depth).0;
    #[cfg(target_os = "macos")]
    return macos::collect(depth);
    #[allow(unreachable_code)]
    Vec::new()
}

pub fn write_report(config: &Config, mut out: impl Write) -> Result<()> {
    let adapters = collect(Depth::Detailed);
    if config.format == OutputFormat::Json {
        serde_json::to_writer_pretty(
            &mut out,
            &serde_json::json!({
                "schema_version": 1, "gpus": adapters,
            }),
        )
        .map_err(std::io::Error::other)?;
        writeln!(out)?;
        return Ok(());
    }
    writeln!(
        out,
        "{}",
        terminal_text(config.title.as_deref().unwrap_or("TR-300 GPU report"))
    )?;
    if adapters.is_empty() {
        writeln!(out, "No graphics adapter was reported.")?;
    }
    for (index, gpu) in adapters.iter().enumerate() {
        writeln!(out, "\nGPU {}  {}", index + 1, terminal_text(&gpu.name))?;
        let mut field =
            |label: &str, value: String| writeln!(out, "  {label:<21} {}", terminal_text(&value));
        for (label, value) in [
            ("Driver", &gpu.driver),
            ("Driver version", &gpu.driver_version),
            ("PCI address", &gpu.pci_address),
            ("Performance state", &gpu.performance_state),
            ("Metal", &gpu.metal),
        ] {
            if let Some(value) = value {
                field(label, value.clone())?;
            }
        }
        if gpu.unified_memory == Some(true) {
            field("Memory architecture", "Unified".into())?;
        }
        for (label, bytes) in [
            ("Dedicated total", gpu.dedicated_total_bytes),
            ("Dedicated used", gpu.dedicated_used_bytes),
            ("Shared limit", gpu.shared_limit_bytes),
            ("Shared used", gpu.shared_used_bytes),
        ] {
            if let Some(bytes) = bytes {
                field(label, crate::format_bytes(bytes))?;
            }
        }
        if let Some(load) = gpu.utilization_percent {
            let source = gpu.utilization_source.as_deref().unwrap_or("GPU");
            field("Utilization", format!("{load:.1}% ({source})"))?;
        }
        let degrees = if config.is_ascii() { "C" } else { "°C" };
        for (label, reading, unit) in [
            ("Temperature", gpu.temperature_c, degrees),
            ("Junction temperature", gpu.junction_temperature_c, degrees),
            ("Graphics clock", gpu.graphics_clock_mhz, "MHz"),
            ("Memory clock", gpu.memory_clock_mhz, "MHz"),
        ] {
            if let Some(value) = reading {
                field(label, format!("{value:.1} {unit}"))?;
            }
        }
        if let Some(watts) = gpu.power_w {
            let label = if gpu.power_scope.as_deref() == Some("SoC") {
                "SoC power"
            } else {
                "Power draw"
            };
            field(label, format!("{watts:.1} W"))?;
        }
        if let Some(rpm) = gpu.fan_rpm {
            field("Fan", format!("{rpm} RPM"))?;
        }
        if let Some(cores) = gpu.gpu_cores {
            field("GPU cores", cores.to_string())?;
        }
        for clock in &gpu.tile_clocks {
            field(
                "Graphics clock",
                format!("Tile {} GT {}: {} MHz", clock.tile, clock.gt, clock.mhz),
            )?;
        }
        if let Some(limits) = &gpu.clock_limits {
            for (label, flag) in [
                ("Power cap", limits.software_power),
                ("SW thermal slowdown", limits.software_thermal),
                ("HW thermal slowdown", limits.hardware_thermal),
            ] {
                if let Some(active) = flag {
                    field(label, if active { "Active" } else { "Inactive" }.into())?;
                }
            }
        }
        for display in &gpu.displays {
            field("Display", display.clone())?;
        }
    }
    Ok(())
}

fn terminal_text(value: &str) -> String {
    value.chars().map(|ch| {
        if ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { ' ' } else { ch }
    }).collect()
}
