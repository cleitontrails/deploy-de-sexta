//! The shape of the picture: as large as the window, whatever its proportions.
//!
//! Everything over the room is still laid out in blocks of 320 by 240. A window with other proportions has more
//! pixels around that block, never bars: the room takes them, and each text stays by its side of the screen.

use super::interface::Interface;
use super::rl;

/// The block that the menus and the texts are laid out in. The picture is never smaller.
pub const BLOCK: (f32, f32) = (320.0, 240.0);
/// Half of the height of the picture, one metre away: 72 degrees from top to bottom.
pub const HALF_VIEW: f32 = 0.726_542_5;
/// Past these there would be more picture than a video card holds: only there are bars left.
const WIDEST: f32 = 4.0;
const TALLEST: f32 = 0.5;

/// The size of the picture in its own pixels, and where it goes in the window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame {
    /// Always even, so that the block is in the middle in whole pixels.
    pub width: f32,
    pub height: f32,
    /// The pixels of the window for each one of the picture: whole, but in a window smaller than the block.
    pub scale: f32,
    /// The corner in the window. What does not fit in whole pixels is a little outside it.
    pub left: f32,
    pub top: f32,
}

/// The block alone, with one pixel for each of its own.
impl Default for Frame {
    fn default() -> Frame {
        Frame::of(BLOCK.0, BLOCK.1)
    }
}

impl Frame {
    /// For a window of this size.
    pub fn of(width: f32, height: f32) -> Frame {
        let (window_width, window_height) = (width.max(1.0), height.max(1.0));
        let shown_width = window_width.min(window_height * WIDEST);
        let shown_height = window_height.min(window_width / TALLEST);
        let mut scale = (shown_width / BLOCK.0).min(shown_height / BLOCK.1);
        if scale >= 1.0 {
            scale = scale.floor()
        }
        let even = |length: f32, least: f32| ((length / scale * 0.5 - 0.001).ceil() * 2.0).max(least);
        let (width, height) = (even(shown_width, BLOCK.0), even(shown_height, BLOCK.1));
        let corner = |window: f32, length: f32| ((window - length * scale) * 0.5).floor();
        Frame { width, height, scale, left: corner(window_width, width), top: corner(window_height, height) }
    }

    pub fn of_window() -> Frame {
        Frame::of(rl::screen_width() as f32, rl::screen_height() as f32)
    }

    pub fn aspect(self) -> f32 {
        self.width / self.height
    }

    /// How much of the room shows, from the middle to the right and to the top, one metre away. As much as in the
    /// block, and more to the sides or, in a window that stands, more up and down.
    pub fn lens(self) -> (f32, f32) {
        let block = BLOCK.0 / BLOCK.1;
        if self.aspect() >= block {
            (HALF_VIEW * self.aspect(), HALF_VIEW)
        } else {
            (HALF_VIEW * block, HALF_VIEW * block / self.aspect())
        }
    }

    /// How large a picture has to be to show the same as one of this size does in the block.
    pub fn sized(self, (width, height): (i32, i32)) -> (i32, i32) {
        let grown = |length: i32, by: f32| (length as f32 * by * 0.25).round() as i32 * 4;
        let (across, up) = self.lens();
        let block = HALF_VIEW * BLOCK.0 / BLOCK.1;
        (grown(width, across / block), grown(height, up / HALF_VIEW))
    }

    /// How far the block moves for its middle to be the one of the picture.
    pub fn middle(self) -> (f32, f32) {
        ((self.width - BLOCK.0) * 0.5, (self.height - BLOCK.1) * 0.5)
    }

    /// How far it moves for its bottom right corner to be the one of the picture.
    pub fn corner(self) -> (f32, f32) {
        (self.width - BLOCK.0, self.height - BLOCK.1)
    }

    /// A point of the window, in pixels of the block in the middle.
    pub fn in_block(self, (x, y): (f32, f32)) -> (f32, f32) {
        let middle = self.middle();
        ((x - self.left) / self.scale - middle.0, (y - self.top) / self.scale - middle.1)
    }

    /// Whether part of the window is left out of the picture.
    pub fn has_bars(self) -> bool {
        self.left > 0.0 || self.top > 0.0
    }
}

impl Interface {
    /// Draws a block so far from the top left corner of the picture.
    pub fn moved(&self, (right, down): (f32, f32), draw: impl FnOnce()) {
        rl::enter_place();
        rl::move_drawing(right, down, 0.0);
        draw();
        rl::leave_place()
    }

    /// Draws in the middle of the picture what is laid out in a block.
    pub fn in_middle(&self, draw: impl FnOnce()) {
        self.moved(self.frame.middle(), draw)
    }

    /// The whole picture.
    pub fn cover(&self, color: rl::Color) {
        self.fill(0.0, 0.0, self.frame.width, self.frame.height, color)
    }
}
