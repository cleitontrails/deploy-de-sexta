//! Daniel after too many Fridays: the grey blazer, the lanyard, the moustache and the grin of the
//! game on a body that is too long, with a belly that the blazer hardly holds. One smooth skin for each pose, made when the sample opens.
//! Origin at the feet, facing -Z.

use super::bake::*;
use super::forms::*;
use super::paint::*;
use crate::prelude::*;

const SKIN: Coat = stuff(A_SKIN, WHITE, 2.2);
const BLAZER: Coat = stuff(A_SUIT, WHITE, 1.5);
const LAPEL: Coat = stuff(A_SUIT, grey(0.62), 2.0);
const CLOTH: Coat = stuff(A_TROUSERS, WHITE, 1.2);
const SHOE: Coat = stuff(A_PLASTIC, grey(0.24), 3.0);
const NAIL: Coat = stuff(A_PLASTIC, v3(0.34, 0.26, 0.18), 4.0);
const DARK_HAIR: Coat = stuff(A_HAIR, v3(0.24, 0.22, 0.22), 6.0);
const GREY_HAIR: Coat = stuff(A_HAIR, v3(1.5, 1.5, 1.55), 5.0);
const RIBBON: Coat = stuff(A_WEAVE, v3(0.3, 0.75, 2.0), 3.0);

/// What changes from one pose to another.
#[derive(Clone, Copy)]
pub struct Posture {
    /// From 0 to 1, a pair of steps.
    pub stride: f32,
    /// How long the steps are; 0 stands still.
    pub pace: f32,
    /// 1 has the free arm stretched ahead.
    pub reach: f32,
}

pub struct Body {
    pub form: Form,
    /// Where the light of the phone comes from.
    pub phone: Vec3,
}

/// The joint between two bones, bent towards `pole`.
fn joint(a: Vec3, c: Vec3, first: f32, second: f32, pole: Vec3) -> Vec3 {
    let way = c.sub(a);
    let far = way.length().clamp(0.05, (first + second) * 0.995);
    let way = way.normalize_or_zero();
    let along = (first * first - second * second + far * far) / (2.0 * far);
    let out = pole.sub(way.scale(pole.dot(way))).normalize_or_zero();
    a.add(way.scale(along)).add(out.scale((first * first - along * along).max(0.0).sqrt()))
}

fn bump(a: f32, b: f32) -> f32 {
    (-(a * a + b * b)).exp()
}

