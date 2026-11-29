//! Account preferences shared by startup hooks and the configuration menu.

use std::{fs, io, path::PathBuf};

use crate::{CollectMode, Result};

fn flag_path(name: &str) -> Result<PathBuf> {
    // A first Windows logon can precede creation of RoamingAppData.
    #[cfg(windows)]
    let config = crate::trusted_process::windows_known_folder_with_flags(
        &winapi::um::knownfolders::FOLDERID_RoamingAppData,
        winapi::um::shlobj::KF_FLAG_DONT_VERIFY,
    )?;
    #[cfg(not(windows))]
    let config = dirs::config_dir().ok_or_else(|| {
        crate::AppError::config("Cannot locate the account's configuration directory")
    })?;

    Ok(config.join("tr300").join(name))
}

pub(crate) fn read_flag(name: &str) -> Result<bool> {
    match fs::symlink_metadata(flag_path(name)?) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn write_flag(name: &str, enabled: bool) -> Result<()> {
    let path = flag_path(name)?;
    if enabled {
        fs::create_dir_all(path.parent().expect("preference has a parent"))?;
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(error.into()),
        }
    } else {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

#[derive(Clone, Copy)]
pub enum ReportPreference {
    Default,
    Startup,
}

impl ReportPreference {
    fn modes(self) -> (&'static str, CollectMode, CollectMode) {
        match self {
            Self::Default => ("default-fast", CollectMode::Full, CollectMode::Fast),
            Self::Startup => ("startup-full", CollectMode::Fast, CollectMode::Full),
        }
    }

    pub fn mode(self) -> Result<CollectMode> {
        let (flag, default, alternative) = self.modes();
        Ok(if read_flag(flag)? {
            alternative
        } else {
            default
        })
    }

    pub fn set_mode(self, mode: CollectMode) -> Result<()> {
        let (flag, _, alternative) = self.modes();
        write_flag(flag, mode == alternative)
    }
}
