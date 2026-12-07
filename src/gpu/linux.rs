use super::{nvidia, Adapter, Depth, TileClock};
use crate::collectors::command::{run_system_stdout, CommandTimeout};
use crate::collectors::platform::linux::{
    hwmon_temp_channel_faulted, parse_lspci_gpu_line, raspberry_pi_gpu_from_compatible,
};
use crate::CollectMode;
use std::collections::BTreeMap;
use std::fs;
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

pub(super) fn collect(depth: Depth) -> Vec<Adapter> {
    let pci = run_system_stdout("lspci", ["-D"], CommandTimeout::Normal).unwrap_or_default();
    let compatible = fs::read("/sys/firmware/devicetree/base/compatible").unwrap_or_default();
    let mut adapters = inventory(Path::new("/sys/class/drm"), &pci, &compatible, depth);
    if !matches!(depth, Depth::Summary(CollectMode::Fast))
        && adapters.iter().any(|a| {
            a.driver.as_deref() == Some("nvidia") || a.name.to_ascii_lowercase().contains("nvidia")
        })
    {
        nvidia::enrich(&mut adapters, nvidia::query(depth));
    }
    adapters
}

fn inventory(drm: &Path, pci: &str, compatible: &[u8], depth: Depth) -> Vec<Adapter> {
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
        gpu.utilization_percent = unsigned(&device, "gpu_busy_percent")
            .filter(|v| *v <= 100)
            .map(|v| v as f64);
        if gpu.utilization_percent.is_some() {
            gpu.utilization_source = Some("GPU busy".into());
        }
        collect_sensors(&mut gpu, &device, depth);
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

fn collect_sensors(gpu: &mut Adapter, device: &Path, depth: Depth) {
    for hwmon in entries(&device.join("hwmon")) {
        let monitor = text(hwmon.join("name")).unwrap_or_default();
        if !matches!(
            monitor.as_str(),
            "amdgpu" | "radeon" | "nouveau" | "nvidia" | "i915" | "xe"
        ) {
            continue;
        }
        for channel in 1..=3 {
            if hwmon_temp_channel_faulted(&hwmon, channel) {
                continue;
            }
            let Some(milli) = text(hwmon.join(format!("temp{channel}_input")))
                .and_then(|s| s.parse::<i64>().ok())
            else {
                continue;
            };
            let t = milli as f64 / 1000.0;
            if !(-20.0..150.0).contains(&t) {
                continue;
            }
            let label = text(hwmon.join(format!("temp{channel}_label")))
                .unwrap_or_default()
                .to_ascii_lowercase();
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
        let readings = inventory(
            root,
            "0000:01:00.0 VGA compatible controller: AMD Radeon",
            &[],
            Depth::Detailed,
        );
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].name, "AMD Radeon");
        assert_eq!(readings[0].temperature_c, Some(49.0));
        assert_eq!(readings[0].junction_temperature_c, Some(68.0));
        assert_eq!(readings[0].utilization_percent, Some(0.0));
        assert_eq!(readings[0].power_w, Some(14.5));
        assert_eq!(readings[0].power_scope.as_deref(), Some("SoC"));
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
        let readings = inventory(root, "", b"brcm,bcm2712", Depth::Summary(CollectMode::Fast));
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
        collect_sensors(&mut adapter, &device, Depth::Detailed);
        assert_eq!(adapter.temperature_c, None);
    }
}
