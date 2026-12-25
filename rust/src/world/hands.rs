//! What the player sees of their own hands. In the axes of the eyes: X to the right, Y up and Z
//! towards the face, in metres.

use crate::prelude::*;

/// At arm's length of a phone: this many metres are one pixel of the picture.
pub const PHONE_AWAY: f32 = 0.15;
/// Half of the height of the picture, one metre away.
const HALF_VIEW: f32 = 0.726_542_5;
pub const PHONE_PIXEL: f32 = PHONE_AWAY * HALF_VIEW / 120.0;
/// Of the screen of the phone, in pixels of the picture.
pub const PHONE_SCREEN: (f32, f32) = (112.0, 200.0);
/// The corner of that screen once it is in front of the eyes.
pub const PHONE_CORNER: (f32, f32) = (188.0, 20.0);
const BEZEL: f32 = 6.0;

/// The left sleeve of who is always cold in the server room.
const SLEEVE: Look = stuff(T_WEAVE, v3(0.42, 0.5, 0.62), 3.0);

/// Where a point in front of the eyes falls in the picture. None behind them.
pub fn on_picture(p: Vec3) -> Option<(f32, f32)> {
    let scale = 120.0 / (HALF_VIEW * -p.z);
    (p.z < -0.02).then_some((160.0 + p.x * scale, 120.0 - p.y * scale))
}

/// The middle of the screen of the phone, from the pocket to the eyes. `sway` is in whole pixels, so
/// that the letters stay sharp while walking.
pub fn phone_pose(raise: f32, sway: (f32, f32)) -> Transform {
    let (width, height) = PHONE_SCREEN;
    let rest = v3(
        (PHONE_CORNER.0 + width * 0.5 - 160.0 + sway.0) * PHONE_PIXEL,
        (120.0 - PHONE_CORNER.1 - height * 0.5 + sway.1) * PHONE_PIXEL,
        -PHONE_AWAY,
    );
    let pocket = v3(0.13, -0.3, -0.1);
    // It swings out to the side and forward before it comes to the face.
    let bend = v3(0.21, -0.03, -0.27);
    let t = ease(raise);
    let at = pocket.lerp(bend, t).lerp(bend.lerp(rest, t), t);
    // The wrist turns later than the arm goes up, and settles a little after it.
    let turn = 1.0 - ease((raise - 0.25) / 0.75);
    let settle = (raise * PI).sin() * raise * (1.0 - raise);
    placed(at, v3(-62.0 * turn + 10.0 * settle, -48.0 * turn, -38.0 * turn - 14.0 * settle))
}

impl Mesh {
    /// The phone and the right hand around it, with the screen in the plane of Z = 0.
    pub fn phone_in_hand(&mut self) {
        let u = PHONE_PIXEL;
        let (width, height) = ((PHONE_SCREEN.0 + BEZEL * 2.0) * u, (PHONE_SCREEN.1 + BEZEL * 2.0) * u);
        let shell = Look { tint: v3(0.75, 0.8, 0.9), ..PLASTIC_DARK };
        self.soft(HERE, v3(width, height, 0.009), v3(0.0, 0.0, -0.005), 0.0042, shell);
        let glass = Look { tint: v3(0.04, 0.05, 0.06), ..PLASTIC_DARK };
        self.box_of(HERE, v3(PHONE_SCREEN.0 * u, PHONE_SCREEN.1 * u, 0.0006), v3(0.0, 0.0, -0.0003), glass);
        self.box_of(HERE, v3(0.002, 0.018, 0.004), v3(width * 0.5, 0.045, -0.005), IRON);

        let side = width * 0.5;
        // The palm behind it and the wrist below.
        let palm = [
            (v3(0.058, -0.158, -0.038), 0.03, 0.022),
            (v3(0.045, -0.115, -0.038), 0.036, 0.02),
            (v3(0.03, -0.07, -0.034), 0.044, 0.018),
            (v3(0.018, -0.02, -0.03), 0.042, 0.015),
            (v3(0.012, 0.012, -0.027), 0.034, 0.011),
        ];
        self.limb(&palm, Vec3::X, round(10), 1.0, SKIN);
        for (i, y) in [-0.058, -0.032, -0.006, 0.019].into_iter().enumerate() {
            let thin = [0.0068, 0.0078, 0.0082, 0.0076][i];
            let reach = [0.004, 0.001, 0.0, 0.002][i];
            let finger = [
                (v3(0.0, y - 0.006, -0.026), thin * 1.1, thin * 1.1),
                (v3(-side * 0.62, y, -0.022), thin * 1.08, thin),
                (v3(-side - 0.006 + reach, y + 0.004, -0.013), thin, thin),
                (v3(-side - 0.007 + reach, y + 0.006, -0.003), thin * 0.95, thin * 0.9),
                (v3(-side + 0.001 + reach, y + 0.007, 0.0045), thin * 0.7, thin * 0.55),
            ];
            self.limb(&finger, Vec3::Y, round(8), 1.0, SKIN);
        }
        // Along the edge, off the screen.
        let thumb = [
            (v3(0.05, -0.115, -0.026), 0.017, 0.016),
            (v3(side + 0.008, -0.08, -0.012), 0.0125, 0.013),
            (v3(side + 0.011, -0.045, 0.0), 0.0105, 0.0105),
            (v3(side + 0.008, -0.014, 0.0055), 0.0098, 0.0085),
            (v3(side + 0.003, 0.012, 0.0065), 0.0075, 0.0055),
            (v3(side + 0.001, 0.02, 0.006), 0.003, 0.0025),
        ];
        self.limb(&thumb, Vec3::X, round(9), 1.0, SKIN);
        let sleeve = [
            (v3(0.055, -0.145, -0.038), 0.036, 0.03),
            (v3(0.062, -0.165, -0.038), 0.042, 0.036),
            (v3(0.09, -0.26, -0.03), 0.05, 0.045),
            (v3(0.13, -0.38, -0.015), 0.058, 0.054),
        ];
        self.limb(&sleeve, Vec3::X, round(10), 1.0, SLEEVE)
    }
}
