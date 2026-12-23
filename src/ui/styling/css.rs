use eframe::egui;

fn parse_hex_color(hex: &str) -> Option<egui::Color32> {
    let s = hex.trim();
    let hex = s.strip_prefix('#').unwrap_or(s);
    if !hex.is_ascii() {
        return None;
    }
    let (red, green, blue, alpha) = match hex.len() {
        6 => {
            let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (red, green, blue, 255)
        }
        8 => {
            let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let alpha = u8::from_str_radix(&hex[6..8], 16).ok()?;
            (red, green, blue, alpha)
        }
        _ => return None,
    };
    Some(egui::Color32::from_rgba_unmultiplied(
        red, green, blue, alpha,
    ))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn parse_radius(s: &str) -> Option<u8> {
    s.trim().parse::<f32>().ok().map(|val| {
        // Floor then clamp to u8 range to avoid overflow and sign issues
        val.clamp(0.0, 255.0).floor() as u8
    })
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn parse_spacing(s: &str) -> Option<i8> {
    s.trim().parse::<f32>().ok().map(|val| {
        // Floor then clamp to i8 range to avoid overflow and sign issues
        val.clamp(f32::from(i8::MIN), f32::from(i8::MAX)).floor() as i8
    })
}

fn extract_vars(contents: &str) -> std::collections::HashMap<String, String> {
    contents
        .lines()
        .filter_map(|line| {
            let (_, declaration) = line.split_once("--")?;
            let (name, value) = declaration.split_once(':')?;
            let value = value.split_once(';').map_or(value, |(v, _)| v);
            Some((name.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

pub fn apply(style: &mut egui::Style, contents: &str) {
    let vars = extract_vars(contents);
    // Expected variables (all optional):
    // bg, fg, panel, accent, stroke, selection, radius, spacing
    let bg = vars.get("bg").and_then(|v| parse_hex_color(v));
    let fg = vars.get("fg").and_then(|v| parse_hex_color(v));
    let panel = vars.get("panel").and_then(|v| parse_hex_color(v));
    let accent = vars.get("accent").and_then(|v| parse_hex_color(v));
    let stroke = vars.get("stroke").and_then(|v| parse_hex_color(v));
    let selection = vars.get("selection").and_then(|v| parse_hex_color(v));
    let radius = vars.get("radius").and_then(|v| parse_radius(v));
    let spacing = vars.get("spacing").and_then(|v| parse_spacing(v));

    let mut visuals = style.visuals.clone();

    if let Some(fg) = fg {
        visuals.override_text_color = Some(fg);
    }
    if let Some(bg) = bg {
        visuals.extreme_bg_color = bg;
    }
    if let Some(panel) = panel {
        visuals.panel_fill = panel;
    }
    if let Some(accent) = accent {
        visuals.hyperlink_color = accent;
    }
    if let Some(selection_bg) = selection {
        visuals.selection.bg_fill = selection_bg;
    }
    if let Some(stroke_c) = stroke {
        visuals.selection.stroke.color = stroke_c;
    }

    // Widgets styling
    let apply_widget = |w: &mut egui::style::WidgetVisuals| {
        if let Some(fg) = fg {
            w.fg_stroke.color = fg;
        }
        if let Some(bg) = bg {
            w.weak_bg_fill = bg.gamma_multiply(0.6);
        }
        if let Some(panel) = panel {
            w.bg_fill = panel;
        }
        if let Some(stroke_c) = stroke {
            w.bg_stroke.color = stroke_c;
        }
        if let Some(r) = radius {
            w.corner_radius = egui::CornerRadius::same(r);
        }
    };

    apply_widget(&mut visuals.widgets.noninteractive);
    apply_widget(&mut visuals.widgets.inactive);
    apply_widget(&mut visuals.widgets.hovered);
    apply_widget(&mut visuals.widgets.active);
    apply_widget(&mut visuals.widgets.open);

    if let Some(sp) = spacing {
        style.spacing.item_spacing = egui::vec2(f32::from(sp), f32::from(sp));
        style.spacing.button_padding = egui::vec2(f32::from(sp), f32::from(sp));
        style.spacing.menu_margin = egui::Margin::same(sp);
        style.spacing.window_margin = egui::Margin::same(sp);
    }
    style.visuals = visuals;
}
