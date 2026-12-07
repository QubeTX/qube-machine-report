use super::{Adapter, Depth, Device};
use crate::collectors::platform::windows::is_hardware_gpu;
use windows::core::{PCWSTR, PWSTR};
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Locate_DevNodeW, CM_LOCATE_DEVNODE_NORMAL, CR_SUCCESS,
};
use windows::Win32::Devices::Properties::{DEVPKEY_Device_LocationInfo, DEVPROP_TYPE_STRING};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE,
    DXGI_ERROR_NOT_FOUND,
};

pub(super) fn enumerate(depth: Depth) -> Option<Vec<Device>> {
    // The projections own all returned COM references and release them on drop.
    let factory = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }.ok()?;
    let mut result = Vec::new();
    let mut unreadable = false;
    for index in 0..128 {
        let device = match unsafe { factory.EnumAdapters1(index) } {
            Ok(device) => device,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(_) => {
                unreadable = true;
                break;
            }
        };
        let mut desc = DXGI_ADAPTER_DESC1::default();
        if unsafe { device.GetDesc1(&mut desc) }.is_err() {
            unreadable = true;
            continue;
        }
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let name = wide_string(&desc.Description);
        if !is_hardware_gpu(&name) {
            continue;
        }
        let mut adapter = Adapter::named(name);
        adapter.dedicated_total_bytes = Some(desc.DedicatedVideoMemory as u64);
        adapter.shared_limit_bytes = Some(desc.SharedSystemMemory as u64);
        let mut single_physical = false;
        if let Some(handle) = KernelAdapter::open(desc.AdapterLuid) {
            let mut count = D3DKMT_PHYSICAL_ADAPTER_COUNT::default();
            single_physical =
                handle.read(KMTQAITYPE_PHYSICALADAPTERCOUNT, &mut count) && count.Count == 1;
            if single_physical {
                if depth == Depth::Detailed || desc.VendorId == 0x10de {
                    adapter.pci_address = handle.pci_address();
                }
                handle.sensors(&mut adapter);
                if depth == Depth::Detailed {
                    let mut version = D3DKMT_KMD_DRIVER_VERSION::default();
                    if handle.read(KMTQAITYPE_KMD_DRIVER_VERSION, &mut version)
                        && version.DriverVersion > 0
                    {
                        let v = version.DriverVersion as u64;
                        adapter.driver_version = Some(format!(
                            "{}.{}.{}.{}",
                            v >> 48,
                            v >> 32 & 65535,
                            v >> 16 & 65535,
                            v & 65535
                        ));
                    }
                }
            }
        }
        let luid = (u64::from(desc.AdapterLuid.HighPart as u32) << 32)
            | u64::from(desc.AdapterLuid.LowPart);
        result.push(Device {
            luid,
            vendor_id: desc.VendorId,
            single_physical,
            adapter,
        });
    }
    (!unreadable || !result.is_empty()).then_some(result)
}

fn wide_string(chars: &[u16]) -> String {
    String::from_utf16_lossy(&chars[..chars.iter().position(|&c| c == 0).unwrap_or(chars.len())])
}

struct KernelAdapter(u32);

impl Drop for KernelAdapter {
    fn drop(&mut self) {
        // Exactly one successful open owns this handle.
        let _ = unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: self.0 }) };
    }
}

impl KernelAdapter {
    fn open(luid: LUID) -> Option<Self> {
        let mut request = D3DKMT_OPENADAPTERFROMLUID {
            AdapterLuid: luid,
            hAdapter: 0,
        };
        if unsafe { D3DKMTOpenAdapterFromLuid(&mut request) }.0 == 0 {
            Some(Self(request.hAdapter))
        } else {
            None
        }
    }

