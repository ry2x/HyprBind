use super::{styling::icons::Icon, types::Theme};
use crate::config::UserConfig;
use eframe::egui;

#[derive(Default)]
pub struct OptionsActions {
    pub reload_css: bool,
    pub export: bool,
    pub changed: bool,
}

fn heading(ui: &mut egui::Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.add(icon.image(ui.visuals().hyperlink_color, 18.0));
        ui.heading(text);
    });
    ui.add_space(4.0);
}

fn targets(
    ui: &mut egui::Ui,
    keybind: &mut bool,
    description: &mut bool,
    command: &mut bool,
    submap: &mut bool,
    has_submaps: bool,
) {
    for (icon, label, value) in [
        (Icon::Keyboard, "Keybind", keybind),
        (Icon::Description, "Description", description),
        (Icon::Command, "Command", command),
        (Icon::Submap, "Submap", submap),
    ] {
        if icon == Icon::Submap && !has_submaps {
            continue;
        }
        ui.horizontal(|ui| {
            ui.add(icon.image(ui.visuals().text_color(), 14.0));
            ui.checkbox(value, label);
        });
    }
}

fn contents(ui: &mut egui::Ui, config: &mut UserConfig, has_submaps: bool) -> OptionsActions {
    let columns = &mut config.column_visibility;
    let search = &mut config.search_options;
    let before = (config.theme, *columns, *search, config.zen_mode);
    heading(ui, Icon::Theme, "Theme");
    let reload_css = ui
        .horizontal(|ui| {
            ui.add(Icon::Moon.image(ui.visuals().text_color(), 14.0));
            ui.selectable_value(&mut config.theme, Theme::Dark, "Dark");
            ui.add(Icon::Brighter.image(ui.visuals().text_color(), 14.0));
            ui.selectable_value(&mut config.theme, Theme::Light, "Light");
            ui.add_space(12.0);
            ui.button("Reload CSS").clicked()
        })
        .inner;
    ui.separator();
    heading(ui, Icon::Columns, "Visible Columns");
    targets(
        ui,
        &mut columns.keybind,
        &mut columns.description,
        &mut columns.command,
        &mut columns.submap,
        has_submaps,
    );
    ui.separator();
    heading(ui, Icon::Search, "Search Options");
    targets(
        ui,
        &mut search.keybind,
        &mut search.description,
        &mut search.command,
        &mut search.submap,
        has_submaps,
    );
    ui.separator();
    heading(ui, Icon::Eye, "ZEN Mode");
    if ui.button("Enable ZEN Mode").clicked() {
        config.zen_mode = true;
    }
    ui.separator();
    heading(ui, Icon::Export, "Export");
    let export = ui.button("Export JSON").clicked();
    OptionsActions {
        reload_css,
        export,
        changed: before != (config.theme, *columns, *search, config.zen_mode),
    }
}

pub fn show(
    ctx: &egui::Context,
    open: &mut bool,
    config: &mut UserConfig,
    has_submaps: bool,
) -> OptionsActions {
    ctx.show_viewport_immediate(
        egui::ViewportId::from_hash_of("options"),
        egui::ViewportBuilder::default()
            .with_title("HyprBind – Options")
            .with_min_inner_size([360.0, 380.0])
            .with_inner_size([480.0, 580.0]),
        |ctx, _| {
            if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                *open = false;
            }
            egui::CentralPanel::default()
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .show(ui, |ui| contents(ui, config, has_submaps))
                        .inner
                })
                .inner
        },
    )
}

pub fn export_modal(ctx: &egui::Context, result: &Result<String, String>) -> bool {
    let mut close =
        ctx.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape));
    egui::Window::new("JSON export")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            match result {
                Ok(path) => {
                    ui.label("JSON exported to");
                    ui.monospace(path);
                }
                Err(e) => {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
            }
            close |= ui.button("OK").clicked();
        });
    close
}
