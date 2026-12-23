use crate::{
    config::paths,
    ui::{Theme, styling::css},
};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

const CHECK_INTERVAL: Duration = Duration::from_secs(1);

pub struct ThemeLoader {
    path: PathBuf,
    next_check: Instant,
    applied: Option<(Theme, Option<SystemTime>)>,
    base: egui::Style,
}

impl ThemeLoader {
    pub fn new(ctx: &egui::Context) -> Self {
        Self {
            path: paths::css_path(),
            next_check: Instant::now(),
            applied: None,
            base: (*ctx.style()).clone(),
        }
    }

    pub fn update(&mut self, ctx: &egui::Context, theme: Theme, reload: bool) {
        let now = Instant::now();
        let changed = self.applied.is_none_or(|(previous, _)| previous != theme);
        if !reload && !changed && now < self.next_check {
            ctx.request_repaint_after(self.next_check - now);
            return;
        }
        self.next_check = now + CHECK_INTERVAL;
        ctx.request_repaint_after(CHECK_INTERVAL);
        let modified = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if !reload && self.applied == Some((theme, modified)) {
            return;
        }

        let mut style = self.base.clone();
        style.visuals = match theme {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        };
        if modified.is_some()
            && let Ok(contents) = fs::read_to_string(&self.path)
        {
            css::apply(&mut style, &contents);
        }
        ctx.set_style(style);
        self.applied = Some((theme, modified));
    }
}
