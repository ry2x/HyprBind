use crate::{
    config::user::{self, UserConfig},
    ui::Theme,
};
use std::{fs, io};

#[test]
fn default_and_custom_roundtrip() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("nested/config.json");
    let mut cfg = UserConfig::default();
    assert_eq!(user::load_from(&path)?, cfg);
    user::save_to(&cfg, &path)?;
    assert_eq!(user::load_from(&path)?, cfg);
    cfg.theme = Theme::Light;
    cfg.font.family = "JetBrains Mono".into();
    cfg.column_visibility.command = true;
    cfg.column_visibility.submap = false;
    cfg.search_options.description = false;
    cfg.zen_mode = true;
    user::save_to(&cfg, &path)?;
    assert_eq!(user::load_from(&path)?, cfg);
    Ok(())
}

#[test]
fn partial_config_preserves_values_and_fills_nested_defaults() -> serde_json::Result<()> {
    let cfg: UserConfig = serde_json::from_str(
        r#"{
        "theme":"Light", "column_visibility":{"keybind":false},
        "search_options":{"command":false}, "font":{}, "future_option":42
    }"#,
    )?;
    assert_eq!(cfg.theme, Theme::Light);
    assert!(!cfg.zen_mode && cfg.font.family.is_empty());
    assert!(cfg.column_visibility.description && cfg.column_visibility.submap);
    assert!(!cfg.column_visibility.keybind && !cfg.column_visibility.command);
    assert!(cfg.search_options.keybind && cfg.search_options.submap);
    assert!(!cfg.search_options.command);
    assert_eq!(
        serde_json::from_str::<UserConfig>("{}")?,
        UserConfig::default()
    );
    Ok(())
}

#[test]
fn corrupt_config_is_distinct_from_missing_file() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.json");
    fs::write(&path, "{")?;
    assert_eq!(
        user::load_from(&path).expect_err("malformed JSON").kind(),
        io::ErrorKind::InvalidData
    );
    Ok(())
}
