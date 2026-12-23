use super::sorting;
use crate::{
    config::{self, UserConfig},
    hyprland::{self, KeyBindings},
    ui::{SortColumn, SortState},
};

pub struct AppState {
    pub config: UserConfig,
    pub config_error: Option<String>,
    pub keybindings: KeyBindings,
    pub load_error: Option<String>,
    pub search_query: String,
    pub submaps: Vec<String>,
    pub active: Option<String>,
    pub submap: Option<String>,
    pub sort_column: SortColumn,
    pub sort_state: SortState,
    pub rows: Vec<usize>,
    pub selected_row: Option<usize>,
    pub show_options_window: bool,
    pub show_zen_info_modal: bool,
    pub export_result: Option<Result<String, String>>,
}

impl AppState {
    pub fn new() -> Self {
        let (config, config_error) = match config::load() {
            Ok(cfg) => (cfg, None),
            Err(e) => (
                UserConfig::default(),
                Some(format!(
                    "Could not load config.json ({e}). Autosave disabled."
                )),
            ),
        };
        let mut state = Self {
            config,
            config_error,
            keybindings: KeyBindings::default(),
            load_error: None,
            search_query: String::new(),
            submaps: Vec::new(),
            active: None,
            submap: None,
            sort_column: SortColumn::Keybind,
            sort_state: SortState::None,
            rows: Vec::new(),
            selected_row: None,
            show_options_window: false,
            show_zen_info_modal: false,
            export_result: None,
        };
        state.reload();
        state
    }

    pub fn reload(&mut self) {
        match hyprland::load_bindings() {
            Ok(bindings) => self.keybindings = bindings,
            Err(e) => {
                self.load_error = Some(format!("Failed to load keybindings: {e}"));
                return;
            }
        }
        self.load_error = None;
        self.submaps = self
            .keybindings
            .entries
            .iter()
            .filter(|e| !e.submap.is_empty())
            .map(|e| e.submap.clone())
            .collect();
        self.submaps.sort();
        self.submaps.dedup();
        if self.submap.as_ref().is_some_and(|s| {
            self.submaps.is_empty() || (!s.is_empty() && !self.submaps.contains(s))
        }) {
            self.submap = None;
        }
        self.active = hyprland::source::fetch_submap()
            .ok()
            .map(|s| hyprland::submap_name(&s).to_owned());
        self.refresh_rows();
    }

    pub fn refresh_rows(&mut self) {
        let mut options = self.config.search_options;
        options.submap &= !self.submaps.is_empty();
        self.rows = sorting::filter_and_sort(
            &self.keybindings.entries,
            &self.search_query,
            options,
            self.submap.as_deref(),
            self.active.as_deref(),
            self.sort_column,
            self.sort_state,
        );
        self.selected_row = None;
    }

    pub fn save_config(&mut self) {
        if self.config_error.is_none()
            && let Err(e) = config::save(&self.config)
        {
            self.config_error = Some(format!(
                "Could not save config.json ({e}). Autosave disabled."
            ));
        }
    }
}
