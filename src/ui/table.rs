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
    let mut heading = egui::Atoms::new(egui::RichText::new(label).strong().size(14.0));
    let indicator = match (sort_column == column, sort_state) {
        (true, SortState::Ascending) => Some(Icon::Up),
        (true, SortState::Descending) => Some(Icon::Down),
        _ => None,
    };
    if let Some(icon) = indicator {
        heading.push_right(icon.image(ui.visuals().strong_text_color(), ICON_SIZE));
    }

    let button = egui::Button::new(heading)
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

const KEY_HEIGHT: f32 = 28.0;
const ICON_SIZE: f32 = 16.0;
const LARGE_ICON_SIZE: f32 = 18.0;
const ICON_GAP: f32 = 4.0;

fn keycap(ui: &mut egui::Ui, key: &str) {
    let cap = keycap_for(key);
    let (leading, symbol, text) = match cap {
        Keycap::Text(text) => (None, None, Some(text)),
        Keycap::Symbol(icon) => (None, Some(icon), None),
        Keycap::Labeled(icon, text) => (Some(icon), None, Some(text)),
        Keycap::Wheel(direction) => (Some(Icon::Mouse), Some(direction), None),
    };
    let prefix = if leading.is_some() {
        LARGE_ICON_SIZE + ICON_GAP
    } else {
        0.0
    };
    let label = text.map(|text| {
        egui::WidgetText::from(egui::RichText::new(text).size(13.0).strong()).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            f32::from(Keycap::MAX_WIDTH) - Keycap::HORIZONTAL_PADDING - prefix,
            egui::TextStyle::Body,
        )
    });
    let symbol_size = if symbol == Some(Icon::Shift) {
        LARGE_ICON_SIZE
    } else {
        ICON_SIZE
    };
    let content_width = prefix + label.as_ref().map_or(symbol_size, |galley| galley.size().x);
    let size = egui::vec2(f32::from(cap.width(content_width)), KEY_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect(
        rect,
        6.0,
        ui.visuals().widgets.inactive.bg_fill,
        egui::Stroke::new(1.5_f32, ui.visuals().hyperlink_color),
        egui::StrokeKind::Inside,
    );

    let color = ui.visuals().strong_text_color();
    let content =
        egui::Rect::from_center_size(rect.center(), egui::vec2(content_width, KEY_HEIGHT));
    if let Some(icon) = leading {
        let bounds = egui::Align2::LEFT_CENTER
            .align_size_within_rect(egui::Vec2::splat(LARGE_ICON_SIZE), content);
        icon.image(color, LARGE_ICON_SIZE).paint_at(ui, bounds);
    }
    if let Some(icon) = symbol {
        let bounds = egui::Align2::RIGHT_CENTER
            .align_size_within_rect(egui::Vec2::splat(symbol_size), content);
        icon.image(color, symbol_size).paint_at(ui, bounds);
    }
    if let Some(galley) = label {
        let bounds = egui::Align2::RIGHT_CENTER.align_size_within_rect(galley.size(), content);
        ui.painter().galley(bounds.min, galley, color);
    }
    response.on_hover_text(if cap == Keycap::Symbol(Icon::Super) {
        "Super (Win)"
    } else {
        key
    });
}

fn render_cell(ui: &mut egui::Ui, column: SortColumn, entry: &KeyBindEntry) {
    ui.add_space(8.0);
    match column {
        SortColumn::Keybind => {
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
        (vis.keybind, SortColumn::Keybind, "Keybind", 352.0),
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
