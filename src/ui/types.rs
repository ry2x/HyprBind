use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
pub enum SortColumn {
    Keybind,
    Description,
    Command,
    Submap,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
pub enum SortState {
    Ascending,
    Descending,
    None,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

// Columns can be toggled independently.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnVisibility {
    pub keybind: bool,
    pub description: bool,
    pub command: bool,
    pub submap: bool,
}

impl Default for ColumnVisibility {
    fn default() -> Self {
        Self {
            keybind: true,
            description: true,
            command: false,
            submap: true,
        }
    }
}
