use crate::error::SettingsError;
use directories::ProjectDirs;
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub library_root: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config: PathBuf,
    pub database: PathBuf,
    pub logs: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, SettingsError> {
        let dirs = ProjectDirs::from("", "", "siren-player").ok_or(SettingsError::NoProjectDirs)?;
        Ok(Self {
            config: dirs.config_dir().join("config.toml"),
            database: dirs.data_local_dir().join("state.sqlite3"),
            logs: dirs.data_local_dir().join("logs"),
        })
    }
    pub fn prepare(&self) -> Result<(), SettingsError> {
        if let Some(parent) = self.config.parent() {
            fs::create_dir_all(parent)?;
        }
        if let Some(parent) = self.database.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir_all(&self.logs)?;
        Ok(())
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self, SettingsError> {
        match fs::read_to_string(path) {
            Ok(raw) => Ok(toml::from_str(&raw)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::write(
                    path,
                    "# Set the parent directory containing Monster Siren.\n# library_root = \"D:/Music\"\n",
                )?;
                Ok(Self::default())
            }
            Err(e) => Err(e.into()),
        }
    }
}
