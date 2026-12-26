use super::styling::icons::Icon;
use eframe::egui;

fn render_gradient_text(ui: &mut egui::Ui, text: &str, font_size: f32) {
    // Gradient colors derived from theme accent
    let accent = ui.visuals().hyperlink_color;
    let start_color = accent; // use accent as start
    let end_color = egui::Color32::from_rgb(
        u8::try_from(u16::midpoint(u16::from(accent.r()), 255)).unwrap_or(255),
        u8::try_from(u16::midpoint(u16::from(accent.g()), 255)).unwrap_or(255),
        u8::try_from(u16::midpoint(u16::from(accent.b()), 255)).unwrap_or(255),
    );

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let to_byte = |v: f32| -> u8 {
        // Clamp to [0, 255] and round to nearest before narrowing
        v.clamp(0.0, 255.0).round() as u8
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0; // No spacing between characters

        #[allow(clippy::cast_precision_loss)]
        let char_count = (text.len().saturating_sub(1)).max(1) as f32;

        for (i, ch) in text.chars().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f32 / char_count;

            // Interpolate color
            let r =
                to_byte(f32::from(start_color.r()).mul_add(1.0 - t, f32::from(end_color.r()) * t));
            let g =
                to_byte(f32::from(start_color.g()).mul_add(1.0 - t, f32::from(end_color.g()) * t));
            let b =
                to_byte(f32::from(start_color.b()).mul_add(1.0 - t, f32::from(end_color.b()) * t));
            let color = egui::Color32::from_rgb(r, g, b);

            ui.label(
                egui::RichText::new(ch.to_string())
                    .size(font_size)
                    .strong()
                    .color(color),
            );
        }
    });
}

pub fn render_header(
    ui: &mut egui::Ui,
    show_options_window: &mut bool,
    logo_texture: Option<&egui::TextureHandle>,
) -> bool {
    let mut reload = false;
    // Modern header with background
    let header_rect =
        egui::Rect::from_min_size(ui.min_rect().min, egui::vec2(ui.available_width(), 120.0));
    let header_bg = ui.visuals().panel_fill;
    ui.painter().rect_filled(header_rect, 0.0, header_bg);

    ui.add_space(15.0);

    // Title section
    ui.horizontal(|ui| {
        ui.add_space(20.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            // Display logo if available
            if let Some(texture) = logo_texture {
                let logo_size = 32.0;
                ui.add(
                    egui::Image::new(texture)
                        .max_width(logo_size)
                        .max_height(logo_size),
                );
            } else {
                ui.label(egui::RichText::new("").size(28.0));
            }

            // Add vertical offset to move text up
            ui.add_space(-2.0);

            // Render gradient text "HyprBind" tinted by accent color
            ui.vertical(|ui| {
                ui.add_space(-1.0); // Negative space to move text up
                render_gradient_text(ui, "HyprBind", 24.0);
            });
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(20.0);
            let color = ui.visuals().text_color();
            if ui
                .add(egui::Button::image(Icon::Settings.image(color, 18.0)).frame(false))
                .on_hover_text("Options")
                .clicked()
            {
                *show_options_window = !*show_options_window;
            }
            reload = ui
                .add(egui::Button::image(Icon::Reload.image(color, 18.0)).frame(false))
                .on_hover_text("Reload bindings (F5)")
                .clicked();
        });
    });
    ui.add_space(12.0);
    reload
}

const FIELD_HEIGHT: f32 = 34.0;
const FIELD_GAP: f32 = 10.0;

pub fn search_bar_id() -> egui::Id {
    egui::Id::unique("search_bar")
}

fn search_field(ui: &mut egui::Ui, query: &mut String, width: f32) -> bool {
    let margin = egui::Margin::symmetric(34, 0);
    let visuals = ui.visuals();
    let text = visuals.strong_text_color();
    let background = visuals
        .panel_fill
        .lerp_to_gamma(visuals.extreme_bg_color, 0.8);
    let hint = text.lerp_to_gamma(background, 0.32);
    let search_bar = egui::TextEdit::singleline(query)
        .id(search_bar_id())
        .hint_text("Search keybinds... ( / )")
        .text_color(text)
        .background_color(background)
        .margin(margin)
        .align(egui::Align2::LEFT_CENTER)
        .min_size(egui::vec2(0.0, FIELD_HEIGHT))
        .desired_width(width);
    let response = ui
        .scope(|ui| {
            let visuals = ui.visuals_mut();
            visuals.weak_text_color = Some(hint);
            visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0_f32, background.lerp_to_gamma(text, 0.22));
            ui.add(search_bar)
        })
        .inner;
    let inset = egui::vec2(f32::from(margin.left) * 0.5, 0.0);
    let center = response.rect.left_center() + inset;
    Icon::Search.image(hint, 16.0).paint_at(
        ui,
        egui::Rect::from_center_size(center, egui::Vec2::splat(16.0)),
    );

    if !query.is_empty() {
        let center = response.rect.right_center() - inset;
        let rect = egui::Rect::from_center_size(center, egui::Vec2::splat(26.0));
        let clear = egui::Button::image(Icon::Clear.image(text, 14.0)).frame(false);
        if ui
            .place(rect, clear)
            .on_hover_text("Clear search")
            .clicked()
        {
            query.clear();
            response.request_focus();
            return true;
        }
    }
    response.changed()
}

