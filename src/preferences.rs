//! Account preferences shared by startup hooks and the configuration menu.

use std::{
    fs, io,
    io::{Read, Write},
    path::{Path, PathBuf},
};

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
        match Self::read(&preference_path("startup-mode")?) {
            Ok(mode) => Ok(mode),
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

    fn read(path: &Path) -> io::Result<Self> {
        // Shell startup should stay fast even if the setting has been replaced
        // with a special file, link, or oversized file.
        const MAX_SIZE: u64 = 16;
        if !fs::symlink_metadata(path)?.is_file() {
            return Ok(Self::Fast);
        }
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        }
        let file = options.open(path)?;
        if !file.metadata()?.is_file() {
            return Ok(Self::Fast);
        }
        let mut bytes = Vec::new();
        file.take(MAX_SIZE + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_SIZE {
            return Ok(Self::Fast);
        }
        Ok(
            match std::str::from_utf8(&bytes).unwrap_or_default().trim() {
                "Full" => Self::Full,
                "Auto" => Self::Auto,
                _ => Self::Fast,
            },
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_mode_ignores_non_file_and_oversized_settings() {
        let fixture = tempfile::tempdir().unwrap();
        assert_eq!(StartupMode::read(fixture.path()).unwrap().label(), "Fast");
        let path = fixture.path().join("startup-mode");
        fs::write(&path, "Auto\n").unwrap();
        assert_eq!(StartupMode::read(&path).unwrap().label(), "Auto");
        fs::write(&path, format!("Auto{}", " ".repeat(64))).unwrap();
        assert_eq!(StartupMode::read(&path).unwrap().label(), "Fast");
    }
}
