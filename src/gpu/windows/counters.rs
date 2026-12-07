use super::Depth;
use std::collections::HashMap;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::System::Performance::*;

#[derive(Default)]
pub(super) struct Sample {
    pub(super) busiest_engine: HashMap<u64, f64>,
    pub(super) dedicated: HashMap<u64, u64>,
    pub(super) shared: HashMap<u64, u64>,
}

pub(super) fn sample(depth: Depth) -> Sample {
    let mut sample = Sample::default();
    let Some(query) = Query::open() else {
        return sample;
    };
    let engines = query.counter(w!("\\GPU Engine(*)\\Utilization Percentage"));
    let (dedicated, shared) = if depth == Depth::Detailed {
        (
            query.counter(w!("\\GPU Adapter Memory(*)\\Dedicated Usage")),
            query.counter(w!("\\GPU Adapter Memory(*)\\Shared Usage")),
        )
    } else {
        (None, None)
    };
    if (engines.is_none() && dedicated.is_none() && shared.is_none()) || !query.collect() {
        return sample;
    }
    if let Some(counter) = dedicated {
        sample.dedicated = memory(counter);
    }
    if let Some(counter) = shared {
        sample.shared = memory(counter);
    }
    if let Some(counter) = engines {
        // Percentages are rates. Microsoft specifies at least one second between
        // snapshots; startup uses instantaneous driver readings instead.
        std::thread::sleep(Duration::from_secs(1));
        if query.collect() {
            sample.busiest_engine = utilization(values(counter));
        }
    }
    sample
}

struct Query(isize);

impl Query {
    fn open() -> Option<Self> {
        let mut handle = 0;
        let ok = unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut handle) } == 0;
        if ok {
            Some(Self(handle))
        } else {
            None
        }
    }

    fn counter(&self, path: PCWSTR) -> Option<isize> {
        let mut counter = 0;
        // English counter paths work on localized Windows. A wildcard counter
        // returns individual instance names through the array API.
        (unsafe { PdhAddEnglishCounterW(self.0, path, 0, &mut counter) } == 0).then_some(counter)
    }

    fn collect(&self) -> bool {
        unsafe { PdhCollectQueryData(self.0) == 0 }
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.0) };
    }
}

fn values(counter: isize) -> Vec<(String, f64)> {
    let mut bytes = 0;
    let mut count = 0;
    let mut status = unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None)
    };
    // Instance churn between the sizing and copy calls is normal.
    for _ in 0..3 {
        if status != PDH_MORE_DATA || bytes == 0 || bytes > 8 << 20 {
            break;
        }
        let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
        let start = buffer.as_mut_ptr();
        let capacity = buffer.len() * size_of::<u64>();
        status = unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                Some(start.cast()),
            )
        };
        if status != 0 {
            continue;
        }
        if count as usize > capacity / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() {
            break;
        }
        // The API puts both the records and their UTF-16 instance names into a
        // single, 8-byte aligned buffer owned for this entire iteration.
        let records = unsafe {
            std::slice::from_raw_parts(start.cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(), count as usize)
        };
        let end = start as usize + capacity;
        return records
            .iter()
            .filter_map(|record| {
                if !matches!(
                    record.FmtValue.CStatus,
                    PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
                ) {
                    return None;
                }
                let pointer = record.szName.as_ptr();
                let address = pointer as usize;
                if address < start as usize || address >= end || !address.is_multiple_of(2) {
                    return None;
                }
                let name = unsafe { std::slice::from_raw_parts(pointer, (end - address) / 2) };
                let len = name.iter().position(|&unit| unit == 0)?;
                let value = unsafe { record.FmtValue.Anonymous.doubleValue };
                (value.is_finite() && value >= 0.0)
                    .then(|| (String::from_utf16_lossy(&name[..len]), value))
            })
            .collect();
    }
    Vec::new()
}

// Match complete, adapter-level physical indices. Windows can also expose
// compute/remote adapters with counters that are absent from the DXGI census.
fn identity(parts: &mut std::str::Split<'_, char>) -> Option<u64> {
    if parts.next()? != "luid" {
        return None;
    }
    let high = u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok()?;
    let low = u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok()?;
    if parts.next()? != "phys" || parts.next()? != "0" {
        return None;
    }
    Some(u64::from(high) << 32 | u64::from(low))
}

fn memory(counter: isize) -> HashMap<u64, u64> {
    values(counter)
        .into_iter()
        .filter_map(|(name, bytes)| {
            let mut parts = name.split('_');
            let luid = identity(&mut parts)?;
            // The sampled bytes must be exactly representable and integral.
            (parts.next().is_none() && bytes <= (1u64 << 53) as f64 && bytes.fract() == 0.0)
                .then_some((luid, bytes as u64))
        })
        .collect()
}

fn utilization(values: Vec<(String, f64)>) -> HashMap<u64, f64> {
    let mut engines = HashMap::<(u64, u32), f64>::new();
    for (name, value) in values {
        let Some((pid, rest)) = name.strip_prefix("pid_").and_then(|s| s.split_once('_')) else {
            continue;
        };
        if pid.parse::<u32>().is_err() || !(0.0..=100.0).contains(&value) {
            continue;
        }
        let mut parts = rest.split('_');
        let Some(luid) = identity(&mut parts) else {
            continue;
        };
        if parts.next() != Some("eng") {
            continue;
        }
        let Some(engine) = parts.next().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        *engines.entry((luid, engine)).or_default() += value;
    }
    // Sum processes on the same engine, then choose the busiest engine of
    // each adapter. Independent engines can both be 100% busy.
    let mut busiest = HashMap::<u64, f64>::new();
    for ((luid, _), value) in engines {
        let entry = busiest.entry(luid).or_default();
        *entry = entry.max(value.min(100.0));
    }
    busiest
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_preserves_adapter_identity_and_zero() {
        let readings = [
            (1, 2, 0, 22.0),
            (3, 2, 0, 16.5),
            (3, 2, 1, 28.0),
            (9, 3, 0, 0.0),
            (9, 4, 0, 101.0),
        ]
        .map(|(pid, luid, engine, value)| {
            (
                format!("pid_{pid}_luid_0x0_0x{luid:x}_phys_0_eng_{engine}_engtype_3D"),
                value,
            )
        });
        let result = utilization(readings.into());
        assert_eq!(result.get(&2), Some(&38.5));
        assert_eq!(result.get(&3), Some(&0.0));
        assert!(!result.contains_key(&4));
    }
}
