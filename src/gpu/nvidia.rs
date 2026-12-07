use super::{Adapter, ClockLimits, Depth};
use crate::collectors::command::{run_system_stdout, CommandTimeout};
use crate::CollectMode;
use std::time::{Duration, Instant};

const BASIC: &str = "pci.bus_id,name,temperature.gpu,utilization.gpu";
const DETAILED: &str = "pci.bus_id,name,temperature.gpu,utilization.gpu,driver_version,memory.total,memory.used,power.draw,clocks.current.graphics,pstate";
const LIMITS: &str = "clocks_event_reasons.sw_power_cap,clocks_event_reasons.sw_thermal_slowdown,clocks_event_reasons.hw_thermal_slowdown";

/// Normalize the padded PCI domain used by the NVIDIA driver to Linux BDF form.
pub(super) fn pci_address(raw: &str) -> Option<String> {
    let mut parts = raw.trim().split(':');
    let (domain, bus, slot) = (parts.next()?, parts.next()?, parts.next()?);
    let (device, function) = slot.split_once('.')?;
    if parts.next().is_some() || bus.len() != 2 || device.len() != 2 || function.len() != 1 {
        return None;
    }
    let domain = u16::from_str_radix(domain, 16).ok()?;
    let bus = u8::from_str_radix(bus, 16).ok()?;
    let device = u8::from_str_radix(device, 16).ok()?;
    let function = u8::from_str_radix(function, 16).ok()?;
    (device < 32 && function < 8)
        .then(|| format!("{domain:04x}:{bus:02x}:{device:02x}.{function:x}"))
}

pub(super) fn query(depth: Depth) -> Vec<Adapter> {
    let budget = match depth {
        Depth::Summary(CollectMode::Fast) => Duration::from_millis(300),
        _ => Duration::from_millis(1500),
    };
    let start = Instant::now();
    let run = |fields: &str| {
        let remaining = budget.checked_sub(start.elapsed())?;
        run_system_stdout(
            "nvidia-smi",
            [
                &format!("--query-gpu={fields}"),
                "--format=csv,noheader,nounits",
            ],
            CommandTimeout::Custom(remaining),
        )
    };
    let output = if depth == Depth::Detailed {
        run(&format!("{DETAILED},{LIMITS}"))
            .or_else(|| run(DETAILED))
            .or_else(|| run(BASIC))
    } else {
        run(BASIC)
    };
    output.map_or_else(Vec::new, |s| parse(&s))
}

fn parse(output: &str) -> Vec<Adapter> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(output.as_bytes());
    csv.records()
        .filter_map(|r| {
            let row = r.ok()?;
            if !matches!(row.len(), 4 | 10 | 13) {
                return None;
            }
            let text = |i| {
                row.get(i)
                    .filter(|s| !s.is_empty() && !s.starts_with('[') && *s != "N/A")
            };
            let number = |i| text(i)?.parse::<f64>().ok().filter(|v| v.is_finite());
            let mib = |i| text(i)?.parse::<u64>().ok()?.checked_mul(1 << 20);
            let active = |i| match text(i)? {
                "Active" => Some(true),
                "Not Active" => Some(false),
                _ => None,
            };
            let mut gpu = Adapter::named(text(1)?);
            gpu.pci_address = pci_address(text(0)?);
            gpu.temperature_c = number(2).filter(|v| (-20.0..150.0).contains(v));
            gpu.utilization_percent = number(3).filter(|v| (0.0..=100.0).contains(v));
            if gpu.utilization_percent.is_some() {
                gpu.utilization_source = Some("NVIDIA GPU".into());
            }
            gpu.driver = Some("NVIDIA".into());
            gpu.driver_version = text(4).map(str::to_owned);
            gpu.dedicated_total_bytes = mib(5);
            gpu.dedicated_used_bytes = mib(6);
            gpu.power_w = number(7).filter(|v| *v >= 0.0);
            gpu.power_scope = gpu.power_w.map(|_| "GPU".into());
            gpu.graphics_clock_mhz = number(8).filter(|v| *v >= 0.0);
            gpu.performance_state = text(9).map(str::to_owned);
            if row.len() == 13 {
                gpu.clock_limits = Some(ClockLimits {
                    software_power: active(10),
                    software_thermal: active(11),
                    hardware_thermal: active(12),
                });
            }
            Some(gpu)
        })
        .collect()
}

/// Join physical devices only on unambiguous PCI addresses. A driver's record
/// can also identify a headless GPU absent from the graphics inventory.
pub(super) fn enrich(adapters: &mut Vec<Adapter>, readings: Vec<Adapter>) {
    let addresses: Vec<_> = readings.iter().map(|r| r.pci_address.clone()).collect();
    for gpu in readings {
        let Some(address) = &gpu.pci_address else {
            continue;
        };
        if addresses.iter().flatten().filter(|s| *s == address).count() != 1 {
            continue;
        }
        let mut matches = adapters
            .iter_mut()
            .filter(|a| a.pci_address.as_ref() == Some(address));
        if let Some(a) = matches.next() {
            if matches.next().is_some() {
                continue;
            }
            a.driver_version = gpu.driver_version.or(a.driver_version.take());
            a.temperature_c = gpu.temperature_c.or(a.temperature_c);
            if gpu.utilization_percent.is_some() {
                a.utilization_percent = gpu.utilization_percent;
                a.utilization_source = gpu.utilization_source;
            }
            a.dedicated_total_bytes = gpu.dedicated_total_bytes.or(a.dedicated_total_bytes);
            a.dedicated_used_bytes = gpu.dedicated_used_bytes.or(a.dedicated_used_bytes);
            a.graphics_clock_mhz = gpu.graphics_clock_mhz.or(a.graphics_clock_mhz);
            if gpu.power_w.is_some() {
                a.power_w = gpu.power_w;
                a.power_scope = gpu.power_scope;
            }
            a.performance_state = gpu.performance_state;
            a.clock_limits = gpu.clock_limits;
        } else if !adapters
            .iter()
            .any(|a| a.pci_address.is_none() && a.name.eq_ignore_ascii_case(&gpu.name))
        {
            adapters.push(gpu);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_identical_cards_uses_pci_and_keeps_idle_distinct_from_missing() {
        let mut cards = parse("00000000:02:00.0,Test GPU,34,8\n00000000:01:00.0,Test GPU,43,7");
        let measurements = parse("0000:01:00.0,Test GPU,55,0\n0000:02:00.0,Test GPU,[N/A],15");
        enrich(&mut cards, measurements);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].utilization_percent, Some(15.0));
        assert_eq!(cards[1].utilization_percent, Some(0.0));
        assert_eq!(cards[1].temperature_c, Some(55.0));
        assert_eq!(
            parse("0000:01:00.0,Test GPU,NaN,N/A")[0].temperature_c,
            None
        );
    }
}
