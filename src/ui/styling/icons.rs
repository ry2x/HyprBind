// Monochrome assets use white strokes or fills for egui tinting.
macro_rules! icons {
    ($($variant:ident => $file:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Icon { $($variant),+ }

        impl Icon {
            pub fn image(self, color: egui::Color32, size: f32) -> egui::Image<'static> {
                let source = match self {
                    $(Self::$variant => egui::include_image!(concat!("../../../assets/icons/", $file, ".svg"))),+
                };
                egui::Image::new(source).fit_to_exact_size(egui::Vec2::splat(size)).tint(color)
            }
        }
    };
}

icons! {
    Super => "tabler/brand-windows", Shift => "lucide/arrow-big-up",
    Enter => "lucide/corner-down-left", Tab => "lucide/arrow-right-to-line", Backspace => "lucide/delete",
    Left => "lucide/arrow-left", Right => "lucide/arrow-right", Up => "lucide/arrow-up", Down => "lucide/arrow-down",
    MouseLeft => "keys/mouse-left", MouseRight => "keys/mouse-right", Mouse => "lucide/mouse",
    Louder => "lucide/volume-2", Quieter => "lucide/volume-1", Mute => "lucide/volume-x",
    MicMute => "lucide/mic-off", Brighter => "lucide/sun", Dimmer => "lucide/sun-dim",
    Next => "lucide/skip-forward", Previous => "lucide/skip-back", Play => "lucide/play", Pause => "lucide/pause",
    Settings => "lucide/settings", Search => "lucide/search", Clear => "lucide/x", List => "lucide/list", Eye => "lucide/eye",
    Theme => "lucide/palette", Moon => "lucide/moon", Columns => "lucide/columns-3", Keyboard => "lucide/keyboard",
    Description => "lucide/text-quote", Command => "lucide/terminal", Submap => "lucide/layers",
    Export => "lucide/download", Reload => "lucide/refresh-cw",
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keycap<'a> {
    Text(&'a str),
    Symbol(Icon),
    Labeled(Icon, &'a str),
    Wheel(Icon),
}

pub fn keycap_for(key: &str) -> Keycap<'_> {
    use Keycap::{Labeled, Symbol, Text, Wheel};

    const KEYS: &[(&str, Keycap<'static>)] = &[
        ("super", Symbol(Icon::Super)),
        ("shift", Labeled(Icon::Shift, "Shift")),
        ("ctrl", Text("Ctrl")),
        ("control", Text("Ctrl")),
        ("alt", Text("Alt")),
        ("semicolon", Text(";")),
        ("mouse:272", Labeled(Icon::MouseLeft, "Left")),
        ("mouse:273", Labeled(Icon::MouseRight, "Right")),
        ("mouse_up", Wheel(Icon::Up)),
        ("mouse_down", Wheel(Icon::Down)),
        ("mouse_left", Wheel(Icon::Left)),
        ("mouse_right", Wheel(Icon::Right)),
        ("return", Symbol(Icon::Enter)),
        ("enter", Symbol(Icon::Enter)),
        ("tab", Symbol(Icon::Tab)),
        ("backspace", Symbol(Icon::Backspace)),
        ("left", Symbol(Icon::Left)),
        ("right", Symbol(Icon::Right)),
        ("up", Symbol(Icon::Up)),
        ("down", Symbol(Icon::Down)),
        ("XF86AudioRaiseVolume", Symbol(Icon::Louder)),
        ("XF86AudioLowerVolume", Symbol(Icon::Quieter)),
        ("XF86AudioMute", Symbol(Icon::Mute)),
        ("XF86AudioMicMute", Symbol(Icon::MicMute)),
        ("XF86MonBrightnessUp", Symbol(Icon::Brighter)),
        ("XF86MonBrightnessDown", Symbol(Icon::Dimmer)),
        ("XF86AudioNext", Symbol(Icon::Next)),
        ("XF86AudioPrev", Symbol(Icon::Previous)),
        ("XF86AudioPlay", Symbol(Icon::Play)),
        ("XF86AudioPause", Symbol(Icon::Pause)),
    ];
    KEYS.iter()
        .find(|(name, _)| key.eq_ignore_ascii_case(name))
        .map_or(Text(key), |&(_, cap)| cap)
}
