use anyhow::{Result, anyhow};
use serde::Deserialize;
use std::{fs, path::Path, path::PathBuf};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub library_root: PathBuf,
}

impl Settings {
    // 单独把load写出来方便test
    pub fn load() -> Result<Self> {
        let exe = std::env::current_exe()?;
        let config_toml = exe.parent().unwrap().join("config.toml");

        Self::load_from(&config_toml)
    }

    pub fn load_from(config_toml: &Path) -> Result<Self> {
        match fs::read_to_string(config_toml) {
            Ok(raw) => Ok(toml::from_str(&raw)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::write(
                    config_toml,
                    "# 设定一个包含 Monster Siren 的目录\n# library_root = \"D:/Music\"\n",
                )?;

                Err(anyhow!("请在{config_toml:?}中指定 library_root"))
            }
            Err(e) => Err(e.into()),
        }
    }
}
