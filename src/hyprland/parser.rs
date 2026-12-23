use super::models::{BindFlags, KeyBindEntry, KeyBindings};
use serde::{Deserialize, Deserializer, de};

#[derive(Deserialize)]
struct RawBind {
    modmask: u32,
    key: String,
    dispatcher: String,
    #[serde(default)]
    arg: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    keycode: u32,
    #[serde(default)]
    submap: String,
    #[serde(default, deserialize_with = "bool_or_string")]
    submap_universal: bool,
    #[serde(flatten)]
    flags: BindFlags,
}

// Hyprland 0.57 can emit a quoted boolean for submap_universal.
fn bool_or_string<'de, D: Deserializer<'de>>(input: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value {
        Bool(bool),
        Text(String),
    }
    match Value::deserialize(input)? {
        Value::Bool(b) => Ok(b),
        Value::Text(s) => s.parse().map_err(de::Error::custom),
    }
}

// XKB core modifier masks in keycap display order.
const MODIFIERS: [(u32, &str); 8] = [
    (1 << 6, "SUPER"),
    (1 << 3, "ALT"),
    (1 << 2, "CTRL"),
    (1 << 0, "SHIFT"),
    (1 << 1, "CAPS"),
    (1 << 4, "MOD2"),
    (1 << 5, "MOD3"),
    (1 << 7, "MOD5"),
];

impl From<RawBind> for KeyBindEntry {
    fn from(raw: RawBind) -> Self {
        let mut modifiers = String::new();
        for (mask, name) in MODIFIERS {
            if raw.modmask & mask != 0 {
                if !modifiers.is_empty() {
                    modifiers.push('+');
                }
                modifiers.push_str(name);
            }
        }
        let mut command = raw.dispatcher;
        if !raw.arg.is_empty() {
            if !command.is_empty() {
                command.push(' ');
            }
            command.push_str(&raw.arg);
        }
        let key = if !raw.key.is_empty() {
            raw.key
        } else if raw.flags.catch_all {
            "catchall".into()
        } else {
            format!("code:{}", raw.keycode)
        };
        Self {
            modifiers,
            key,
            keycode: raw.keycode,
            command,
            description: raw.description,
            submap: raw.submap,
            submap_universal: raw.submap_universal,
            flags: raw.flags,
        }
    }
}

pub fn parse_binds_output(output: &str) -> Result<KeyBindings, serde_json::Error> {
    let binds: Vec<RawBind> = serde_json::from_str(output)?;
    Ok(KeyBindings {
        entries: binds.into_iter().map(Into::into).collect(),
    })
}

pub fn submap_name(name: &str) -> &str {
    match name.trim() {
        "default" => "",
        other => other,
    }
}
