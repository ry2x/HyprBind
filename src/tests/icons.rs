use crate::ui::styling::icons::{Icon, Keycap, keycap_for};

#[test]
fn pc_modifier_keycaps() {
    assert_eq!(keycap_for("SUPER"), Keycap::Symbol(Icon::Super));
    assert_eq!(keycap_for("SHIFT"), Keycap::Labeled(Icon::Shift, "Shift"));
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
    assert_eq!(keycap_for("semicolon"), Keycap::Text(";"));
    assert_eq!(keycap_for("Return"), Keycap::Symbol(Icon::Enter));
    assert_eq!(keycap_for("enter"), keycap_for("RETURN"));
    assert_eq!(keycap_for("XF86AudioMute"), Keycap::Symbol(Icon::Mute));
    for key in ["A", "0", "F12", "code:32", "unknown", "mouse:275"] {
        assert_eq!(keycap_for(key), Keycap::Text(key));
    }
}
