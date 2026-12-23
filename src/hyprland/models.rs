use serde::{Deserialize, Serialize};

// Search targets can be enabled independently.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchOptions {
    pub keybind: bool,
    pub command: bool,
    pub description: bool,
    pub submap: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            keybind: true,
            command: true,
            description: true,
            submap: true,
        }
    }
}

// Independent flags reported by hyprctl, including combinations.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BindFlags {
    pub locked: bool,
    pub mouse: bool,
    pub release: bool,
    pub repeat: bool,
    #[serde(rename = "longPress")]
    pub long_press: bool,
    pub non_consuming: bool,
    pub auto_consuming: bool,
    pub has_description: bool,
    pub catch_all: bool,
    pub allow_input_capture: bool,
}

#[derive(Debug, Serialize)]
pub struct KeyBindEntry {
    pub modifiers: String,
    pub key: String,
    pub keycode: u32,
    pub command: String,
    pub description: String,
    pub submap: String,
    pub submap_universal: bool,
    pub flags: BindFlags,
}

impl KeyBindEntry {
    pub fn submap_label(&self) -> &str {
        if self.submap_universal {
            "Universal"
        } else if self.submap.is_empty() {
            "Default"
        } else {
            &self.submap
        }
    }

    pub fn applies_to(&self, submap: &str) -> bool {
        self.submap_universal || self.submap == submap
    }

    pub fn matches(&self, lowercase_query: &str, options: SearchOptions) -> bool {
        let contains = |s: &str| s.to_lowercase().contains(lowercase_query);
        lowercase_query.is_empty()
            || (options.keybind && (contains(&self.modifiers) || contains(&self.key)))
            || (options.command && contains(&self.command))
            || (options.description && contains(&self.description))
            || (options.submap && contains(self.submap_label()))
    }
}

#[derive(Debug, Default, Serialize)]
pub struct KeyBindings {
    pub entries: Vec<KeyBindEntry>,
}
