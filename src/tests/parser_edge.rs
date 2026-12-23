use crate::hyprland::parser::parse_binds_output;

#[test]
fn invalid_row_rejects_entire_response_with_location() {
    let error =
        parse_binds_output(include_str!("fixtures/invalid.json")).expect_err("malformed JSON");
    assert_eq!(error.line(), 3);
    assert!(error.is_data());
}

#[test]
fn malformed_or_missing_fields_are_errors() {
    for json in [
        "",
        "bind\nmodmask: 64",
        "{}",
        "[",
        "[{}]",
        r#"[{"modmask":0,"key":"Q"}]"#,
        r#"[{"modmask":0,"key":"Q","dispatcher":"exit","submap_universal":"maybe"}]"#,
        r#"[{"modmask":0,"key":"Q","dispatcher":"exit","locked":0}]"#,
    ] {
        assert!(parse_binds_output(json).is_err(), "{json}");
    }
}

#[test]
fn catch_all_and_unknown_fields() -> serde_json::Result<()> {
    assert!(parse_binds_output("  []\n")?.entries.is_empty());
    let binds = parse_binds_output(
        r#"[{"key":"","modmask":0,"dispatcher":"exit","catch_all":true,
        "submap_universal":true,"extra":{"new":1},"description":"終了: \"test\""}]"#,
    )?;
    let entry = &binds.entries[0];
    assert_eq!(entry.key, "catchall");
    assert_eq!(entry.description, "終了: \"test\"");
    assert!(entry.submap_universal);
    assert_eq!(entry.command, "exit");
    Ok(())
}
