//! What of the window can be checked without one; `test_window.py` does the rest.

use super::session_tests::fresh_session;
use crate::gfx::rl::Presses;
use crate::prelude::*;

/// In every shape of window, the mouse on the middle of a row chooses that row, and beside the menu none.
#[test]
fn window_the_mouse_points_at_the_row_under_it_in_any_shape() {
    for (width, height) in SHAPES {
        let frame = Frame::of(width, height);
        let mut s = fresh_session();
        let rows = s.rows().len();
        for i in (0..rows).rev() {
            // Where the row is drawn, in pixels of the window.
            let row_middle = s.rows()[i].y + 6.0;
            let drawn = |x: f32, y: f32| {
                let (right, down) = frame.middle();
                (frame.left + (x + right) * frame.scale, frame.top + (y + down) * frame.scale)
            };
            let point = |s: &mut Session, at: (f32, f32)| {
                let (pointer_x, pointer_y) = frame.in_block(at);
                s.advance(TICK, Input { pointer_x, pointer_y, pointer_moved: true, ..Default::default() })
            };
            point(&mut s, drawn(160.0, row_middle));
            assert_eq!(s.cursor, i, "{width}x{height}");
            let other = s.rows()[(i + 1) % rows].y + 6.0;
            point(&mut s, drawn(60.0, other));
            assert_eq!(s.cursor, i, "{width}x{height}");
        }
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

#[test]
fn window_what_is_typed_and_erased_in_one_frame_keeps_the_order_of_the_keys() {
    const ERASES: i32 = 259;
    let typed = |keys: &[i32], letters| {
        let c = read_controls((0.0, 0.0), Presses::typing(keys, letters), |_| false);
        c.typed.keys().map(|key| key.unwrap_or('<')).collect::<String>()
    };
    assert_eq!(typed(&[65, ERASES, 66], "ab"), "A<B");
    assert_eq!(typed(&[65, 66, ERASES], "ab"), "AB<");
    assert_eq!(typed(&[340, 65, ERASES, 321], "A1"), "A<1");
    // A letter that repeats has no key of its own.
    assert_eq!(typed(&[], "a"), "A");
}
