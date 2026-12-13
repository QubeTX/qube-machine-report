use super::{Adapter, Depth};
use crate::collectors::command::{run_system_output, run_system_stdout, CommandTimeout};
use crate::collectors::platform::macos::{get_gpus_fast, is_rosetta_translated};
use serde_json::Value;

pub(super) fn collect(depth: Depth) -> Vec<Adapter> {
    if let Depth::Summary(mode) = depth {
        let timeout = match mode {
            crate::CollectMode::Fast => CommandTimeout::Fast,
            crate::CollectMode::Full => CommandTimeout::Normal,
        };
        return adapters_with_activity(None, read_accelerators(timeout).as_ref(), || {
            get_gpus_fast(timeout)
        });
    }
    collect_with_profiler(display_snapshot).1
}

/// Standard reports share this profiler snapshot with their other collectors.
/// The independent driver query runs while system_profiler is gathering data.
pub(crate) fn collect_with_profiler(
    profiler: impl FnOnce() -> Option<Value>,
) -> (Option<Value>, Vec<Adapter>) {
    std::thread::scope(|scope| {
        let query = scope.spawn(|| read_accelerators(CommandTimeout::Normal));
        let snapshot = profiler();
        let registry = query.join().unwrap_or_default();
        let adapters = adapters_with_activity(snapshot.as_ref(), registry.as_ref(), || {
            get_gpus_fast(CommandTimeout::Normal)
        });
        (snapshot, adapters)
    })
}

fn display_snapshot() -> Option<Value> {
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
    output.and_then(|s| serde_json::from_str(&s).ok())
}

/// Sample only the accelerator roots. Children can contain other devices and
/// engine-specific counters do not describe whole-device utilization.
fn read_accelerators(timeout: CommandTimeout) -> Option<plist::Value> {
    run_system_output(
        "/usr/sbin/ioreg",
        ["-a", "-r", "-d", "1", "-c", "IOAccelerator"],
        timeout,
    )
    .filter(|output| output.status.success())
    .and_then(|output| plist::Value::from_reader_xml(output.stdout.as_slice()).ok())
}

fn adapters_with_activity(
    snapshot: Option<&Value>,
    registry: Option<&plist::Value>,
    fallback_names: impl FnOnce() -> Vec<String>,
) -> Vec<Adapter> {
    let entries = registry.and_then(plist::Value::as_array);
    let readings: Vec<_> = entries
        .into_iter()
        .flatten()
        .filter_map(accelerator_reading)
        .collect();
    let mut adapters = snapshot.map(parse).unwrap_or_default();
    if adapters.is_empty() {
        adapters.extend(readings.iter().map(|(name, _)| Adapter::named(*name)));
        if readings.is_empty() || entries.is_some_and(|entries| entries.len() != readings.len()) {
            // Some older drivers expose their model only via IOGPUDevice.
            // Preserve those names even when a different accelerator has stats.
            for name in fallback_names() {
                if !adapters
                    .iter()
                    .any(|gpu| gpu.name.eq_ignore_ascii_case(&name))
                {
                    adapters.push(Adapter::named(name));
                }
            }
        }
    }
    apply_activity(&mut adapters, &readings);
    adapters
}

fn accelerator_reading(entry: &plist::Value) -> Option<(&str, Option<f64>)> {
    let entry = entry.as_dictionary()?;
    let model = entry.get("model")?;
    let name = model
        .as_string()
        .or_else(|| std::str::from_utf8(model.as_data()?).ok())?
        .trim_end_matches('\0')
        .trim();
    if name.is_empty() {
        return None;
    }
    let usage = entry
        .get("PerformanceStatistics")
        .and_then(plist::Value::as_dictionary)
        .and_then(|stats| stats.get("Device Utilization %"))
        .and_then(|value| {
            value
                .as_unsigned_integer()
                .map(|n| n as f64)
                .or_else(|| value.as_real())
        })
        .filter(|n| (0.0..=100.0).contains(n));
    Some((name, usage))
}

fn apply_activity(adapters: &mut [Adapter], readings: &[(&str, Option<f64>)]) {
    for &(name, usage) in readings {
        let Some(usage) = usage else { continue };
        if readings
            .iter()
            .filter(|(n, _)| n.eq_ignore_ascii_case(name))
            .count()
            != 1
        {
            continue;
        }
        let mut matches = adapters
            .iter_mut()
            .filter(|gpu| gpu.name.eq_ignore_ascii_case(name));
        if let Some(gpu) = matches.next() {
            if matches.next().is_none() {
                gpu.utilization_percent = Some(usage);
                gpu.utilization_source = Some("IOAccelerator".into());
            }
        }
    }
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

fn parse(snapshot: &Value) -> Vec<Adapter> {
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
    fn whole_device_counter_matches_one_adapter_in_each_inventory() {
        let xml = br#"<?xml version="1.0"?><plist version="1.0"><dict><key>model</key><data>TTYA</data><key>PerformanceStatistics</key><dict><key>Device Utilization %</key><integer>0</integer><key>Renderer Utilization %</key><integer>80</integer></dict></dict></plist>"#;
        let entry = plist::Value::from_reader_xml(xml.as_slice()).unwrap();
        assert_eq!(accelerator_reading(&entry), Some(("M6", Some(0.0))));
        let mut gpus = vec![
            Adapter::named("Apple M6"),
            Adapter::named("AMD"),
            Adapter::named("AMD"),
        ];
        apply_activity(&mut gpus, &[("apple m6", Some(0.0)), ("AMD", Some(19.0))]);
        assert_eq!(gpus[0].utilization_percent, Some(0.0));
        assert!(gpus[1..].iter().all(|g| g.utilization_percent.is_none()));
        let mut single = [Adapter::named("AMD")];
        apply_activity(&mut single, &[("AMD", None), ("AMD", Some(34.0))]);
        assert_eq!(single[0].utilization_percent, None);
        for counter in [
            "<integer>101</integer>",
            "<integer>-1</integer>",
            "<string>0</string>",
        ] {
            let invalid = std::str::from_utf8(xml)
                .unwrap()
                .replace("<integer>0</integer>", counter);
            let entry = plist::Value::from_reader_xml(invalid.as_bytes()).unwrap();
            assert_eq!(accelerator_reading(&entry), Some(("M6", None)));
        }
    }

    #[test]
    fn incomplete_accelerator_inventory_preserves_legacy_names() {
        let xml = br#"<plist version="1.0"><array>
            <dict><key>model</key><string>Discrete GPU</string>
                <key>PerformanceStatistics</key><dict><key>Device Utilization %</key><real>41.5</real></dict>
            </dict>
            <dict><key>PerformanceStatistics</key><dict><key>Device Utilization %</key><integer>12</integer></dict></dict>
        </array></plist>"#;
        let registry = plist::Value::from_reader_xml(xml.as_slice()).unwrap();
        let adapters = adapters_with_activity(None, Some(&registry), || {
            vec!["Integrated GPU".into(), "Discrete GPU".into()]
        });
        assert_eq!(adapters.len(), 2);
        assert_eq!(adapters[0].utilization_percent, Some(41.5));
        assert_eq!(adapters[1].name, "Integrated GPU");
        assert_eq!(adapters[1].utilization_percent, None);
    }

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
