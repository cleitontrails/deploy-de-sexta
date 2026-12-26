//! Same checks as the file part of `tests/verify_options.gd`.

use crate::prelude::*;

#[test]
fn settings_what_is_written_is_read_back() {
    let s = Settings { mouse_sensitivity: 1.7, volume: 0.35, fullscreen: false, frame_limit: 60, ..Settings::default() };
    assert!(Settings::parse(&s.format()) == s);
    let s = Settings { graphics: Graphics::Light, quality: Quality::High, is_high_too_heavy: true, ..s };
    assert!(Settings::parse(&s.format()) == s);
}

#[test]
fn settings_a_damaged_or_incomplete_file_falls_back_to_the_defaults() {
    assert!(Settings::parse("") == Settings::default());
    assert!(Settings::parse("\u{0}lixo [[ = \n=\n[audio\nvolume") == Settings::default());
    assert!(
        Settings::parse("[input]\nmouse_sensitivity=\"rapido\"\n[audio]\nvolume=nan\n[video]\nscreen=3\n") == Settings::default()
    );
    assert!(
        Settings::parse("[input]\nmouse_sensitivity=99\n[audio]\nvolume=-4\n")
            == Settings { mouse_sensitivity: 3.0, volume: 0.0, ..Default::default() }
    );
    assert!(Settings::parse("[input]\nmouse_sensitivity=1.5\n") == Settings { mouse_sensitivity: 1.5, ..Default::default() });
    // Nobody chose what the older versions wrote by themselves.
    assert!(Settings::default().fullscreen && Settings::parse("[video]\nfullscreen=false\n").fullscreen);
    assert!(!Settings::parse("[video]\nscreen=janela\n").fullscreen);
    // Only the two limits that the options offer.
    assert!(Settings::parse("[video]\nfps=60\n").frame_limit == 60);
    for wrong in ["0", "-30", "45", "144", "30.0", ""] {
        assert!(Settings::parse(&format!("[video]\nfps={wrong}\n")) == Settings::default());
    }
    for wrong in ["graphics=ultra", "graphics=", "quality=5", "high_too_heavy=1"] {
        assert!(Settings::parse(&format!("[video]\n{wrong}\n")) == Settings::default());
    }
    assert!(Settings::parse("mouse_sensitivity=1.5\n") == Settings::default());
}
