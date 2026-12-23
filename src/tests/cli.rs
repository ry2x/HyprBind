use crate::{
    cli::{Cli, dmenu_line},
    hyprland::parser::parse_binds_output,
};
use clap::Parser;

#[test]
fn output_modes_are_exclusive() {
    for args in [
        &["--json", "--dmenu"][..],
        &["--json", "--write-default-css"],
        &["--write-default-css", "--dmenu"],
        &["--force"],
        &["--submap", "resize"],
        &["--json", "--force"],
        &["--write-default-css", "--submap", "resize"],
        &["--dmenu", "--force"],
    ] {
        assert!(
            Cli::try_parse_from(std::iter::once("hyprbind").chain(args.iter().copied())).is_err(),
            "{args:?}"
        );
    }
    for args in [
        &["--json", "--submap", "resize"][..],
        &["--dmenu", "--submap", "default"],
        &["--write-default-css", "--force"],
    ] {
        assert!(
            Cli::try_parse_from(std::iter::once("hyprbind").chain(args.iter().copied())).is_ok()
        );
    }
}

#[test]
fn plain_text_dmenu_includes_submaps_and_no_extra_lines() -> serde_json::Result<()> {
    let mut bindings = parse_binds_output(include_str!("fixtures/binds.json"))?;
    let entries = &mut bindings.entries;
    assert_eq!(dmenu_line(&entries[0]), "SUPER + SHIFT + Return : Terminal");
    assert_eq!(
        dmenu_line(&entries[1]),
        "[resize] code:28 : resizeactive 10 0"
    );
    entries[2].description = "Reset\nmode".into();
    assert_eq!(
        dmenu_line(&entries[2]),
        "[Universal] CTRL + Escape : Reset mode"
    );
    Ok(())
}
