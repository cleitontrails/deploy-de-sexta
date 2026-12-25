//! What of the window can be checked without one; `test_window.py` does the rest.

use crate::gfx::rl::Presses;
use crate::prelude::*;

#[test]
fn window_the_picture_is_centred_in_whole_multiples() {
    let cases = [
        ((960.0, 720.0), (0.0, 0.0, 3.0)),
        ((1920.0, 1080.0), (320.0, 60.0, 4.0)),
        ((1366.0, 768.0), (203.0, 24.0, 3.0)),
        ((2560.0, 1440.0), (320.0, 0.0, 6.0)),
        ((1280.0, 1024.0), (0.0, 32.0, 4.0)),
        ((240.0, 240.0), (0.0, 30.0, 0.75)),
    ];
    for ((width, height), expected) in cases {
        assert_eq!(picture_frame(width, height), expected, "{width}x{height}");
    }
}

#[test]
fn window_shift_and_ctrl_count_on_both_sides() {
    let with = |down: i32| read_controls((0.0, 0.0), Presses::default(), |key| key == down);
    // The numbers GLFW gives them: left and right.
    for shift in [340, 344] {
        assert!(with(shift).run && !with(shift).crouch);
    }
    for ctrl in [341, 345] {
        assert!(with(ctrl).crouch && !with(ctrl).run);
    }
}

#[test]
fn window_r_throws_a_click_fires_and_q_slams() {
    let with = |key: u8, click| read_controls((0.0, 0.0), Presses::of(i32::from(key), click), |_| false);
    assert!(with(b'R', false).throw_pressed && !with(b'R', false).slam_pressed);
    assert!(with(b'Q', false).slam_pressed && !with(b'Q', false).throw_pressed);
    assert!(with(0, true).fire_pressed && !with(0, true).throw_pressed);
    assert!(!with(b'R', false).fire_pressed && !with(b'E', false).throw_pressed);
}
