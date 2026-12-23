use crate::ui::styling::icons::{Icon, Keycap, keycap_for};

#[test]
fn pc_modifier_keycaps() {
    assert_eq!(keycap_for("SUPER"), Keycap::Symbol(Icon::Super));
    assert_eq!(keycap_for("SHIFT"), Keycap::Symbol(Icon::Shift));
    assert_eq!(keycap_for("Up"), Keycap::Symbol(Icon::Up));
    for (key, label) in [
        ("CTRL", "Ctrl"),
        ("Control", "Ctrl"),
        ("ALT", "Alt"),
        ("alt", "Alt"),
    ] {
        assert_eq!(keycap_for(key), Keycap::Text(label));
    }
}

#[test]
fn mouse_buttons_and_wheel_directions_are_distinct() {
    assert_eq!(
        keycap_for("mouse:272"),
        Keycap::Labeled(Icon::MouseLeft, "Left")
    );
    assert_eq!(
        keycap_for("mouse:273"),
        Keycap::Labeled(Icon::MouseRight, "Right")
    );
    assert_eq!(keycap_for("mouse_up"), Keycap::Wheel(Icon::Up));
    assert_eq!(keycap_for("MOUSE_DOWN"), Keycap::Wheel(Icon::Down));
    assert_eq!(keycap_for("mouse_left"), Keycap::Wheel(Icon::Left));
    assert_eq!(keycap_for("mouse_right"), Keycap::Wheel(Icon::Right));
}

#[test]
fn special_keys_and_text_fallback() {
    for key in ["Escape", "escape", "ESCAPE", "Esc"] {
        assert_eq!(keycap_for(key), Keycap::Text("ESC"));
    }
    assert_eq!(keycap_for("semicolon"), Keycap::Text(";"));
    assert_eq!(keycap_for("Return"), Keycap::Symbol(Icon::Enter));
    assert_eq!(keycap_for("enter"), keycap_for("RETURN"));
    assert_eq!(keycap_for("XF86AudioMute"), Keycap::Symbol(Icon::Mute));
    for key in ["A", "0", "F12", "code:32", "unknown", "mouse:275"] {
        assert_eq!(keycap_for(key), Keycap::Text(key));
    }
}

#[test]
fn key_width_presets_group_related_keys_and_promote_long_labels() {
    for key in ["Q", "F12", "Up", "Escape"] {
        assert_eq!(keycap_for(key).width(22.0), 32);
    }
    for key in ["SUPER", "Alt", "Ctrl", "Return", "Tab", "Backspace"] {
        assert_eq!(keycap_for(key).width(16.0), 44);
    }
    assert_eq!(keycap_for("Shift").width(18.0), 68);
    for key in ["mouse:272", "mouse:273", "mouse_up", "mouse_down"] {
        assert_eq!(keycap_for(key).width(40.0), 68);
    }
    let key = keycap_for("MOD3");
    assert_eq!(key.width(36.0), 44);
    assert_eq!(key.width(38.0), 68);
    assert_eq!(key.width(90.0), 120);
    assert_eq!(key.width(150.0), 120);
}