    // All callers pair the SDK selector with its corresponding initialized C
    // record. This is synchronous and the record lives through the API call.
    fn read<T>(&self, kind: KMTQUERYADAPTERINFOTYPE, value: &mut T) -> bool {
        let mut request = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.0,
            Type: kind,
            pPrivateDriverData: std::ptr::from_mut(value).cast(),
            PrivateDriverDataSize: std::mem::size_of::<T>() as u32,
        };
        unsafe { D3DKMTQueryAdapterInfo(&mut request) }.0 == 0
    }

    fn sensors(&self, adapter: &mut Adapter) {
        let mut data = D3DKMT_ADAPTER_PERFDATA::default();
        if !self.read(KMTQAITYPE_ADAPTERPERFDATA, &mut data) {
            return;
        }
        // A successful call can leave unsupported fields at zero, e.g. Intel
        // integrated adapters. A positive RPM capability distinguishes a stopped
        // fan from a driver which has no fan reading.
        let mut caps = D3DKMT_ADAPTER_PERFDATACAPS::default();
        self.read(KMTQAITYPE_ADAPTERPERFDATA_CAPS, &mut caps);
        if data.Temperature < 1500 && (data.Temperature > 0 || caps.TemperatureMax > 0) {
            adapter.temperature_c = Some(f64::from(data.Temperature) / 10.0);
        }
        if data.FanRPM > 0 || caps.MaxFanRPM > 0 {
            adapter.fan_rpm = Some(u64::from(data.FanRPM));
        }
        if data.MemoryFrequency > 0 {
            adapter.memory_clock_mhz = Some(data.MemoryFrequency as f64 / 1e6);
        }
        // The Windows "Power" member is tenths of a percentage, not watts.
    }

    fn pci_address(&self) -> Option<String> {
        let mut bdf = D3DKMT_ADAPTERADDRESS::default();
        if !self.read(KMTQAITYPE_ADAPTERADDRESS, &mut bdf) {
            return None;
        }
        let mut key = [0u16; 1024];
        let mut len = key.len() as u32;
        let mut pnp = D3DKMT_QUERY_PHYSICAL_ADAPTER_PNP_KEY {
            PhysicalAdapterIndex: 0,
            PnPKeyType: D3DKMT_PNP_KEY_HARDWARE,
            pDest: PWSTR(key.as_mut_ptr()),
            pCchDest: &mut len,
        };
        if !self.read(KMTQAITYPE_PHYSICALADAPTERPNPKEY, &mut pnp) {
            return None;
        }
        let key = wide_string(key.get(..usize::try_from(len).ok()?)?).to_ascii_uppercase();
        let (_, instance) = key.split_once("\\ENUM\\")?;
        // KMT returns the hardware settings key underneath the PnP devnode.
        let instance = instance
            .strip_suffix("\\DEVICE PARAMETERS")
            .unwrap_or(instance);
        if !instance.starts_with("PCI\\") {
            return None;
        }
        let instance: Vec<_> = instance.encode_utf16().chain(Some(0)).collect();
        let mut node = 0;
        if unsafe {
            CM_Locate_DevNodeW(
                &mut node,
                PCWSTR(instance.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            )
        } != CR_SUCCESS
        {
            return None;
        }
        // Microsoft's documented source for the segment is LocationInfo. Match
        // the location's B/D/F to the independent kernel query, even on localized
        // Windows. No PnP instance IDs or serial numbers leave this function.
        let mut location = [0u16; 256];
        let mut bytes = std::mem::size_of_val(&location) as u32;
        let mut ty = Default::default();
        if unsafe {
            CM_Get_DevNode_PropertyW(
                node,
                &DEVPKEY_Device_LocationInfo,
                &mut ty,
                Some(location.as_mut_ptr().cast()),
                &mut bytes,
                0,
            )
        } != CR_SUCCESS
            || ty != DEVPROP_TYPE_STRING
        {
            return None;
        }
        location_address(&wide_string(&location), &bdf)
    }
}

fn location_address(location: &str, bdf: &D3DKMT_ADAPTERADDRESS) -> Option<String> {
    let numbers: Vec<_> = location
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(str::parse::<u32>)
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    let (segment, address) = match numbers.as_slice() {
        [_, _, _] => (0, &numbers[..]),
        [segment, _, _, _] if *segment <= u32::from(u16::MAX) => (*segment, &numbers[1..]),
        _ => return None,
    };
    let (bus, dev, function) = (bdf.BusNumber, bdf.DeviceNumber, bdf.FunctionNumber);
    (bus < 256 && dev < 32 && function < 8 && address == [bus, dev, function])
        .then(|| format!("{segment:04x}:{bus:02x}:{dev:02x}.{function:x}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_segment_and_requires_independent_pci_match() {
        let bdf = D3DKMT_ADAPTERADDRESS {
            BusNumber: 1,
            DeviceNumber: 0,
            FunctionNumber: 0,
        };
        assert_eq!(
            location_address("PCI-Bus 1, Gerät 0, Funktion 0", &bdf).as_deref(),
            Some("0000:01:00.0")
        );
        assert_eq!(
            location_address("PCI segment 34 bus 1, device 0, function 0", &bdf).as_deref(),
            Some("0022:01:00.0")
        );
        assert_eq!(
            location_address("PCI bus 2, device 0, function 0", &bdf),
            None
        );
    }
}
