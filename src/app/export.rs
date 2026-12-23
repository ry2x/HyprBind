use crate::{config::paths, hyprland::KeyBindings};
use std::{fs, io, path::PathBuf, time::SystemTime};

pub fn write(bindings: &KeyBindings) -> io::Result<PathBuf> {
    let dir = paths::export_dir();
    fs::create_dir_all(&dir)?;
    let epoch = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = dir.join(format!("keybindings_{epoch}.json"));
    fs::write(&path, serde_json::to_vec_pretty(bindings)?)?;
    Ok(path)
}
