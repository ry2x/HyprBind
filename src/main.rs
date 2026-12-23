mod app;
mod cli;
mod config;
mod hyprland;
mod ui;

#[cfg(test)]
mod tests;

use app::KeybindsApp;
use clap::Parser;
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let cli = cli::Cli::parse();
    if cli.run_gui() {
        return run_gui();
    }
    if let Err(error) = cli.run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
    Ok(())
}

fn run_gui() -> Result<(), eframe::Error> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 700.0])
        .with_title("HyprBind");

    if let Some(icon_data) = load_icon() {
        viewport = viewport.with_icon(icon_data);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "HyprBind",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(KeybindsApp::new(&cc.egui_ctx)))
        }),
    )
}

fn load_icon() -> Option<egui::IconData> {
    let (rgba, width, height) = ui::styling::load_app_logo_rgba()?;

    Some(egui::IconData {
        rgba,
        width,
        height,
    })
}
