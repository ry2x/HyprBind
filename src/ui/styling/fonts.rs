use egui::{Context, FontData, FontDefinitions, FontFamily};

pub fn setup_custom_fonts(ctx: &Context, fonts: Vec<FontData>) {
    if fonts.is_empty() {
        return;
    }
    let mut definitions = FontDefinitions::default();
    for (i, data) in fonts.into_iter().enumerate() {
        let name = format!("system-{i}");
        definitions.font_data.insert(name.clone(), data.into());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            definitions
                .families
                .entry(family)
                .or_default()
                .push(name.clone());
        }
    }
    ctx.set_fonts(definitions);
}
