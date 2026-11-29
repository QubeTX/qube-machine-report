//! Account preferences shared by startup hooks and the configuration menu.

use std::{fs, io, io::Write, path::PathBuf};

use crate::{CollectMode, Result};

fn preference_path(name: &str) -> Result<PathBuf> {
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
    match fs::symlink_metadata(preference_path(name)?) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn write_flag(name: &str, enabled: bool) -> Result<()> {
    let path = preference_path(name)?;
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
    pub fn mode(self) -> Result<CollectMode> {
        match self {
            Self::Default => Ok(if read_flag("default-fast")? {
                CollectMode::Fast
            } else {
                CollectMode::Full
            }),
            Self::Startup => Ok(StartupMode::load()?
                .fixed_mode()
                .unwrap_or(CollectMode::Fast)),
        }
    }

    pub fn set_mode(self, mode: CollectMode) -> Result<()> {
        match self {
            Self::Default => write_flag("default-fast", mode == CollectMode::Fast),
            Self::Startup => match mode {
                CollectMode::Fast => StartupMode::Fast.save(),
                CollectMode::Full => StartupMode::Full.save(),
            },
        }
    }
}

#[non_exhaustive]
#[derive(Clone, Copy)]
pub enum StartupMode {
    Fast,
    Full,
    Auto,
}

impl StartupMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fast => "Fast",
            Self::Full => "Full",
            Self::Auto => "Auto",
        }
    }

    pub fn fixed_mode(self) -> Option<CollectMode> {
        match self {
            Self::Fast => Some(CollectMode::Fast),
            Self::Full => Some(CollectMode::Full),
            Self::Auto => None,
        }
    }

    pub fn load() -> Result<Self> {
        match fs::read_to_string(preference_path("startup-mode")?) {
            Ok(value) => Ok(match value.trim() {
                "Full" => Self::Full,
                "Auto" => Self::Auto,
                _ => Self::Fast,
            }),
            // An upgrade keeps the account's startup choice from TR-300 5.0.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Ok(if read_flag("startup-full")? {
                    Self::Full
                } else {
                    Self::Fast
                })
            }
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(self) -> Result<()> {
        let path = preference_path("startup-mode")?;
        let parent = path.parent().expect("preference has a parent");
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        writeln!(file, "{}", self.label())?;
        file.as_file().sync_all()?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }
}
