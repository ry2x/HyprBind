use crate::hyprland::parser::parse_binds_output;

#[test]
fn hyprland_057_lua_binds() -> serde_json::Result<()> {
    let binds = parse_binds_output(include_str!("fixtures/hyprlua.json"))?;
    assert_eq!(binds.entries.len(), 3);
    let first = &binds.entries[0];
    assert_eq!(first.modifiers, "SUPER");
    assert_eq!(first.key, "Return");
    assert_eq!(first.command, "HL.Dispatcher(exec_cmd) 17");
    assert!(first.flags.has_description);
    assert!(!first.submap_universal);
    assert!(binds.entries[1].flags.mouse);
    assert_eq!(binds.entries[2].submap, "gaming");
    assert_eq!(binds.entries[2].command, "function: 0x1234 33");
    Ok(())
}

#[test]
fn commands_keycodes_and_flags_survive_export() -> serde_json::Result<()> {
    let binds = parse_binds_output(include_str!("fixtures/binds.json"))?;
    assert_eq!(binds.entries[0].modifiers, "SUPER+SHIFT");
    assert_eq!(binds.entries[0].command, "exec kitty");
    assert_eq!(binds.entries[1].key, "code:28");
    assert_eq!(binds.entries[1].keycode, 28);
    assert!(binds.entries[1].flags.repeat);
    let entry = &binds.entries[2];
    assert!(
        entry.submap_universal
            && entry.flags.locked
            && entry.flags.long_press
            && entry.flags.release
    );
    let json = serde_json::to_value(&binds)?;
    assert_eq!(json["entries"][1]["submap"], "resize");
    assert_eq!(json["entries"][2]["submap_universal"], true);
    assert_eq!(json["entries"][2]["flags"]["longPress"], true);
    Ok(())
}

#[test]
fn xkb_modifier_masks() -> serde_json::Result<()> {
    for (mask, expected) in [
        (0, ""),
        (1, "SHIFT"),
        (2, "CAPS"),
        (4, "CTRL"),
        (8, "ALT"),
        (16, "MOD2"),
        (32, "MOD3"),
        (64, "SUPER"),
        (128, "MOD5"),
        (255, "SUPER+ALT+CTRL+SHIFT+CAPS+MOD2+MOD3+MOD5"),
    ] {
        let json = serde_json::json!([{"modmask": mask, "key": "Q", "dispatcher": "killactive"}]);
        assert_eq!(
            parse_binds_output(&json.to_string())?.entries[0].modifiers,
            expected
        );
    }
    Ok(())
}
