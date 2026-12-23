use crate::{
    config,
    hyprland::{self, KeyBindEntry},
};
use clap::Parser;
use std::io::{self, Write};

/// Display Hyprland keybindings
#[derive(Debug, Parser)]
#[command(name = "HyprBind", version)]
// Each boolean corresponds to a separate CLI flag.
#[allow(clippy::struct_excessive_bools)]
pub struct Cli {
    /// Write the default CSS theme file
    #[arg(long, conflicts_with = "output")]
    write_default_css: bool,

    /// Overwrite an existing CSS file with --write-default-css
    #[arg(long, requires = "write_default_css", conflicts_with = "output")]
    force: bool,

    /// Print keybindings as JSON
    #[arg(short, long, group = "output")]
    json: bool,

    /// Print one plain-text line per binding for dmenu
    #[arg(short, long, group = "output")]
    dmenu: bool,

    /// Filter --json or --dmenu by NAME (use "default" for global bindings), including universal ones
    #[arg(
        long,
        value_name = "NAME",
        requires = "output",
        conflicts_with = "write_default_css"
    )]
    submap: Option<String>,
}

impl Cli {
    pub const fn run_gui(&self) -> bool {
        !(self.write_default_css || self.json || self.dmenu)
    }

    pub fn run(&self) -> Result<(), String> {
        if self.write_default_css {
            let path = config::write_default_css(self.force)?;
            println!("Default CSS written to {}", path.display());
            return Ok(());
        }
        let mut bindings = hyprland::load_bindings()?;
        if let Some(name) = &self.submap {
            bindings
                .entries
                .retain(|e| e.applies_to(hyprland::submap_name(name)));
        }
        self.write_bindings(&bindings, io::stdout().lock())
            .or_else(|e| {
                if e.kind() == io::ErrorKind::BrokenPipe {
                    Ok(())
                } else {
                    Err(e.to_string())
                }
            })
    }

    fn write_bindings(
        &self,
        bindings: &hyprland::KeyBindings,
        mut out: impl Write,
    ) -> io::Result<()> {
        if self.json {
            serde_json::to_writer_pretty(&mut out, bindings)?;
            writeln!(out)?;
        } else {
            for entry in &bindings.entries {
                writeln!(out, "{}", dmenu_line(entry))?;
            }
        }
        Ok(())
    }
}

pub fn dmenu_line(entry: &KeyBindEntry) -> String {
    let prefix = if entry.submap.is_empty() && !entry.submap_universal {
        String::new()
    } else {
        format!("[{}] ", entry.submap_label())
    };
    let mut keys = entry.modifiers.replace('+', " + ");
    if !keys.is_empty() {
        keys.push_str(" + ");
    }
    keys.push_str(&entry.key);
    let text = if entry.description.is_empty() {
        &entry.command
    } else {
        &entry.description
    };
    format!("{prefix}{keys} : {text}").replace(['\n', '\r'], " ")
}
