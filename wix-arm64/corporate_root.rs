//! Immediate MSI action for the per-user ARM64 package, before directory costing.
//! Resolve a major upgrade's destination from the Windows Installer service.

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

const UPGRADE: &str = "{93F465CB-7F66-4930-A773-FDA017E8FD64}";
const REPORT: &str = "{2EB04231-F655-42C0-863E-D5ED46E6C41B}";
const BIN: &str = "{13D45AEB-3A5D-471C-B185-63DB3B897C66}";

#[link(name = "msi")]
extern "system" {
    fn MsiGetPropertyW(session: u32, key: *const u16, value: *mut u16, size: *mut u32) -> u32;
    fn MsiSetPropertyW(session: u32, key: *const u16, value: *const u16) -> u32;
    fn MsiGetProductInfoW(
        product: *const u16,
        key: *const u16,
        value: *mut u16,
        size: *mut u32,
    ) -> u32;
    fn MsiGetComponentPathW(
        product: *const u16,
        component: *const u16,
        path: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn MsiEnumRelatedProductsW(
        upgrade: *const u16,
        reserved: u32,
        index: u32,
        product: *mut u16,
    ) -> u32;
    fn MsiCreateRecord(fields: u32) -> u32;
    fn MsiRecordSetStringW(record: u32, field: u32, value: *const u16) -> u32;
    fn MsiProcessMessage(session: u32, message_type: u32, record: u32) -> i32;
    fn MsiCloseHandle(handle: u32) -> u32;
}

fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain(Some(0)).collect()
}

fn read_string(read: impl FnOnce(*mut u16, *mut u32) -> bool) -> Option<OsString> {
    let mut buf = vec![0; 32768];
    let mut len = buf.len() as u32;
    (read(buf.as_mut_ptr(), &mut len) && (len as usize) < buf.len())
        .then(|| OsString::from_wide(&buf[..len as usize]))
}

fn log(session: u32, message: &str) {
    // Field 0 is the format string. Treat a path in field 1 as data.
    unsafe {
        let record = MsiCreateRecord(1);
        if record != 0 {
            MsiRecordSetStringW(record, 0, wide("TR-300 Corporate upgrade: [1]").as_ptr());
            MsiRecordSetStringW(record, 1, wide(message).as_ptr());
            MsiProcessMessage(session, 0x0400_0000, record);
            MsiCloseHandle(record);
        }
    }
}

fn previous_root(product: &[u16]) -> Option<PathBuf> {
    for (guid, is_file) in [(REPORT, true), (BIN, false)] {
        let component = wide(guid);
        let path = read_string(|buf, size| unsafe {
            MsiGetComponentPathW(product.as_ptr(), component.as_ptr(), buf, size) == 3
        })
        .map(PathBuf::from);
        if let Some(path) = path.filter(|p| p.is_absolute()) {
            let bin = if is_file {
                path.parent().filter(|_| {
                    path.file_name()
                        .is_some_and(|n| n.eq_ignore_ascii_case("report.exe"))
                })
            } else {
                Some(path.as_path())
            };
            if let Some(root) = bin
                .filter(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")))
                .and_then(Path::parent)
            {
                return Some(root.to_path_buf());
            }
        }
    }
    // Older releases may lack a registered report component or optional PATH.
    read_string(|buf, size| unsafe {
        MsiGetProductInfoW(
            product.as_ptr(),
            wide("InstallLocation").as_ptr(),
            buf,
            size,
        ) == 0
    })
    .map(PathBuf::from)
    .filter(|p| p.is_absolute())
}

fn resolve(session: u32) -> Result<(), &'static str> {
    let get = |name: &str| {
        read_string(|buf, size| unsafe {
            MsiGetPropertyW(session, wide(name).as_ptr(), buf, size) == 0
        })
        .ok_or("cannot read installer session properties")
    };
    if !get("APPLICATIONFOLDER")?.is_empty() {
        return Ok(()); // An explicitly supplied folder takes precedence.
    }
    let previous = get("WIX_UPGRADE_DETECTED")?;
    if previous.is_empty() {
        return Ok(());
    }
    // Verify the detected ProductCode against the known Corporate family,
    // including its cardinality, before trusting any registered destination.
    let mut found = [0; 39];
    let mut other = [0; 39];
    let upgrade = wide(UPGRADE);
    if unsafe { MsiEnumRelatedProductsW(upgrade.as_ptr(), 0, 0, found.as_mut_ptr()) } != 0
        || unsafe { MsiEnumRelatedProductsW(upgrade.as_ptr(), 0, 1, other.as_mut_ptr()) } != 259
        || !previous.eq_ignore_ascii_case(&OsString::from_wide(&found[..38]))
    {
        return Err("cannot establish exactly one previous Corporate product");
    }
    let root = previous_root(&found).ok_or("the previous product has no registered destination")?;
    if unsafe {
        MsiSetPropertyW(
            session,
            wide("APPLICATIONFOLDER").as_ptr(),
            wide(&root).as_ptr(),
        )
    } != 0
    {
        return Err("the installer rejected the registered destination");
    }
    log(
        session,
        &format!("using registered directory {}", root.display()),
    );
    Ok(())
}

#[no_mangle]
pub extern "system" fn ResolveCorporateRoot(session: u32) -> u32 {
    match resolve(session) {
        Ok(()) => 0,
        Err(error) => {
            log(session, error);
            1603
        }
    }
}
