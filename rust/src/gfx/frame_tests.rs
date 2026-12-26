//! The shape of the picture in the windows that there are.

use crate::prelude::*;

/// From a window that stands to two screens side by side, and the usual ones.
pub const SHAPES: [(f32, f32); 16] = [
    (320.0, 240.0),
    (960.0, 720.0),
    (1024.0, 768.0),
    (1280.0, 720.0),
    (1280.0, 800.0),
    (1280.0, 1024.0),
    (1366.0, 768.0),
    (1600.0, 900.0),
    (1920.0, 1080.0),
    (1920.0, 1200.0),
    (2560.0, 1080.0),
    (2560.0, 1440.0),
    (3440.0, 1440.0),
    (3840.0, 2160.0),
    (3840.0, 1080.0),
    (800.0, 1280.0),
];

#[test]
fn frame_fills_every_window_in_whole_pixels_without_bars() {
    for (width, height) in SHAPES {
        let f = Frame::of(width, height);
        let name = format!("{width}x{height}: {f:?}");
        assert!(f.scale >= 1.0 && f.scale.fract() == 0.0, "{name}");
        assert!(f.width >= BLOCK.0 && f.height >= BLOCK.1 && f.width % 2.0 == 0.0 && f.height % 2.0 == 0.0, "{name}");
        assert!(!f.has_bars() && f.left + f.width * f.scale >= width && f.top + f.height * f.scale >= height, "{name}");
        // What is left out is less than one of its pixels on each side, and nothing is stretched.
        assert!(f.left > -f.scale - 1.0 && f.top > -f.scale - 1.0, "{name}");
        let (across, up) = f.lens();
        assert!((across / up - f.width / f.height).abs() < 0.0001, "{name}");
        // Never less of the room than in 4:3.
        assert!(across >= HALF_VIEW * 4.0 / 3.0 - 0.0001 && up >= HALF_VIEW - 0.0001, "{name}");
    }
    let f = Frame::of(1920.0, 1080.0);
    assert!((f.width, f.height, f.scale, f.left, f.top) == (480.0, 270.0, 4.0, 0.0, 0.0));
    assert!(Frame::of(960.0, 720.0) == Frame { scale: 3.0, ..Frame::default() });
}

/// Windows that nobody has, but that a mouse can make.
#[test]
fn frame_of_an_absurd_window_is_never_larger_than_a_video_card_takes() {
    for (width, height) in [(4000.0, 100.0), (100.0, 4000.0), (1.0, 1.0), (0.0, 0.0), (200.0, 150.0), (7680.0, 240.0)] {
        let f = Frame::of(width, height);
        assert!(f.scale > 0.0 && f.width <= 970.0 && f.height <= 650.0, "{width}x{height}: {f:?}");
    }
    assert!(!Frame::of(200.0, 150.0).has_bars() && Frame::of(4000.0, 100.0).has_bars());
}

#[test]
fn frame_the_pictures_of_a_quality_grow_only_to_where_there_is_more_to_see() {
    assert!(Frame::of(960.0, 720.0).sized((960, 720)) == (960, 720));
    assert!(Frame::of(1920.0, 1080.0).sized((960, 720)) == (1280, 720));
    let (width, height) = Frame::of(800.0, 1280.0).sized((960, 720));
    assert!(width == 960 && height > 1500);
}

/// The view is a cone: it has to hold the four corners, where nothing may disappear.
#[test]
fn frame_what_is_in_the_corners_of_the_picture_is_drawn() {
    for (width, height) in SHAPES {
        let frame = Frame::of(width, height);
        let (across, up) = frame.lens();
        for turn in 0..12 {
            let ahead = forward_of(turn as f32 * TAU / 12.0);
            let right = v3(-ahead.z, 0.0, ahead.x);
            let view = View::of_player(Vec3::ZERO, ahead, frame);
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)] {
                for far in [0.1, 2.0, 15.0] {
                    let at = ahead.add(right.scale(across * x)).add(Vec3::Y.scale(up * y)).scale(far);
                    assert!(view.holds(at, 0.0), "{width}x{height}: {x}, {y} at {far}");
                }
            }
            assert!(!view.holds(ahead.scale(-3.0), 1.0));
        }
    }
}