fn rise(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The skin of the head by the turn from the front and the height from -1 to 1.
fn head_point(turn: f32, high: f32) -> Vec3 {
    let r = (1.0 - high.abs().powf(2.5)).max(0.0).powf(0.5);
    let side = turn.abs();
    let mut wide = 0.094 * r;
    let mut deep = 0.118 * r;
    // The jaw is narrow and hangs too low.
    wide *= 1.0 - 0.34 * rise(0.0, 1.0, -high);
    deep *= 1.0 - 0.12 * rise(0.2, 1.0, -high);
    let y = 0.165 * high - 0.085 * rise(0.25, 1.0, -high);
    let cheek = 0.011 * bump((side - 0.86) / 0.24, (high + 0.02) / 0.11)
        - 0.02 * bump((side - 1.0) / 0.26, (high + 0.36) / 0.2)
        - 0.01 * bump((side - 1.25) / 0.3, (high - 0.4) / 0.2);
    let mut ahead = 0.03 * bump(turn / 0.12, (high + 0.06) / 0.17) + 0.016 * bump(turn / 0.17, (high + 0.17) / 0.07);
    ahead += 0.014 * bump((side - 0.4) / 0.36, (high - 0.34) / 0.075);
    ahead -= 0.032 * bump((side - EYE.0) / 0.21, (high - EYE.1) / 0.12);
    // The mouth, as deep as it is painted.
    let lift = (turn / GAPE.0).powi(2) * 0.1;
    let gape = ((turn - MOUTH.0) / GAPE.0).hypot((high - MOUTH.1 - lift) / GAPE.1);
    ahead -= 0.03 * (1.0 - rise(0.5, 1.0, gape));
    ahead += 0.007 * bump((gape - 1.15) / 0.16, 0.0);
    let out = v3(turn.sin(), 0.0, -turn.cos());
    v3(out.x * (wide + cheek), y, out.z * (deep + cheek) - ahead)
}

/// A piece of the skin of the head, or of something that grows `off` it.
fn head_patch(f: &mut Form, at: Transform, turns: &[f32], heights: &[f32], off: f32, s: Coat, is_face: bool) {
    let first = f.corners.len();
    for high in heights {
        for turn in turns {
            let p = head_point(*turn, *high);
            let p = p.add(p.normalize_or_zero().scale(off));
            let uv = if is_face {
                Vec2::new((0.5 + turn / PI).clamp(0.0, 0.999), (0.5 - high * 0.5).clamp(0.0, 0.999))
            } else {
                Vec2::new(turn * s.scale / TAU, -high * s.scale * 0.17)
            };
            f.put(at.transform_point3(p), Vec3::Y, uv, WHITE, s);
        }
    }
    let line = turns.len();
    for row in 0..heights.len() - 1 {
        for k in 0..line - 1 {
            let a = (first + row * line + k) as u16;
            // From the front to +X, and downwards.
            f.quad(a, a + 1, a + 1 + line as u16, a + line as u16)
        }
    }
}

fn head(f: &mut Form, at: Transform) {
    let first = f.corners.len();
    let begin = f.indices.len();
    let heights: Vec<f32> = (0..=22).map(|i| 1.0 - 2.0 * i as f32 / 22.0).collect();
    let front: Vec<f32> = (0..=20).map(|i| i as f32 / 10.0 - 1.0).map(|s| PI * 0.5 * (0.75 * s + 0.25 * s * s * s)).collect();
    let back: Vec<f32> = (0..=8).map(|i| PI * (0.5 + i as f32 / 8.0)).collect();
    head_patch(f, at, &front, &heights, 0.0, stuff(A_FACE, WHITE, 1.0), true);
    head_patch(f, at, &back, &heights, 0.0, SKIN, false);
    // Grey on the sides and behind; dark, thin and standing on top.
    let sides: Vec<f32> = (0..=12).map(|i| 1.2 + (TAU - 2.4) * i as f32 / 12.0).collect();
    head_patch(f, at, &sides, &[0.72, 0.5, 0.25, 0.0, -0.22, -0.36], 0.009, GREY_HAIR, false);
    let around: Vec<f32> = (0..=16).map(|i| TAU * i as f32 / 16.0).collect();
    head_patch(f, at, &around, &[1.0, 0.94, 0.85, 0.74, 0.66], 0.013, DARK_HAIR, false);
    f.smooth(first, begin);
    let mut rng = Rng::seeded(7);
    for i in 0..34 {
        let turn = i as f32 * 2.4;
        let high = 0.99 - 0.3 * (i as f32 / 34.0);
        let root = head_point(turn, high);
        let mut way =
            root.normalize_or_zero().add(v3(rng.range_f32(-0.4, 0.4), 0.55, rng.range_f32(-0.2, 0.5))).normalize_or_zero();
        let long = rng.range_f32(0.05, 0.115);
        let mut points = vec![(at.transform_point3(root), 0.015, 0.015)];
        let mut tip = root;
        for (part, r) in [(0.55, 0.009), (0.45, 0.001)] {
            tip = tip.add(way.scale(long * part));
            points.push((at.transform_point3(tip), r, r));
            way = way.add(v3(way.x * 0.5, -0.35, 0.1)).normalize_or_zero();
        }
        f.limb(&points, at.x, round(4), 1.0, DARK_HAIR)
    }
    // The moustache falls over the corners of the mouth.
    let lip = |turn: f32, high: f32, off: f32| at.transform_point3(head_point(turn, high).sub(v3(0.0, 0.0, off)));
    let hairs = [(-0.78, -0.6, 0.003), (-0.68, -0.44, 0.009), (-0.42, -0.335, 0.015), (-0.12, -0.3, 0.014)];
    let mut points: Vec<_> = hairs.iter().map(|(t, h, r)| (lip(*t, *h, 0.007), *r * 0.8, *r)).collect();
    points.extend(hairs.iter().rev().map(|(t, h, r)| (lip(-t, *h, 0.007), *r * 0.8, *r)));
    f.limb(&points, at.z, round(6), 1.0, DARK_HAIR);
    let tuft = [(-0.8, 0.012), (-0.9, 0.013), (-0.99, 0.002)].map(|(h, r)| (lip(0.0, h, 0.004), r, r));
    f.limb(&tuft, at.x, round(5), 1.0, DARK_HAIR);
    for side in [-1.0, 1.0] {
        let ear = head_point(side * PI * 0.53, 0.02);
        f.ball(at.mul(placed(ear, v3(12.0, side * -24.0, side * -10.0))), v3(0.012, 0.04, 0.024), 8, SKIN);
        // One eye is larger, both lost in the sockets. They shine a little, so that the dark keeps them.
        let size = if side > 0.0 { 0.0115 } else { 0.008 };
        let eye = head_point(side * EYE.0, EYE.1).sub(v3(0.0, 0.0, 0.003));
        let white = Coat { glow: 0.5, ..stuff(A_PLASTIC, v3(1.7, 1.6, 1.25), 1.0) };
        f.ball(at.mul(placed(eye, Vec3::ZERO)), v3(size, size, size), 8, white);
    }
}

/// A hand with fingers that are too long. `thumb` and `palm` are where those look.
fn hand(f: &mut Form, wrist: Vec3, way: Vec3, thumb: Vec3, palm: Vec3, curl: f32) {
    let way = way.normalize_or_zero();
    let thumb = thumb.sub(way.scale(thumb.dot(way))).normalize_or_zero();
    let at = |along: f32, across: f32| wrist.add(way.scale(along)).add(thumb.scale(across));
    let flat = [
        (at(-0.02, 0.0), 0.024, 0.02),
        (at(0.03, 0.0), 0.036, 0.017),
        (at(0.085, 0.0), 0.043, 0.015),
        (at(0.115, 0.0), 0.036, 0.011),
    ];
    f.limb(&flat, thumb, round(8), 1.0, SKIN);
    for i in 0..5 {
        let is_thumb = i == 4;
        let spread = i as f32 / 3.0 * 2.0 - 1.0;
        let (mut p, mut d, lengths) = if is_thumb {
            (at(0.05, 0.03), way.add(thumb.scale(0.7)), [0.05, 0.045, 0.04])
        } else {
            let long = [0.82, 1.0, 1.06, 0.95][i];
            (at(0.105, spread * 0.032), way.add(thumb.scale(spread * 0.24)), [0.078, 0.066, 0.056].map(|l| l * long))
        };
        let mut points = vec![(p, 0.0115, 0.0115)];
        for (k, length) in lengths.into_iter().enumerate() {
            d = d
                .normalize_or_zero()
                .add(palm.scale(curl * (0.6 + 0.5 * k as f32) * if is_thumb { 0.5 } else { 0.8 + 0.14 * i as f32 }));
            // The knuckles are thicker than the bones.
            points.push((p.add(d.normalize_or_zero().scale(length * 0.5)), 0.0082, 0.0082));
            p = p.add(d.normalize_or_zero().scale(length));
            points.push((p, 0.0104 - 0.0018 * k as f32, 0.0104 - 0.0018 * k as f32));
        }
        f.limb(&points, thumb, round(5), 1.0, SKIN);
        let claw = p.add(d.normalize_or_zero().scale(0.034)).add(palm.scale(0.008));
        f.limb(&[(p, 0.0072, 0.005), (claw, 0.001, 0.001)], thumb, round(4), 1.0, NAIL)
    }
}

/// The same skin seen from inside, dark.
fn line_with_dark(f: &mut Form, first: usize, begin: usize) {
    let shift = (f.corners.len() - first) as u16;
    let inside: Vec<Corner> =
        f.corners[first..].iter().map(|c| Corner { normal: c.normal.scale(-1.0), color: c.color.scale(0.12), ..*c }).collect();
    let turned: Vec<u16> =
        f.indices[begin..].as_chunks::<3>().0.iter().flat_map(|t| [t[0], t[2], t[1]]).map(|i| i + shift).collect();
    f.corners.extend(inside);
    f.indices.extend(turned)
}

impl Body {
    pub fn build(p: Posture) -> Body {
        let mut f = Form::default();
        let turn = p.stride * TAU;
        let swing = turn.sin() * p.pace;
        let sink = 0.03 * p.pace * (turn * 2.0).cos();
        let up = |x: f32, y: f32, z: f32| v3(x, y - sink, z);
        let mut balls: Vec<(Vec3, f32)> = Vec::new();

        // --- Legs, always a little bent.
        for side in [-1.0, 1.0] {
            let step = swing * side;
            let lift = (turn.cos() * side).max(0.0) * p.pace * 0.11;
            let hip = up(side * 0.112, 1.07, 0.085);
            // Standing, one foot is dragged behind.
            let drag = (1.0 - p.pace) * if side > 0.0 { 0.1 } else { -0.09 };
            let ankle = v3(side * 0.145, 0.085 + lift, 0.04 + drag - step * 0.3);
            let knee = joint(hip, ankle, 0.53, 0.52, v3(side * 0.12, 0.0, -1.0));
            let mid = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t);
            f.limb(
                &[
                    (hip.add(v3(0.0, 0.05, 0.0)), 0.118, 0.135),
                    (mid(hip, knee, 0.3), 0.113, 0.128),
                    (mid(hip, knee, 0.75), 0.084, 0.094),
                    (knee, 0.076, 0.086),
                    (mid(knee, ankle, 0.25), 0.073, 0.084),
                    (mid(knee, ankle, 0.7), 0.071, 0.08),
                    (mid(knee, ankle, 0.95), 0.076, 0.088),
                    (ankle.sub(v3(0.0, 0.015, 0.0)), 0.058, 0.07),
                ],
                Vec3::X,
                round(9),
                2.0,
                CLOTH,
            );
            let toe = |y: f32, z: f32| ankle.add(v3(side * -z * 0.18, y - 0.085, z));
            f.limb(
                &[
                    (toe(0.045, 0.085), 0.026, 0.026),
                    (toe(0.05, 0.05), 0.042, 0.046),
                    (toe(0.052, -0.03), 0.043, 0.05),
                    (toe(0.036, -0.13), 0.05, 0.035),
                    (toe(0.028, -0.22), 0.036, 0.026),
                    (toe(0.028, -0.262), 0.014, 0.014),
                ],
                Vec3::X,
                round(8),
                1.0,
                SHOE,
            );
            balls.extend([(mid(hip, knee, 0.35), 0.095), (mid(hip, knee, 0.75), 0.07), (mid(knee, ankle, 0.5), 0.06)]);
        }

        // --- Trunk: a belly that hangs over the belt, a hump at the back, the neck thrown ahead.
        let lean = 0.05 * swing;
        let trunk = [
            (1.845, -0.21, 0.088, 0.08),
            (1.8, -0.15, 0.158, 0.122),
            (1.735, -0.09, 0.238, 0.155),
            (1.62, -0.035, 0.248, 0.174),
            (1.47, 0.012, 0.24, 0.186),
            (1.32, 0.008, 0.28, 0.228),
            (1.19, -0.008, 0.294, 0.248),
            (1.07, 0.035, 0.262, 0.198),
            (0.97, 0.08, 0.2, 0.15),
        ];
        let row = |i: usize, more: f32| {
            let (y, z, w, d) = trunk[i];
            (up(lean * (y - 1.0), y, z), w + more, d + more)
        };
        let chest: Vec<_> = (0..8).map(|i| row(i, 0.0)).collect();
        f.limb(&chest, Vec3::X, round(14), 1.0, stuff(A_SHIRT, WHITE, 1.35));
        f.limb(&[row(7, 0.006), row(8, 0.0)], Vec3::X, round(12), 3.0, CLOTH);
        for (i, (y, z, _, d)) in trunk.iter().enumerate().skip(1) {
            for x in [-0.3, 0.0, 0.3] {
                balls.push((up(lean * (y - 1.0) + x * trunk[i].2, *y, *z), d * 0.74))
            }
        }
        // The blazer is too small now: one button holds it over the belly. It is torn below.
        let first = f.corners.len();
        let begin = f.indices.len();
        let mut coat: Vec<_> = (0..7).map(|i| row(i, 0.02)).collect();
        coat[0] = (coat[0].0.sub(v3(0.0, 0.0, -0.01)), 0.102, 0.088);
        coat.push((up(0.0, 1.07, 0.03), 0.3, 0.23));
        coat.push((up(0.0, 0.94, 0.075), 0.288, 0.21));
        coat.push((up(0.0, 0.83, 0.095), 0.282, 0.21));
        // Half of the opening at each height, in radians.
        const OPEN: [f32; 10] = [0.5, 0.5, 0.52, 0.53, 0.5, 0.36, 0.07, 0.34, 0.56, 0.66];
        let open = Wrap { sides: 18, from: PI + 0.5, to: PI * 3.0 - 0.5, square: 1.0, closed: false };
        f.limb(&coat, Vec3::X, open, 3.0, BLAZER);
        let mut rng = Rng::seeded(19);
        let end = f.corners.len();
        for (i, half) in OPEN.into_iter().enumerate() {
            let middle = coat[i].0;
            let line = first + i * 19;
            // The edge begins half a radian from the front; from it comes the way ahead.
            let edge = f.corners[line].at.sub(middle);
            let ahead = v3(0.0, edge.y, edge.z).scale(1.0 / 0.5_f32.cos());
            for k in 0..19 {
                let turn = half + (TAU - 2.0 * half) * k as f32 / 18.0;
                f.corners[line + k].at = middle.add(v3(-turn.sin() * coat[i].1, 0.0, 0.0)).add(ahead.scale(turn.cos()));
            }
        }
        f.smooth(first, begin);
        for c in &mut f.corners[end - 19..] {
            c.at.y += rng.range_f32(-0.07, 0.075);
        }
        line_with_dark(&mut f, first, begin);
        for side in [-1.0, 1.0] {
            // Along the edge of the opening.
            let edge = |i: usize, off: f32| {
                let (at, w, d) = coat[i];
                at.add(v3(side * OPEN[i].sin() * w * 1.12, 0.0, -OPEN[i].cos() * d - off))
            };
            let lapel = [(0, 0.012), (1, 0.03), (2, 0.046), (3, 0.043), (4, 0.026), (5, 0.006)];
            let lapel = lapel.map(|(i, wide)| (edge(i, 0.006), wide, 0.007));
            f.limb(&lapel, Vec3::X, round(6), 1.0, LAPEL)
        }

        // The button, and the creases that it pulls.
        let on_coat = |turn: f32, i: usize, t: f32| {
            let (a, b) = (coat[i], coat[i + 1]);
            let (at, w, d) = (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t);
            at.add(v3(turn.sin() * w, 0.0, -turn.cos() * d))
        };
        f.ball(placed(on_coat(0.0, 6, 0.0).sub(v3(0.0, 0.0, 0.012)), Vec3::ZERO), v3(0.017, 0.017, 0.01), 8, SHOE);
        for side in [-1.0, 1.0] {
            for (i, near, far) in [(5, 0.86, 0.35), (5, 0.97, 0.8), (6, 0.1, 0.3), (6, 0.2, 0.75)] {
                let crease = [(0.12, near, 0.003), (0.42, (near + far) * 0.5, 0.008), (0.85, far, 0.001)]
                    .map(|(turn, t, r)| (on_coat(side * turn, i, t), r, r));
                f.limb(&crease, Vec3::Y, round(4), 1.0, LAPEL)
            }
        }

        // --- Neck and head.
        let sway = (turn + 0.7).sin() * p.pace;
        let mut skull = placed(up(lean, 1.85, -0.37), v3(-3.0 - 5.0 * p.reach, 5.0 * sway, 15.0 + 7.0 * sway));
        // Too large for the neck.
        for axis in [&mut skull.x, &mut skull.y, &mut skull.z] {
            *axis = axis.scale(1.16);
        }
        let nape = skull.transform_point3(v3(0.0, -0.1, 0.05));
        let neck = [
            (up(lean, 1.79, -0.14), 0.108, 0.096),
            (up(lean, 1.835, -0.22), 0.088, 0.082),
            (nape, 0.08, 0.078),
            (skull.transform_point3(v3(0.0, 0.0, 0.03)), 0.066, 0.066),
        ];
        f.limb(&neck, Vec3::X, round(9), 1.0, SKIN);
        // Tendons.
        for side in [-1.0, 1.0] {
            let cord =
                [(up(lean + side * 0.05, 1.79, -0.24), 0.011, 0.011), (nape.add(v3(side * 0.072, 0.02, -0.025)), 0.009, 0.009)];
            f.limb(&cord, Vec3::Z, round(5), 1.0, SKIN)
        }
        head(&mut f, skull);
        balls.extend([
            (skull.transform_point3(v3(0.0, 0.05, 0.0)), 0.08),
            (skull.transform_point3(v3(0.0, -0.09, 0.0)), 0.055),
            (nape, 0.058),
        ]);

        // --- The lanyard falls from the neck and rests on the belly.
        let card = up(lean * 0.5 + 0.02 + 0.03 * sway, 1.335, -0.285);
        for side in [-1.0, 1.0] {
            let ribbon = [
                (up(lean + side * 0.085, 1.845, -0.18), 0.011, 0.003),
                (up(lean + side * 0.085, 1.77, -0.275), 0.011, 0.003),
                (up(lean + side * 0.055, 1.62, -0.262), 0.011, 0.003),
                (card.add(v3(0.0, 0.075, 0.0)), 0.011, 0.003),
            ];
            f.limb(&ribbon, Vec3::X, round(4), 1.0, RIBBON)
        }
        let tag = placed(card, v3(4.0, 180.0 + 14.0 * sway, 7.0));
        f.rounded(tag, v3(0.106, 0.15, 0.008), 0.004, stuff(A_PLASTIC, grey(1.3), 2.0));
        f.picture(
            tag.mul(placed(v3(0.0, 0.0, 0.0045), Vec3::ZERO)),
            0.1,
            0.142,
            Coat { glow: 0.03, ..stuff(A_BADGE, WHITE, 1.0) },
        );

        // --- Arms: they reach below the knees, and out of the sleeves.
        let mut phone = Vec3::ZERO;
        for side in [-1.0, 1.0] {
            let holds = side > 0.0;
            let shoulder = up(lean + side * 0.238, 1.715, -0.09);
            let hanging = up(side * 0.41, 0.78, -0.16 + 0.17 * swing * side);
            let wrist = if holds { up(0.32, 1.3, -0.46) } else { hanging.lerp(up(-0.3, 1.56, -0.86), p.reach) };
            let pole = v3(side * 0.8, -0.5, if holds { 0.4 } else { 1.0 });
            let elbow = joint(shoulder, wrist, 0.47, 0.54, pole);
            let mid = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t);
            f.limb(
                &[
                    (shoulder.add(v3(side * -0.05, 0.035, 0.0)), 0.068, 0.076),
                    (mid(shoulder, elbow, 0.08), 0.09, 0.094),
                    (mid(shoulder, elbow, 0.45), 0.079, 0.088),
                    (mid(shoulder, elbow, 0.9), 0.062, 0.068),
                    (mid(elbow, wrist, 0.08), 0.064, 0.069),
                    (mid(elbow, wrist, 0.35), 0.06, 0.065),
                    (mid(elbow, wrist, 0.6), 0.055, 0.059),
                    (mid(elbow, wrist, 0.64), 0.049, 0.052),
                ],
                v3(1.0, 0.0, 0.3),
                round(9),
                1.6,
                BLAZER,
            );
            f.limb(
                &[
                    (mid(elbow, wrist, 0.6), 0.045, 0.047),
                    (mid(elbow, wrist, 0.69), 0.045, 0.047),
                    (mid(elbow, wrist, 0.7), 0.036, 0.036),
                ],
                v3(1.0, 0.0, 0.3),
                round(8),
                1.0,
                stuff(A_SHIRT, WHITE, 1.0),
            );
            f.limb(
                &[(mid(elbow, wrist, 0.55), 0.036, 0.034), (mid(elbow, wrist, 0.85), 0.029, 0.03), (wrist, 0.027, 0.024)],
                v3(1.0, 0.0, 0.3),
                round(7),
                1.0,
                SKIN,
            );
            balls.extend([
                (mid(shoulder, elbow, 0.4), 0.066),
                (mid(shoulder, elbow, 0.85), 0.052),
                (mid(elbow, wrist, 0.35), 0.05),
            ]);
            if holds {
                // The screen looks up at his own face.
                let held = placed(wrist.add(v3(-0.03, 0.13, -0.065)), v3(-42.0, 198.0, 0.0));
                f.rounded(held, v3(0.078, 0.16, 0.011), 0.005, stuff(A_PLASTIC, grey(0.2), 3.0));
                let light = Coat { glow: 2.4, ..stuff(A_SHIRT, v3(0.75, 1.05, 1.35), 1.0) };
                f.picture(held.mul(placed(v3(0.0, 0.0, 0.0063), Vec3::ZERO)), 0.07, 0.148, light);
                phone = held.transform_point3(v3(0.0, 0.02, 0.09));
                hand(&mut f, wrist, v3(-0.12, 0.8, -0.7), v3(-0.75, 0.0, 0.3), v3(-0.2, 0.35, 0.9), 0.6)
            } else {
                let way = v3(-0.05, -1.0, -0.12).lerp(v3(0.12, 0.75, -1.0), p.reach);
                let palm = v3(1.0, 0.0, 0.1).lerp(v3(0.0, -1.0, -0.1), p.reach);
                hand(&mut f, wrist, way, v3(0.1, 0.0, -1.0).lerp(v3(1.0, 0.25, 0.0), p.reach), palm, 0.26 - 0.02 * p.reach)
            }
        }
        let blockers: Vec<Blocker> = balls.into_iter().map(|(at, radius)| Blocker::Ball { at, radius }).collect();
        bake_corners(&mut f, &blockers, 0.95);
        Body { form: f, phone }
    }
}