fn submap_picker(
    ui: &mut egui::Ui,
    names: &[String],
    selected: &mut Option<String>,
    width: f32,
) -> bool {
    let label = match selected.as_deref() {
        None => "All submaps",
        Some("") => "Default",
        Some(name) => name,
    };
    let visuals = ui.visuals_mut();
    let accent = visuals.hyperlink_color;
    let text = visuals.strong_text_color();
    let tint = if selected.is_some() { 0.30 } else { 0.16 };
    let widgets = &mut visuals.widgets;
    for (widget, weight) in [
        (&mut widgets.inactive, tint),
        (&mut widgets.hovered, tint + 0.08),
        (&mut widgets.active, tint + 0.12),
        (&mut widgets.open, tint + 0.12),
    ] {
        widget.weak_bg_fill = visuals.panel_fill.lerp_to_gamma(accent, weight);
        widget.bg_stroke = egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.65));
        widget.fg_stroke.color = text;
    }
    ui.spacing_mut().button_padding = egui::vec2(12.0, 0.0);
    let mut changed = false;
    egui::ComboBox::from_id_salt("submap")
        .width(width)
        .truncate()
        .selected_text(label)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(selected.is_none(), "All submaps")
                .clicked()
            {
                *selected = None;
                changed = true;
            }
            for name in std::iter::once("").chain(names.iter().map(String::as_str)) {
                let label = if name.is_empty() { "Default" } else { name };
                if ui
                    .selectable_label(selected.as_deref() == Some(name), label)
                    .clicked()
                {
                    *selected = Some(name.to_owned());
                    changed = true;
                }
            }
        });
    changed
}

pub fn render_search_bar(
    ui: &mut egui::Ui,
    query: &mut String,
    names: &[String],
    selected: &mut Option<String>,
) -> bool {
    let width = (ui.available_width() - 40.0).max(0.0);
    let picker_width = (width * 0.35).clamp(110.0, 164.0);
    let stacked = !names.is_empty() && width < picker_width + FIELD_GAP + 160.0;
    let search_width = if names.is_empty() || stacked {
        width
    } else {
        width - picker_width - FIELD_GAP
    };
    let changed = ui
        .scope(|ui| {
            ui.spacing_mut().interact_size.y = FIELD_HEIGHT;
            ui.spacing_mut().item_spacing.x = FIELD_GAP;
            let widgets = &mut ui.visuals_mut().widgets;
            for widget in [
                &mut widgets.inactive,
                &mut widgets.hovered,
                &mut widgets.active,
                &mut widgets.open,
            ] {
                widget.corner_radius = egui::CornerRadius::same(6);
                widget.expansion = 0.0;
            }
            let mut changed = ui
                .horizontal(|ui| {
                    ui.add_space(20.0);
                    let mut changed = search_field(ui, query, search_width);
                    if !names.is_empty() && !stacked {
                        changed |= submap_picker(ui, names, selected, picker_width);
                    }
                    changed
                })
                .inner;
            if stacked {
                changed |= ui
                    .horizontal(|ui| {
                        ui.add_space(20.0);
                        submap_picker(ui, names, selected, width)
                    })
                    .inner;
            }
            changed
        })
        .inner;
    ui.add_space(12.0);
    changed
}

pub fn render_stats_bar(ui: &mut egui::Ui, total: usize, showing: usize, active: Option<&str>) {
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        let color = ui.visuals().hyperlink_color;
        ui.add(Icon::List.image(color, 14.0));
        ui.label(format!("Total: {total}"));
        ui.add_space(10.0);
        ui.add(Icon::Eye.image(color, 14.0));
        ui.label(format!("Showing: {showing}"));
        if let Some(name) = active {
            ui.add_space(10.0);
            ui.add(Icon::Submap.image(color, 14.0));
            let name = if name.is_empty() { "Default" } else { name };
            ui.label(format!("Active: {name}"));
        }
    });
    ui.add_space(8.0);
    ui.separator();
}
