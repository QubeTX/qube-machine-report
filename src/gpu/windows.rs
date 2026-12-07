//! One Windows adapter is identified by its DXGI LUID within the current boot.
//! PCI identity is used only to join vendor tooling, never to guess a SoC bus.

mod counters;
mod inventory;

use super::{nvidia, Adapter, Depth};
use crate::collectors::platform::windows::{get_gpus_fast, is_hardware_gpu};
use crate::CollectMode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

struct Device {
    luid: u64,
    // Linked adapters need per-physical-device attribution.
    single_physical: bool,
    vendor_id: u32,
    adapter: Adapter,
}

enum Reading {
    Inventory(Vec<Device>),
    Counters(counters::Sample),
    Nvidia(Vec<Adapter>),
}

pub(crate) struct Pending {
    receiver: Receiver<Reading>,
    deadline: Instant,
}

// A stuck native driver/provider cannot indefinitely delay a report. Limit the
// outstanding workers as well, for library clients collecting repeatedly.
static WORKERS: AtomicUsize = AtomicUsize::new(0);

fn spawn_probe(run: impl FnOnce() + Send + 'static) {
    if WORKERS
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |workers| {
            (workers < 12).then_some(workers + 1)
        })
        .is_err()
    {
        return;
    }
    struct Permit;
    impl Drop for Permit {
        fn drop(&mut self) {
            WORKERS.fetch_sub(1, Ordering::AcqRel);
        }
    }
    let permit = Permit;
    let _ = std::thread::Builder::new()
        .name("tr300-gpu".into())
        .spawn(move || {
            let _permit = permit;
            run();
        });
}

pub(crate) fn begin(depth: Depth, names: &[String]) -> Pending {
    let fast = depth == Depth::Summary(CollectMode::Fast);
    let budget = if fast {
        Duration::from_millis(300)
    } else {
        Duration::from_secs(3)
    };
    let deadline = Instant::now() + budget;
    let (sender, receiver) = mpsc::channel();
    let nvidia_hint = names
        .iter()
        .any(|s| s.to_ascii_lowercase().contains("nvidia"));
    if nvidia_hint {
        let tx = sender.clone();
        spawn_probe(move || {
            let _ = tx.send(Reading::Nvidia(nvidia::query(depth)));
        });
    }
    if !fast {
        let tx = sender.clone();
        spawn_probe(move || {
            let _ = tx.send(Reading::Counters(counters::sample(depth)));
        });
    }
    spawn_probe(move || {
        let Some(devices) = inventory::enumerate(depth) else {
            return;
        };
        let probe_nvidia = !nvidia_hint && devices.iter().any(|d| d.vendor_id == 0x10de);
        if sender.send(Reading::Inventory(devices)).is_ok()
            && probe_nvidia
            && Instant::now() < deadline
        {
            let _ = sender.send(Reading::Nvidia(nvidia::query(depth)));
        }
    });
    Pending { receiver, deadline }
}

impl Pending {
    pub(crate) fn finish(self, fallback_names: &[String]) -> (Vec<Adapter>, Option<f64>) {
        let mut devices = None;
        let mut pdh = counters::Sample::default();
        let mut nv = Vec::new();
        while let Ok(stage) = self
            .receiver
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
        {
            match stage {
                Reading::Inventory(value) => devices = Some(value),
                Reading::Counters(value) => pdh = value,
                Reading::Nvidia(value) => nv = value,
            }
        }
        // The existing JSON temperature is the hottest valid NVIDIA reading,
        // even when we lack enough identity evidence to enrich a particular GPU.
        let hottest = nv
            .iter()
            .filter_map(|g| g.temperature_c)
            .max_by(f64::total_cmp);
        let Some(devices) = devices else {
            for name in fallback_names {
                if is_hardware_gpu(name) && !nv.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
                    nv.push(Adapter::named(name));
                }
            }
            return (nv, hottest);
        };
        // If an NVIDIA device could not be mapped to a PCI address, adding an
        // uncorrelated vendor response could duplicate it or label the wrong GPU.
        if devices
            .iter()
            .any(|d| d.vendor_id == 0x10de && d.adapter.pci_address.is_none())
        {
            nv.retain(|g| {
                g.pci_address.is_some()
                    && devices
                        .iter()
                        .any(|d| d.vendor_id == 0x10de && d.adapter.pci_address == g.pci_address)
            });
        }
        // Never bind a vendor reading to a different vendor, even if a device
        // vanished and its bus address was reused between the two snapshots.
        nv.retain(|g| {
            !devices.iter().any(|d| {
                d.vendor_id != 0x10de
                    && g.pci_address.is_some()
                    && d.adapter.pci_address == g.pci_address
            })
        });
        let mut adapters: Vec<_> = devices
            .into_iter()
            .map(|mut d| {
                if d.single_physical {
                    if let Some(memory) = pdh.dedicated.get(&d.luid) {
                        d.adapter.dedicated_used_bytes = Some(*memory);
                    }
                    if let Some(memory) = pdh.shared.get(&d.luid) {
                        d.adapter.shared_used_bytes = Some(*memory);
                    }
                    if let Some(busy) = pdh.busiest_engine.get(&d.luid) {
                        d.adapter.utilization_percent = Some(*busy);
                        d.adapter.utilization_source = Some("busiest engine".into());
                    }
                }
                d.adapter
            })
            .collect();
        nvidia::enrich(&mut adapters, nv);
        (adapters, hottest)
    }
}

pub(super) fn collect(depth: Depth) -> Vec<Adapter> {
    let names = get_gpus_fast();
    begin(depth, &names).finish(&names).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_registry_fallback_only_if_hardware_inventory_was_unavailable() {
        let names = [
            "Stale GPU".into(),
            "Microsoft Remote Display Adapter".into(),
        ];
        for completed in [false, true] {
            let (tx, receiver) = mpsc::channel();
            if completed {
                tx.send(Reading::Inventory(Vec::new())).unwrap();
            }
            drop(tx);
            let (adapters, _) = Pending {
                receiver,
                deadline: Instant::now(),
            }
            .finish(&names);
            if completed {
                assert!(adapters.is_empty());
            } else {
                assert_eq!(adapters.len(), 1);
                assert_eq!(adapters[0].name, "Stale GPU");
            }
        }
    }

    #[test]
    fn ambiguous_identity_keeps_nvidia_aggregate_and_separate_adapters() {
        let (tx, receiver) = mpsc::channel();
        let first = Device {
            luid: 2,
            single_physical: true,
            vendor_id: 0x10de,
            adapter: Adapter::named("GPU"),
        };
        tx.send(Reading::Inventory(vec![first])).unwrap();
        let readings = [("0000:01:00.0", 52.0), ("0000:02:00.0", 72.0)].map(|(pci, c)| {
            let mut gpu = Adapter::named("GPU");
            gpu.temperature_c = Some(c);
            gpu.pci_address = Some(pci.into());
            gpu
        });
        tx.send(Reading::Nvidia(readings.into())).unwrap();
        drop(tx);
        let (adapters, hottest) = Pending {
            receiver,
            deadline: Instant::now(),
        }
        .finish(&[]);
        assert_eq!(adapters.len(), 1);
        assert_eq!(adapters[0].temperature_c, None);
        assert_eq!(hottest, Some(72.0));
    }
}
