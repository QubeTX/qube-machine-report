use super::{Adapter, Depth};
use crate::collectors::command::{run_system_stdout, CommandTimeout};
use crate::collectors::platform::macos::{get_gpus_fast, is_rosetta_translated};
use serde_json::Value;

pub(super) fn collect(depth: Depth) -> Vec<Adapter> {
    let fast_names = || get_gpus_fast().into_iter().map(Adapter::named).collect();
    if matches!(depth, Depth::Summary(_)) {
        return fast_names();
    }
    // Only the explicit GPU command uses system_profiler here. Standard reports
    // continue sharing their existing profiler snapshot; startup uses ioreg.
    let native = is_rosetta_translated()
        .then(|| {
            run_system_stdout(
                "/usr/bin/arch",
                [
                    "-arm64",
                    "/usr/sbin/system_profiler",
                    "-json",
                    "SPDisplaysDataType",
                ],
                CommandTimeout::Slow,
            )
        })
        .flatten();
    let output = native.or_else(|| {
        run_system_stdout(
            "system_profiler",
            ["-json", "SPDisplaysDataType"],
            CommandTimeout::Slow,
        )
    });
    output
        .and_then(|s| serde_json::from_str(&s).ok())
        .map(|value| parse(&value))
        .filter(|a| !a.is_empty())
        .unwrap_or_else(fast_names)
}

fn display_text<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data[key].as_str().map(str::trim).filter(|s| !s.is_empty())
}

fn memory_bytes(value: &str) -> Option<u64> {
    let mut parts = value.split_whitespace();
    let count = parts.next()?.parse::<u64>().ok()?;
    let multiplier = match parts.next()? {
        "MB" | "MiB" => 1 << 20,
        "GB" | "GiB" => 1 << 30,
        _ => return None,
    };
    parts
        .next()
        .is_none()
        .then(|| count.checked_mul(multiplier))
        .flatten()
}

pub(crate) fn parse(snapshot: &Value) -> Vec<Adapter> {
    snapshot["SPDisplaysDataType"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let name = display_text(item, "sppci_model").or_else(|| display_text(item, "_name"))?;
            let mut gpu = Adapter::named(name);
            if name.starts_with("Apple M")
                || display_text(item, "spdisplays_vendor") == Some("sppci_vendor_Apple")
            {
                gpu.unified_memory = Some(true);
            } else {
                gpu.dedicated_total_bytes =
                    display_text(item, "spdisplays_vram").and_then(memory_bytes);
            }
            gpu.shared_limit_bytes =
                display_text(item, "spdisplays_vram_shared").and_then(memory_bytes);
            gpu.gpu_cores = item["sppci_cores"]
                .as_u64()
                .or_else(|| display_text(item, "sppci_cores")?.parse().ok());
            gpu.metal = display_text(item, "spdisplays_metal")
                .or_else(|| display_text(item, "spdisplays_mtlgpufamilysupport"))
                .or_else(|| display_text(item, "spdisplays_metalfamily"))
                .map(|value| {
                    let value = value.strip_prefix("spdisplays_").unwrap_or(value);
                    if let Some(family) = value.strip_prefix("mtlgpufamilymac") {
                        format!("Mac GPU family {family}")
                    } else {
                        value.replace('_', " ")
                    }
                });
            for display in item["spdisplays_ndrvs"].as_array().into_iter().flatten() {
                if display_text(display, "spdisplays_online") == Some("spdisplays_no") {
                    continue;
                }
                let name = display_text(display, "_name").unwrap_or("Display");
                let resolution = display_text(display, "_spdisplays_pixels")
                    .or_else(|| display_text(display, "_spdisplays_resolution"));
                gpu.displays
                    .push(resolution.map_or_else(|| name.to_owned(), |r| format!("{name} ({r})")));
            }
            Some(gpu)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integrated_and_discrete_memory_and_displays_remain_separate() {
        let snapshot = serde_json::json!({"SPDisplaysDataType":[
            {"sppci_model":"Apple M2","sppci_cores":"10","spdisplays_ndrvs":[{"_name":"Studio","_spdisplays_pixels":"5120 x 2880"}]},
            {"sppci_model":"AMD Radeon","spdisplays_vram":"8 GB"},
            {"sppci_model":"Intel Iris","spdisplays_vram_shared":"1536 MB","spdisplays_metalfamily":"spdisplays_mtlgpufamilymac2"}
        ]});
        let devices = parse(&snapshot);
        assert_eq!(devices[0].unified_memory, Some(true));
        assert_eq!(devices[0].gpu_cores, Some(10));
        assert_eq!(devices[0].displays, ["Studio (5120 x 2880)"]);
        assert_eq!(devices[1].dedicated_total_bytes, Some(8 << 30));
        assert_eq!(devices[2].dedicated_total_bytes, None);
        assert_eq!(devices[2].shared_limit_bytes, Some(1536 << 20));
        assert_eq!(devices[2].metal.as_deref(), Some("Mac GPU family 2"));
    }
}
