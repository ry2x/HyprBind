pub mod models;
pub mod parser;
pub mod source;

pub use models::{KeyBindEntry, KeyBindings, SearchOptions};
pub use parser::submap_name;

pub fn load_bindings() -> Result<KeyBindings, String> {
    let raw = source::fetch_hyprctl_binds().map_err(|e| e.to_string())?;
    parser::parse_binds_output(&raw).map_err(|e| format!("Invalid JSON from hyprctl -j binds: {e}"))
}
