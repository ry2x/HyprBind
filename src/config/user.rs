use super::paths::config_path;
use crate::hyprland::SearchOptions;
use crate::ui::types::{ColumnVisibility, Theme};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FontConfig {
    pub family: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserConfig {
    pub theme: Theme,
    pub column_visibility: ColumnVisibility,
    pub search_options: SearchOptions,
    pub zen_mode: bool,
    pub font: FontConfig,
}

pub fn load() -> io::Result<UserConfig> {
    load_from(&config_path())
}

pub fn load_from(path: &Path) -> io::Result<UserConfig> {
    match fs::read(path) {
        Ok(data) => {
            serde_json::from_slice(&data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(UserConfig::default()),
        Err(e) => Err(e),
    }
}

pub fn save(cfg: &UserConfig) -> io::Result<()> {
    save_to(cfg, &config_path())
}

pub fn save_to(cfg: &UserConfig, path: &Path) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serde_json::to_vec_pretty(cfg)?)
}
