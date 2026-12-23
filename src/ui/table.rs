use super::types::{ColumnVisibility, SortColumn, SortState};
use crate::hyprland::KeyBindEntry;
use crate::ui::styling::icons::{Icon, Keycap, keycap_for};
use eframe::egui;
use egui_extras::{Column, TableBuilder};

pub fn render_sort_button(
    ui: &mut egui::Ui,
    label: &str,
    column: SortColumn,
    sort_column: SortColumn,
    sort_state: SortState,
) -> bool {
    let mut button_text = label.to_string();
    let sort_indicator = if sort_column == column {
        match sort_state {
            SortState::Ascending => " ▲",
            SortState::Descending => " ▼",
            SortState::None => "",
        }
    } else {
        ""
    };
    button_text.push_str(sort_indicator);

    let button = egui::Button::new(egui::RichText::new(button_text).strong().size(14.0))
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(1.0_f32, ui.visuals().hyperlink_color));

    ui.add(button).clicked()
}

fn render_header_cell(
    ui: &mut egui::Ui,
    label: &str,
    column: SortColumn,
    sort_column: SortColumn,
    sort_state: SortState,
) -> bool {
    let rect = ui.max_rect();
    let bg_color = ui.visuals().panel_fill;
    ui.painter().rect_filled(rect, 0.0, bg_color);

    let mut clicked = false;
    ui.with_layout(
        egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true),
        |ui| {
            ui.add_space(8.0);
            clicked = render_sort_button(ui, label, column, sort_column, sort_state);
            ui.add_space(8.0);
        },
    );
    clicked
}

fn keycap(ui: &mut egui::Ui, key: &str) {
    let cap = keycap_for(key);
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(7, 4))
        .corner_radius(6.0)
        .fill(ui.visuals().widgets.inactive.bg_fill)
        .stroke(egui::Stroke::new(1.5_f32, ui.visuals().hyperlink_color))
        .show(ui, |ui| {
            let color = ui.visuals().strong_text_color();
            let label = |text: &str| egui::RichText::new(text).size(13.0).strong();
            match cap {
                Keycap::Text(text) => {
                    ui.label(label(text));
                }
                Keycap::Symbol(icon) => {
                    ui.add(icon.image(color, 16.0));
                }
                Keycap::Labeled(icon, text) => {
                    ui.add(icon.image(color, 18.0));
                    ui.label(label(text));
                }
                Keycap::Wheel(direction) => {
                    ui.add(Icon::Mouse.image(color, 18.0));
                    ui.add(direction.image(color, 16.0));
                }
            }
        })
        .response
        .on_hover_text(if cap == Keycap::Symbol(Icon::Super) {
            "Super (Win)"
        } else {
            key
        });
}

fn render_cell(ui: &mut egui::Ui, column: SortColumn, entry: &KeyBindEntry) {
    ui.add_space(8.0);
    match column {
        SortColumn::Keybind => {
            // Keep common four-modifier chords within the default column width.
            ui.spacing_mut().item_spacing.x = 4.0;
            for modifier in entry.modifiers.split('+').filter(|s| !s.is_empty()) {
                keycap(ui, modifier);
                ui.weak("+");
            }
            keycap(ui, &entry.key);
        }
        SortColumn::Description => {
            if entry.description.is_empty() {
                ui.weak("-");
            } else {
                ui.add(egui::Label::new(&entry.description).truncate());
            }
        }
        SortColumn::Command => {
            ui.add(egui::Label::new(egui::RichText::new(&entry.command).size(12.0)).truncate());
        }
        SortColumn::Submap => {
            let label = entry.submap_label();
            if entry.submap.is_empty() && !entry.submap_universal {
                ui.label(label);
            } else {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(label).color(ui.visuals().hyperlink_color),
                    )
                    .truncate(),
                );
            }
        }
    }
}

pub struct TableView<'a> {
    pub entries: &'a [KeyBindEntry],
    pub rows: &'a [usize],
    pub columns: ColumnVisibility,
    pub sort_column: SortColumn,
    pub sort_state: SortState,
    pub selected: Option<usize>,
    pub scroll_to_selected: bool,
}

pub fn render_table(ui: &mut egui::Ui, view: &TableView<'_>) -> Option<SortColumn> {
    let vis = view.columns;
    let columns = [
        (vis.keybind, SortColumn::Keybind, "Keybind", 296.0),
        (vis.submap, SortColumn::Submap, "Submap", 130.0),
        (
            vis.description,
            SortColumn::Description,
            "Description",
            300.0,
        ),
        (vis.command, SortColumn::Command, "Command", 300.0),
    ];
    let visible = columns.iter().filter(|col| col.0);
    let count = visible.clone().count();
    if count == 0 {
        ui.label("No visible columns. Open Options to select columns.");
        return None;
    }
    ui.style_mut().visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    let mut table = TableBuilder::new(ui)
        .id_salt(columns.map(|col| col.0))
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center));
    if view.scroll_to_selected
        && let Some(idx) = view.selected
    {
        table = table.scroll_to_row(idx, None);
    }
    for (i, &(_, _, _, width)) in visible.clone().enumerate() {
        let column = if i + 1 == count {
            Column::remainder()
        } else {
            Column::initial(width)
        };
        table = table.column(column.at_least(100.0).clip(true));
    }
    let mut clicked = None;
    table
        .header(35.0, |mut header| {
            for &(_, column, label, _) in visible.clone() {
                header.col(|ui| {
                    if render_header_cell(ui, label, column, view.sort_column, view.sort_state) {
                        clicked = Some(column);
                    }
                });
            }
        })
        .body(|body| {
            body.rows(32.0, view.rows.len(), |mut row| {
                let idx = row.index();
                let entry = &view.entries[view.rows[idx]];
                row.set_selected(view.selected == Some(idx));
                for &(_, column, _, _) in visible.clone() {
                    row.col(|ui| render_cell(ui, column, entry));
                }
            });
        });
    clicked
}
