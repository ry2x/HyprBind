mod export;
mod fonts;
pub mod sorting;
mod state;
mod theme;

use crate::ui::{self, styling};
use eframe::egui;
use state::AppState;

pub struct KeybindsApp {
    state: AppState,
    logo_texture: Option<egui::TextureHandle>,
    theme: theme::ThemeLoader,
}

impl KeybindsApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let state = AppState::new();
        styling::fonts::setup_custom_fonts(ctx, fonts::resolve(&state.config.font.family));
        let logo_texture = styling::load_app_logo_rgba().map(|(rgba, width, height)| {
            let size = [width as usize, height as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
            ctx.load_texture("logo", image, egui::TextureOptions::LINEAR)
        });
        Self {
            state,
            logo_texture,
            theme: theme::ThemeLoader::new(ctx),
        }
    }

    fn handle_search_bar_focus(&self, ctx: &egui::Context) {
        let search_bar_focused = ctx.memory(|m| m.has_focus(ui::header::search_bar_id()));
        if !self.state.config.zen_mode
            && !search_bar_focused
            && ctx.input(|i| i.key_pressed(egui::Key::Slash))
        {
            ctx.memory_mut(|m| m.request_focus(ui::header::search_bar_id()));
            ctx.input_mut(|i| {
                i.events
                    .retain(|e| !matches!(e, egui::Event::Text(s) if s == "/"));
            });
        }
    }

    fn handle_keyboard_navigation(&mut self, ctx: &egui::Context, filtered_len: usize) {
        let search_bar_focused = ctx.memory(|m| m.has_focus(ui::header::search_bar_id()));
        if !search_bar_focused && !self.state.show_options_window && filtered_len > 0 {
            let mut sel = self.state.selected_row.unwrap_or(0);
            let changed = if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                sel = (sel + 1).min(filtered_len - 1);
                true
            } else if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                sel = sel.saturating_sub(1);
                true
            } else if ctx.input(|i| i.key_pressed(egui::Key::PageDown)) {
                sel = (sel + 10).min(filtered_len - 1);
                true
            } else if ctx.input(|i| i.key_pressed(egui::Key::PageUp)) {
                sel = sel.saturating_sub(10);
                true
            } else if ctx.input(|i| i.key_pressed(egui::Key::Home)) {
                sel = 0;
                true
            } else if ctx.input(|i| i.key_pressed(egui::Key::End)) {
                sel = filtered_len - 1;
                true
            } else {
                false
            };
            if changed {
                self.state.selected_row = Some(sel);
            }
        } else if filtered_len == 0 {
            self.state.selected_row = None;
        }
    }

    fn handle_options(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let state = &mut self.state;
        let mut reload_css = false;
        if state.show_options_window {
            let search = state.config.search_options;
            let actions = ui::options::show(
                ctx,
                &mut state.show_options_window,
                &mut state.config,
                !state.submaps.is_empty(),
            );
            if actions.changed {
                if state.config.zen_mode {
                    state.show_options_window = false;
                    state.show_zen_info_modal = true;
                }
                if search != state.config.search_options {
                    state.refresh_rows();
                }
                state.save_config();
                ctx.request_repaint();
            }
            reload_css = actions.reload_css;
            if actions.export {
                state.export_result = Some(
                    export::write(&state.keybindings)
                        .map(|p| p.display().to_string())
                        .map_err(|e| e.to_string()),
                );
                state.show_options_window = false;
            }
        }
        self.theme.update(ui, state.config.theme, reload_css);
        if let Some(result) = &state.export_result
            && ui::options::export_modal(ui.ctx(), result)
        {
            state.export_result = None;
        }
    }

    fn render_main_ui(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            let state = &mut self.state;
            let show_header = !state.config.zen_mode;
            let reload = show_header
                && ui::header::render_header(
                    ui,
                    &mut state.show_options_window,
                    self.logo_texture.as_ref(),
                );
            if reload || ui.input(|i| i.key_pressed(egui::Key::F5)) {
                state.reload();
            }
            for error in [&state.load_error, &state.config_error]
                .into_iter()
                .flatten()
            {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            let has_submaps = !state.submaps.is_empty();
            if show_header {
                if ui::header::render_search_bar(
                    ui,
                    &mut state.search_query,
                    &state.submaps,
                    &mut state.submap,
                ) {
                    state.refresh_rows();
                }
                let active = state.active.as_deref().filter(|_| has_submaps);
                ui::header::render_stats_bar(
                    ui,
                    state.keybindings.entries.len(),
                    state.rows.len(),
                    active,
                );
            }
            let previous = state.selected_row;
            let len = state.rows.len();
            self.handle_keyboard_navigation(ui.ctx(), len);
            let state = &mut self.state;
            let mut columns = state.config.column_visibility;
            columns.submap &= has_submaps;
            let view = ui::table::TableView {
                entries: &state.keybindings.entries,
                rows: &state.rows,
                columns,
                sort_column: state.sort_column,
                sort_state: state.sort_state,
                selected: state.selected_row,
                scroll_to_selected: previous != state.selected_row,
            };
            if let Some(column) = ui::table::render_table(ui, &view) {
                (state.sort_column, state.sort_state) =
                    sorting::next_sort_state(state.sort_column, column, state.sort_state);
                state.refresh_rows();
                ui.ctx().request_repaint();
            }
        });
    }
}

impl eframe::App for KeybindsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        let state = &mut self.state;
        if state.config.zen_mode && ctx.input(|i| i.key_pressed(egui::Key::Z)) {
            state.config.zen_mode = false;
            state.show_zen_info_modal = false;
            state.save_config();
        }
        if state.show_zen_info_modal {
            ui::zen::render_zen_info_modal(
                ctx,
                &mut state.show_zen_info_modal,
                &mut state.show_options_window,
            );
        }
        self.handle_search_bar_focus(ctx);
        self.handle_options(ui);
        self.render_main_ui(ui);
    }
}
