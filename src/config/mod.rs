pub mod paths;
pub mod user;

use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};
pub use user::{UserConfig, load, save};

pub fn write_default_css(overwrite: bool) -> Result<PathBuf, String> {
    let path = paths::css_path();
    fs::create_dir_all(paths::config_dir())
        .map_err(|e| format!("Failed to create config dir: {e}"))?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .create_new(!overwrite)
        .open(&path)
        .map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                format!(
                    "CSS already exists at {} (use --write-default-css --force to overwrite)",
                    path.display()
                )
            } else {
                format!("Failed to open {}: {e}", path.display())
            }
        })?;
    file.write_all(include_bytes!("../../assets/hyprbind-theme.sample.css"))
        .map_err(|e| format!("Failed to write CSS: {e}"))?;
    Ok(path)
}
