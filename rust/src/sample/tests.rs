//! What a wrong number in the shapes would break.

use super::forms::*;
use super::monster::*;
use super::room::*;
use crate::prelude::*;

fn is_sound(f: &Form) {
    assert!(f.corners.len() < 65536, "{} corners do not fit the indices", f.corners.len());
    for c in &f.corners {
        for n in [c.at, c.normal, c.color, c.glow] {
            assert!(n.x.is_finite() && n.y.is_finite() && n.z.is_finite());
        }
        assert!(c.color.x >= 0.0 && (0.0..=1.001).contains(&c.lamp));
    }
}

#[test]
fn sample_daniel_is_too_long_but_fits_under_the_ceiling() {
    for i in 0..8 {
        let body = Body::build(Posture { stride: i as f32 / 8.0, pace: 1.0, reach: 0.0 });
        is_sound(&body.form);
        let high = body.form.corners.iter().map(|c| c.at.y).fold(f32::MIN, f32::max);
        let low = body.form.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min);
        assert!((1.95..DOOR_HEIGHT).contains(&high), "{high}");
        assert!((-0.03..0.03).contains(&low), "{low}");
    }
}

#[test]
fn sample_room_stays_inside_its_walls() {
    let plan = Plan::build(Font { glyphs: Vec::new() });
    let room = Room::build(&plan.solids);
    // Floor, ceiling, four walls, the board, three doors, twelve desks, planter and the rest.
    assert!(room.pieces.len() > 25);
    for f in room.pieces.iter().chain(&room.details) {
        is_sound(f);
        for c in &f.corners {
            assert!(c.at.x > SUPPORT.x - 0.3 && c.at.x < SUPPORT.x + SUPPORT.width + 0.3, "{:?}", c.at);
            assert!(c.at.z > SUPPORT.z - 0.3 && c.at.z < SUPPORT.z + SUPPORT.depth + 0.3, "{:?}", c.at);
        }
    }
}
