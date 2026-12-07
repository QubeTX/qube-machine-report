use super::{trusted_windows_msiexec_path, StagedInstaller};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

/// Entry point used exclusively by the release's two native ARM64 setup files.
pub fn run_native_setup(msi: &[u8], digest: &str) -> i32 {
    let mut operation = "/i";
    let mut ui = None;
    let mut directory = None;
    for arg in std::env::args_os().skip(1) {
        let Some(text) = arg.to_str() else {
            return 1639;
        };
        match text.to_ascii_lowercase().as_str() {
            "/silent" | "/passive" => ui = Some("/passive"),
            "/verysilent" | "/quiet" | "/qn" => ui = Some("/qn"),
            "/norestart" | "/suppressmsgboxes" | "/restartexitcode=3010" => {}
            "/repair" if operation == "/i" => operation = "/famus",
            "/uninstall" if operation == "/i" => operation = "/x",
            arg if arg.starts_with("/dir=") && directory.is_none() => {
                let value = &text[5..];
                if !Path::new(value).is_absolute()
                    || value.contains('"')
                    || value.chars().any(char::is_control)
                {
                    return 1639;
                }
                // Windows Installer parses PROPERTY="value with spaces"; the
                // ordinary CRT's quoting of "PROPERTY=value with spaces" is
                // rejected as an invalid command line (1639).
                directory = Some(format!("APPLICATIONFOLDER=\"{value}\""));
            }
            _ => return 1639,
        }
    }
    let install = || -> io::Result<i32> {
        let staged = StagedInstaller::new("msi")?;
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(staged.path())?
            .write_all(msi)?;
        if staged.seal_and_hash()? != digest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Embedded MSI checksum mismatch",
            ));
        }
        let service = trusted_windows_msiexec_path()?;
        let mut cmd = Command::new(&service);
        crate::trusted_process::configure_environment(&mut cmd)?;
        cmd.current_dir(
            service
                .parent()
                .ok_or_else(|| io::Error::other("Invalid system directory"))?,
        )
        .arg(operation)
        .arg(staged.path())
        .arg("/norestart");
        if let Some(ui) = ui {
            cmd.arg(ui);
        }
        if let Some(directory) = directory {
            cmd.raw_arg(directory);
        }
        let code = cmd.status()?.code().unwrap_or(1603);
        staged.close()?;
        Ok(code)
    };
    match install() {
        Ok(code) => code,
        Err(error) => {
            if ui.is_none() {
                let message: Vec<u16> =
                    format!("TR-300 Setup could not start Windows Installer.\n{error}\0")
                        .encode_utf16()
                        .collect();
                let title: Vec<u16> = "TR-300 Setup\0".encode_utf16().collect();
                unsafe {
                    winapi::um::winuser::MessageBoxW(
                        std::ptr::null_mut(),
                        message.as_ptr(),
                        title.as_ptr(),
                        winapi::um::winuser::MB_ICONERROR,
                    );
                }
            }
            1603
        }
    }
}
