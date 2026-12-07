use super::{nvidia, Adapter, Depth, TileClock};
use crate::collectors::command::{run_system_stdout, CommandTimeout};
use crate::collectors::platform::linux::{
    hwmon_temperatures, parse_lspci_gpu_line, raspberry_pi_gpu_from_compatible,
};
use crate::CollectMode;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

fn text(path: impl AsRef<Path>) -> Option<String> {
    let value = fs::read_to_string(path).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn unsigned(dir: &Path, file: &str) -> Option<u64> {
    text(dir.join(file))?.parse().ok()
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    paths.sort();
    paths
}

fn numbered(path: &Path, prefix: &str) -> Option<u32> {
    path.file_name()?
        .to_str()?
        .strip_prefix(prefix)?
        .parse()
        .ok()
}

pub(crate) fn collect(depth: Depth) -> (Vec<Adapter>, Option<f64>) {
    let fast = depth == Depth::Summary(CollectMode::Fast);
    let timeout = if fast {
        CommandTimeout::Fast
    } else {
        CommandTimeout::Normal
    };
    let pci = run_system_stdout("lspci", ["-D"], timeout).unwrap_or_default();
    let compatible = fs::read("/sys/firmware/devicetree/base/compatible").unwrap_or_default();
    let mut temperatures = TemperatureSnapshot::default();
    let mut adapters = inventory(
        Path::new("/sys/class/drm"),
        &pci,
        &compatible,
        depth,
        &mut temperatures,
    );
    let query_nvidia = !fast
        && (adapters.iter().any(|a| {
            a.driver.as_deref() == Some("nvidia") || a.name.to_ascii_lowercase().contains("nvidia")
        }) || (depth == Depth::Detailed
            && headless_nvidia(
                Path::new("/proc/driver/nvidia"),
                Path::new("/dev/nvidiactl"),
            )));
    if query_nvidia {
        nvidia::enrich(&mut adapters, nvidia::query(depth));
    }
    let hottest = if depth == Depth::Detailed {
        None
    } else {
        temperatures.legacy_hottest(Path::new("/sys/class/hwmon"), fast)
    };
    (adapters, hottest)
}

fn headless_nvidia(driver: &Path, control: &Path) -> bool {
    driver.join("version").is_file()
        || fs::metadata(control).is_ok_and(|m| m.file_type().is_char_device())
}

fn suspended(device: &Path) -> bool {
    matches!(
        text(device.join("power/runtime_status")).as_deref(),
        Some("suspended" | "suspending" | "resuming")
    )
}

#[derive(Default)]
pub(crate) struct TemperatureSnapshot {
    by_monitor: BTreeMap<PathBuf, Vec<(u32, String, f64)>>,
}

impl TemperatureSnapshot {
    fn inputs(&mut self, path: &Path) -> &[(u32, String, f64)] {
        self.by_monitor
            .entry(fs::canonicalize(path).unwrap_or_else(|_| path.to_owned()))
            .or_insert_with(|| hwmon_temperatures(path))
    }

    pub(crate) fn legacy_hottest(&mut self, root: &Path, fast: bool) -> Option<f64> {
        let mut hottest = None;
        for path in entries(root) {
            let name = text(path.join("name"))
                .unwrap_or_default()
                .to_ascii_lowercase();
            if !matches!(name.as_str(), "amdgpu" | "nouveau" | "nvidia") {
                continue;
            }
            // A class-only hwmon can exist without an exposed DRM card.
            // device is the hwmon's hardware owner on Linux.
            if fast && suspended(&path.join("device")) {
                continue;
            }
            for &(_, _, t) in self.inputs(&path) {
                hottest = Some(hottest.map_or(t, |previous: f64| previous.max(t)));
            }
        }
        hottest
    }
}

fn inventory(
    drm: &Path,
    pci: &str,
    compatible: &[u8],
    depth: Depth,
    temperatures: &mut TemperatureSnapshot,
) -> Vec<Adapter> {
    let mut pci_names: BTreeMap<_, _> = pci
        .lines()
        .filter_map(|line| {
            Some((
                nvidia::pci_address(line.split_whitespace().next()?)?,
                parse_lspci_gpu_line(line)?,
            ))
        })
        .collect();
    // cardN and renderDN can point at the same GPU. Prefer its primary node for
    // old i915 frequency files, including when render nodes are the only nodes.
    let mut devices = BTreeMap::new();
    for node in entries(drm) {
        if numbered(&node, "card").is_none() && numbered(&node, "renderD").is_none() {
            continue;
        }
        if let Ok(device) = fs::canonicalize(node.join("device")) {
            devices.entry(device).or_insert(node);
        }
    }
    let pi = raspberry_pi_gpu_from_compatible(compatible);
    let mut adapters = Vec::new();
    for (device, node) in devices {
        let driver = fs::read_link(device.join("driver"))
            .ok()
            .and_then(|p| Some(p.file_name()?.to_str()?.to_owned()));
        let address = device
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(nvidia::pci_address);
        let pci_name = address.as_ref().and_then(|id| pci_names.remove(id));
        let name = pci_name
            .or_else(|| text(device.join("product_name")))
            .or_else(|| match driver.as_deref()? {
                "vc4" | "vc4-drm" | "v3d" => {
                    Some(pi.clone().unwrap_or_else(|| "Broadcom VideoCore".into()))
                }
                "panfrost" | "panthor" | "lima" => Some("Arm Mali".into()),
                "msm" => Some("Qualcomm Adreno".into()),
                "amdgpu" | "radeon" => Some("AMD Radeon".into()),
                "i915" | "xe" => Some("Intel Graphics".into()),
                "nvidia" | "nouveau" => Some("NVIDIA GPU".into()),
                name => Some(name.to_owned()),
            })
            .or_else(|| address.as_ref().map(|id| format!("GPU {id}")));
        let Some(name) = name else { continue };
        let mut gpu = Adapter::named(name);
        gpu.driver = driver;
        gpu.pci_address = address;
        if depth == Depth::Summary(CollectMode::Fast) && suspended(&device) {
            // Some supported kernels power a device up when a sysfs sensor is read.
            // Mark every monitor of this known device so a class alias cannot wake it.
            for hwmon in entries(&device.join("hwmon")) {
                if let Ok(key) = fs::canonicalize(hwmon) {
                    temperatures.by_monitor.insert(key, Vec::new());
                }
            }
            adapters.push(gpu);
            continue;
        }
        gpu.utilization_percent = unsigned(&device, "gpu_busy_percent")
            .filter(|v| *v <= 100)
            .map(|v| v as f64);
        if gpu.utilization_percent.is_some() {
            gpu.utilization_source = Some("GPU busy".into());
        }
        collect_sensors(&mut gpu, &device, depth, temperatures);
        if depth == Depth::Detailed {
            collect_memory_and_clocks(&mut gpu, &device, &node);
        }
        adapters.push(gpu);
    }
    if pi.is_some() && adapters.iter().any(|a| a.driver.as_deref() == Some("v3d")) {
        adapters.retain(|a| !matches!(a.driver.as_deref(), Some("vc4" | "vc4-drm")));
    }
    adapters.extend(pci_names.into_iter().map(|(addr, name)| Adapter {
        pci_address: Some(addr),
        ..Adapter::named(name)
    }));
    if let Some(pi) = pi {
        if !adapters.iter().any(|a| a.name == pi) {
            adapters.push(Adapter::named(pi));
        }
    }
    adapters
}

fn collect_sensors(
    gpu: &mut Adapter,
    device: &Path,
    depth: Depth,
    temperatures: &mut TemperatureSnapshot,
) {
    for hwmon in entries(&device.join("hwmon")) {
        let monitor = text(hwmon.join("name")).unwrap_or_default();
        if !matches!(
            monitor.as_str(),
            "amdgpu" | "radeon" | "nouveau" | "nvidia" | "i915" | "xe"
        ) {
            continue;
        }
        for &(channel, ref label, t) in temperatures.inputs(&hwmon) {
            match (channel, label.as_str()) {
                (_, "junction" | "hotspot") => gpu.junction_temperature_c = Some(t),
                (1, "" | "edge" | "gpu") | (_, "edge") => gpu.temperature_c = Some(t),
                _ => {}
            }
        }
        if depth == Depth::Detailed {
            let power_w = unsigned(&hwmon, "power1_average")
                .or_else(|| unsigned(&hwmon, "power1_input"))
                .map(|v| v as f64 / 1e6);
            if let Some(watts) = power_w {
                gpu.power_w = Some(watts);
                gpu.power_scope = (monitor == "amdgpu").then(|| "SoC".into());
            }
            gpu.fan_rpm = unsigned(&hwmon, "fan1_input").or(gpu.fan_rpm);
            if monitor == "amdgpu" {
                gpu.graphics_clock_mhz = unsigned(&hwmon, "freq1_input").map(|v| v as f64 / 1e6);
                gpu.memory_clock_mhz = unsigned(&hwmon, "freq2_input").map(|v| v as f64 / 1e6);
            }
        }
    }
}
fn collect_memory_and_clocks(gpu: &mut Adapter, device: &Path, node: &Path) {
    gpu.dedicated_total_bytes = unsigned(device, "mem_info_vram_total");
    gpu.dedicated_used_bytes = unsigned(device, "mem_info_vram_used");
    if gpu.driver.as_deref() == Some("i915") {
        gpu.graphics_clock_mhz = unsigned(node, "gt_act_freq_mhz").map(|v| v as f64);
    }
    if gpu.driver.as_deref() == Some("xe") {
        for tile_dir in entries(device) {
            let Some(tile) = numbered(&tile_dir, "tile") else {
                continue;
            };
            for gt_dir in entries(&tile_dir) {
                if let (Some(gt), Some(mhz)) =
                    (numbered(&gt_dir, "gt"), unsigned(&gt_dir, "freq0/act_freq"))
                {
                    gpu.tile_clocks.push(TileClock { tile, gt, mhz });
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn joins_render_nodes_and_preserves_distinct_edge_and_junction() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let device = root.join("0000:01:00.0");
        let hwmon = device.join("hwmon/hwmon1");
        fs::create_dir_all(&hwmon).unwrap();
        for node in ["card0", "renderD128"] {
            fs::create_dir(root.join(node)).unwrap();
            symlink(&device, root.join(node).join("device")).unwrap();
        }
        for (n, v) in [
            ("name", "amdgpu"),
            ("temp1_input", "49000"),
            ("temp2_input", "68000"),
            ("temp2_label", "junction"),
        ] {
            fs::write(hwmon.join(n), v).unwrap();
        }
        fs::write(device.join("gpu_busy_percent"), "0").unwrap();
        fs::write(hwmon.join("power1_average"), "14500000").unwrap();
        let mut temperatures = TemperatureSnapshot::default();
        let readings = inventory(
            root,
            "0000:01:00.0 VGA compatible controller: AMD Radeon",
            &[],
            Depth::Detailed,
            &mut temperatures,
        );
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].name, "AMD Radeon");
        assert_eq!(readings[0].temperature_c, Some(49.0));
        assert_eq!(readings[0].junction_temperature_c, Some(68.0));
        assert_eq!(readings[0].utilization_percent, Some(0.0));
        assert_eq!(readings[0].power_w, Some(14.5));
        assert_eq!(readings[0].power_scope.as_deref(), Some("SoC"));
        // The class link is the same monitor; do not read a later temperature.
        let class = root.join("hwmon");
        fs::create_dir(&class).unwrap();
        symlink(&hwmon, class.join("hwmon1")).unwrap();
        fs::write(hwmon.join("temp2_input"), "91000").unwrap();
        assert_eq!(temperatures.legacy_hottest(&class, false), Some(68.0));
        let other = class.join("hwmon2");
        fs::create_dir(&other).unwrap();
        fs::write(other.join("name"), "nouveau").unwrap();
        fs::write(other.join("temp19_input"), "72000").unwrap();
        assert_eq!(temperatures.legacy_hottest(&class, false), Some(72.0));

        fs::create_dir(device.join("power")).unwrap();
        fs::write(device.join("power/runtime_status"), "suspended").unwrap();
        let mut fast = TemperatureSnapshot::default();
        let gpus = inventory(root, "", &[], Depth::Summary(CollectMode::Fast), &mut fast);
        assert_eq!(gpus.len(), 1);
        assert_eq!(gpus[0].utilization_percent, None);
        assert_eq!(gpus[0].temperature_c, None);
        assert_eq!(fast.legacy_hottest(&class, true), Some(72.0));
        symlink(&device, other.join("device")).unwrap();
        assert_eq!(fast.legacy_hottest(&class, true), None);
    }
    #[test]
    fn platform_devices_and_faulted_sensors_keep_their_identity() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for (node, driver) in [("card0", "vc4-drm"), ("card1", "v3d")] {
            let device = root.join(format!("dev-{driver}"));
            fs::create_dir(&device).unwrap();
            fs::create_dir(root.join(node)).unwrap();
            symlink(&device, root.join(node).join("device")).unwrap();
            symlink(format!("/drivers/{driver}"), device.join("driver")).unwrap();
        }
        let mut temperatures = TemperatureSnapshot::default();
        let readings = inventory(
            root,
            "",
            b"brcm,bcm2712",
            Depth::Summary(CollectMode::Fast),
            &mut temperatures,
        );
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].driver.as_deref(), Some("v3d"));
        assert_eq!(readings[0].utilization_percent, None);
        let device = root.join("dev-v3d");
        let hwmon = device.join("hwmon/hwmon0");
        fs::create_dir_all(&hwmon).unwrap();
        fs::write(hwmon.join("name"), "amdgpu").unwrap();
        fs::write(hwmon.join("temp1_input"), "84000").unwrap();
        fs::write(hwmon.join("temp1_fault"), "1").unwrap();
        let mut adapter = Adapter::default();
        collect_sensors(&mut adapter, &device, Depth::Detailed, &mut temperatures);
        assert_eq!(adapter.temperature_c, None);
    }

    #[test]
    fn headless_driver_evidence_does_not_require_pciutils_or_drm() {
        let tmp = tempfile::tempdir().unwrap();
        let control = tmp.path().join("nvidiactl");
        fs::write(&control, "").unwrap();
        assert!(!headless_nvidia(tmp.path(), &control));
        fs::write(tmp.path().join("version"), "NVRM version: NVIDIA").unwrap();
        assert!(headless_nvidia(tmp.path(), &control));
    }
}
