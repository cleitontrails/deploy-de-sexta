//! The textures of the samples: those of the game painted again with four times the pixels, plus the
//! grain that did not fit in 128, and new skins, faces and cloth.

use super::gl::{self, Pixels};
use crate::gfx::rl::Image;
use crate::prelude::*;

/// Clouds of the fog, after all the others.
pub const T_CLOUDS: u32 = T_FONT + 1;
/// Hands, ears and necks of who is alive; the skin of the game is the one of Daniel.
pub const T_ALIVE: u32 = T_FONT + 2;
const S: f32 = 128.0;

/// Fibres, scratches and pores over what is already painted: along x, along y, and how strong.
fn finish_of(tile: u32) -> (i32, i32, f32) {
    match tile {
        T_CARPET | T_WEAVE | T_PLAID | T_VEST => (128, 128, 0.4),
        T_PLANKS => (24, 256, 0.34),
        T_PANELLING | T_DOOR => (256, 20, 0.3),
        T_WOOD | T_LAMINATE => (20, 256, 0.2),
        T_METAL => (180, 14, 0.18),
        T_CONCRETE | T_CEILING | T_WALL => (120, 120, 0.2),
        T_SUIT | T_TROUSERS | T_SHIRT => (200, 200, 0.2),
        T_CARDBOARD | T_PAPER | T_PLASTIC | T_PLAIN => (110, 110, 0.1),
        _ => (128, 128, 0.0),
    }
}

/// Paints everything and sends it to the video memory.
pub fn fine_sheet(side: usize, dirt: f32, is_half: bool) -> Option<u32> {
    let mut all = paint_all(side, dirt);
    let mut clouds = Art { pixels: vec![Vec3::ZERO; side * side], side, dirt };
    clouds.each(|x, y, _| grey(step(0.22, 0.8, cloud(x, y, 4, 801))));
    all.push(clouds);
    all.push(Art { pixels: vec![Vec3::ZERO; side * side], side, dirt });
    let own = in_parallel(all.len(), |i| {
        let blank = || Art { pixels: all[i].pixels.clone(), side, dirt };
        repaint(i as u32, blank())
    });
    for (art, own) in all.iter_mut().zip(own) {
        *art = own
    }
    let font = Image::from_png(include_bytes!("../../../assets/fonts/deploy_pixel.png"))?;
    let (width, height) = (font.width(), font.height());
    let letters = &mut all[T_FONT as usize];
    for (i, p) in letters.pixels.iter_mut().enumerate() {
        // The brightness is what there is of a letter.
        let (x, y) = (i % side / (side / 128), i / side / (side / 128));
        *p = grey(if x < width && y < height { f32::from(font.pixels()[y * width + x][3]) / 255.0 } else { 0.0 })
    }
    let count = all.len();
    let each = all.iter().flat_map(|art| art.pixels.iter().enumerate());
    let pixels = if is_half {
        Pixels::Half(
            each.map(|(i, p)| {
                // What the few bits lose becomes a fine mesh instead of steps.
                let odd = ((i % side + i / side) % 2) as f32 * 0.5 + 0.25;
                let cut = |c: f32, most: f32| (c.clamp(0.0, 1.0) * most + odd).min(most) as u16;
                cut(p.x, 31.0) << 11 | cut(p.y, 63.0) << 5 | cut(p.z, 31.0)
            })
            .collect(),
        )
    } else {
        Pixels::Full(each.map(|(_, p)| [p.x, p.y, p.z, 1.0].map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8)).collect())
    };
    Some(gl::layers(&pixels, side, count))
}

fn repaint(tile: u32, mut a: Art) -> Art {
    match tile {
        T_FACE => daniel_face(&mut a),
        T_SKIN => daniel_skin(&mut a),
        T_ALIVE => {
            let tone = v3(0.78, 0.605, 0.495);
            a.each(|x, y, _| tone.scale(0.9 + cloud(x, y, 4, 511) * 0.17));
            a.stains(tone.stretch(v3(0.95, 0.72, 0.68)), 6, 0.36, 0.28, 512);
            pores(&mut a, 0.13, 513)
        }
        T_HAIR => hair(&mut a),
        T_SUIT => blazer(&mut a),
        T_FACE_HOODED => {
            let hair = v3(0.17, 0.11, 0.08);
            person(&mut a, v3(0.72, 0.55, 0.44), hair, 461);
            whiskers(&mut a, hair, 0.96, 465)
        }
        T_FACE_STUBBLE => {
            let hair = v3(0.15, 0.11, 0.09);
            person(&mut a, v3(0.76, 0.59, 0.48), hair, 471);
            whiskers(&mut a, hair, 0.42, 475)
        }
        T_FACE_LONGBEARD => {
            let hair = v3(0.46, 0.3, 0.18);
            person(&mut a, v3(0.78, 0.6, 0.48), hair, 481);
            whiskers(&mut a, hair, 1.0, 485)
        }
        T_FACE_YOUNG => person(&mut a, v3(0.8, 0.63, 0.52), v3(0.32, 0.2, 0.12), 491),
        _ => {
            let (across, down, amount) = finish_of(tile);
            if amount > 0.0 {
                let own = tile * 31 + 900;
                a.each(|x, y, p| {
                    let fibre = noise(x, y, across, down, own) * 0.6 + noise(x, y, across / 2, down / 2, own + 1) * 0.4;
                    p.scale(1.0 + (fibre - 0.5) * amount * 1.6)
                })
            }
        }
    }
    a
}

/// Long threads, light and dark, for the paint to colour.
fn hair(a: &mut Art) {
    a.each(|x, y, _| {
        let thread = noise(x, y, 110, 5, 161) * 0.55 + noise(x, y, 40, 4, 162) * 0.3 + noise(x, y, 230, 9, 163) * 0.35;
        grey(0.16 + 0.8 * step(0.2, 1.05, thread))
    })
}

/// Grey twill of a good cloth, slept in for years.
fn blazer(a: &mut Art) {
    a.each(|x, y, _| {
        let (i, k) = ((x * 256.0) as i32, (y * 256.0) as i32);
        let twill = if (i + k) % 4 < 2 { 1.0 } else { 0.84 };
        let slub = 0.9 + 0.2 * noise(x, y, 128, 30, 175);
        v3(0.445, 0.455, 0.475).scale(twill * slub * (0.76 + cloud(x, y, 4, 171) * 0.42))
    });
    a.stains(v3(0.13, 0.09, 0.07), 3, 0.38, 0.62, 173);
    a.spot((40.0, 84.0), (15.0, 21.0), v3(0.13, 0.03, 0.03), 0.7);
    a.grain(0.12, 174)
}

fn pores(a: &mut Art, amount: f32, seed: u32) {
    a.each(|x, y, p| {
        let fine = noise(x, y, 100, 100, seed) * 0.5 + noise(x, y, 200, 200, seed + 1) * 0.5;
        p.scale(1.0 + (fine - 0.5) * amount)
    })
}

fn daniel_skin(a: &mut Art) {
    a.each(|x, y, _| skin_at(x, y));
    a.stains(v3(0.42, 0.22, 0.18), 5, 0.36, 0.5, 146);
    a.stains(v3(0.3, 0.27, 0.23), 7, 0.3, 0.45, 148);
    // Hairs and small veins.
    for i in 0..46 {
        let (x, y) = (hash(i, 1, 147) * S, hash(i, 2, 147) * S);
        a.stroke((x, y), (x + hash(i, 3, 147) * 5.0 - 2.5, y + 2.0 + hash(i, 4, 147) * 4.0), 0.2, v3(0.2, 0.15, 0.13), 0.5)
    }
    pores(a, 0.24, 149)
}

/// What the sculpture of the head cannot say: colour, veins, wounds and what ran from the mouth.
fn daniel_face(a: &mut Art) {
    a.each(|x, y, _| skin_at(x, y));
    a.stains(v3(0.42, 0.22, 0.18), 5, 0.34, 0.5, 146);
    a.stains(v3(0.34, 0.32, 0.27), 4, 0.36, 0.4, 143);
    let dark = v3(0.05, 0.025, 0.03);
    // He was red once: the nose and the cheeks of who shouts.
    a.spot(on_face(0.0, -0.12), (10.0, 11.0), v3(0.5, 0.22, 0.19), 0.5);
    for side in [-1.0_f32, 1.0] {
        a.spot(on_face(side * 0.85, -0.25), (15.0, 13.0), v3(0.46, 0.24, 0.21), 0.42);
        for i in 0..14 {
            let from = on_face(side * (0.62 + 0.5 * hash(i, 1, 156)), -0.08 - 0.34 * hash(i, 2, 156));
            let to = (from.0 + (hash(i, 3, 156) - 0.5) * 9.0, from.1 + (hash(i, 4, 156) - 0.5) * 7.0);
            a.stroke(from, to, 0.25, v3(0.45, 0.1, 0.12), 0.65)
        }
        a.spot(on_face(side * 1.2, 0.35), (12.0, 16.0), v3(0.32, 0.29, 0.3), 0.42);
        // Bruised around, black inside.
        let eye = on_face(side * EYE.0, EYE.1);
        a.spot((eye.0, eye.1 + 3.0), (18.5, 14.5), v3(0.3, 0.13, 0.17), 0.72);
        a.spot((eye.0, eye.1 + 1.5), (14.0, 10.5), v3(0.14, 0.05, 0.07), 0.85);
        a.spot((eye.0, eye.1), (9.5, 6.5), dark, 0.95);
        for i in 0..5 {
            let x = eye.0 - side * (8.0 - 4.0 * i as f32);
            a.stroke((x, eye.1 + 9.0), (x + side * 2.0, eye.1 + 16.0 + (i * 5 % 9) as f32), 0.35, v3(0.24, 0.06, 0.09), 0.75)
        }
        // A vein climbs the temple.
        let vein = [(1.02, 0.36), (1.1, 0.5), (1.0, 0.62), (1.08, 0.76)].map(|(t, h)| on_face(side * t, h));
        for pair in vein.windows(2) {
            a.stroke(pair[0], pair[1], 0.9, v3(0.33, 0.29, 0.4), 0.65)
        }
        let nose = on_face(side * 0.085, -0.235);
        a.spot(nose, (2.5, 1.9), dark, 0.95);
        // Dirt in the folds beside the mouth.
        a.stroke(on_face(side * 0.2, -0.14), on_face(side * 0.8, -0.45), 1.3, v3(0.25, 0.14, 0.13), 0.6)
    }
    for (i, y) in [0.5, 0.59, 0.68].into_iter().enumerate() {
        let points: Vec<_> = (0..9)
            .map(|k| {
                let turn = (k as f32 / 4.0 - 1.0) * 0.7;
                on_face(turn, y + 0.02 * (turn * 5.0 + i as f32).cos())
            })
            .collect();
        for pair in points.windows(2) {
            a.stroke(pair[0], pair[1], 0.7, v3(0.28, 0.2, 0.19), 0.6)
        }
    }
    // The mouth: lips split up to the cheeks, and nothing painted inside but the dark.
    let middle = on_face(MOUTH.0, MOUTH.1);
    let (wide, tall) = (GAPE.0 / (PI * 0.5) * S * 0.5, GAPE.1 * 0.5 * S);
    a.each(|u, v, p| {
        let dx = (u * S - middle.0) / wide;
        let dy = (v * S - middle.1 + dx * dx * 6.5) / tall;
        let open = (1.0 - dx * dx).max(0.0).powf(0.5);
        let torn = 1.0 - step(1.0, 1.4, dx.abs());
        let rough = (noise(u, v, 60, 60, 155) - 0.5) * 0.16;
        let lip = 1.0 - step(open + 0.04, open + 0.34, dy.abs() + rough);
        let p = p.lerp(v3(0.33, 0.09, 0.09).scale(0.7 + 0.6 * noise(u, v, 90, 26, 157)), lip * torn * 0.9);
        p.lerp(v3(0.05, 0.01, 0.014), 1.0 - step(open - 0.2, open + 0.02, dy.abs()))
    });
    for (x, y, l) in [
        (-19.0, 0.0, 20.0),
        (-13.0, 9.0, 9.0),
        (-8.0, 13.0, 15.0),
        (1.0, 15.0, 9.0),
        (5.0, 14.0, 18.0),
        (18.0, 2.0, 24.0),
        (22.0, -2.0, 9.0),
    ] {
        a.stroke((middle.0 + x, middle.1 + y), (middle.0 + x * 0.96, middle.1 + y + l), 1.0, v3(0.2, 0.015, 0.02), 0.85)
    }
    // Shaved some days ago, badly.
    a.each(|x, y, p| {
        let low = step(0.62, 0.8, y) * (1.0 - step(0.3, 0.46, (x - 0.5).abs()));
        let dot = step(0.72, 0.9, hash((x * 256.0) as i32, (y * 256.0) as i32, 158));
        p.lerp(v3(0.2, 0.19, 0.19), low * dot * 0.5)
    });
    pores(a, 0.26, 154)
}

/// The face of somebody who still is somebody. The eyes and the lids are not painted: they are there.
fn person(a: &mut Art, tone: Vec3, hair: Vec3, seed: u32) {
    a.each(|x, y, _| tone.scale(0.9 + cloud(x, y, 4, seed) * 0.17));
    a.stains(tone.stretch(v3(0.95, 0.72, 0.68)), 6, 0.36, 0.28, seed + 5);
    a.spot(on_face(0.0, -0.17), (7.0, 7.0), tone.stretch(v3(0.96, 0.66, 0.6)), 0.4);
    for side in [-1.0_f32, 1.0] {
        a.spot(on_face(side * 0.72, -0.17), (13.0, 10.0), tone.stretch(v3(0.98, 0.7, 0.64)), 0.45);
        a.spot(on_face(side * 1.0, -0.4), (12.0, 15.0), tone.scale(0.78), 0.35);
        // Awake for far too long.
        let eye = on_face(side * HUMAN_EYE.0, HUMAN_EYE.1);
        a.spot((eye.0, eye.1 + 2.5), (11.0, 7.5), tone.stretch(v3(0.66, 0.5, 0.52)), 0.6);
        a.spot((eye.0, eye.1 + 0.4), (8.4, 4.4), tone.stretch(v3(0.5, 0.33, 0.33)), 0.75);
        a.stroke((eye.0 - 7.5, eye.1 - 4.2), (eye.0 + 7.5, eye.1 - 4.4), 0.7, tone.scale(0.45), 0.5);
        // The brow, hair by hair.
        for i in 0..30 {
            let t = i as f32 / 29.0;
            let x = eye.0 - side * 9.0 + side * 19.0 * t;
            let y = eye.1 - 8.6 - 3.0 * (t * PI * 0.8).sin() + hash(i, 1, seed) * 1.6;
            a.stroke((x, y + 1.0), (x + side * 2.6, y - 0.8), 0.8, hair.scale(0.5), 0.95)
        }
        let nose = on_face(side * 0.07, -0.275);
        a.spot(nose, (2.1, 1.3), tone.scale(0.22), 0.85);
        a.stroke(on_face(side * 0.18, -0.2), on_face(side * 0.33, -0.48), 0.8, tone.scale(0.62), 0.4)
    }
    let mouth = on_face(0.0, HUMAN_MOUTH);
    for (y, tall, shade) in [(-1.9, 2.5, 0.86), (2.6, 3.2, 1.0)] {
        a.spot((mouth.0, mouth.1 + y), (10.5, tall), tone.stretch(v3(0.84, 0.52, 0.5)).scale(shade), 0.75)
    }
    a.stroke((mouth.0 - 9.5, mouth.1 + 0.5), (mouth.0, mouth.1), 0.7, tone.stretch(v3(0.3, 0.14, 0.14)), 0.9);
    a.stroke((mouth.0, mouth.1), (mouth.0 + 9.5, mouth.1 + 0.5), 0.7, tone.stretch(v3(0.3, 0.14, 0.14)), 0.9);
    pores(a, 0.13, seed + 7)
}

/// A beard in hairs, over the plain one of the game.
fn whiskers(a: &mut Art, hair: Vec3, full: f32, seed: u32) {
    beard(a, hair, full * 0.8, seed);
    let from_line = on_face(0.0, -0.3).1 + 3.0;
    for i in 0..900 {
        let (x, y) = (hash(i, 1, seed + 3) * S, from_line - 34.0 + hash(i, 2, seed + 3) * (S - from_line + 34.0));
        let side = (x - S * 0.5).abs();
        let line = from_line - step(16.0, 52.0, side) * 34.0;
        let lips = ((x - S * 0.5) / 11.5).hypot((y - on_face(0.0, HUMAN_MOUTH).1) / 4.0);
        if y < line || lips < 1.0 || (side < 5.0 && y < from_line + 3.0) {
            continue;
        }
        let shade = 0.55 + 0.9 * hash(i, 3, seed + 3);
        let lean = (x - S * 0.5).signum() * 0.8;
        a.stroke((x, y), (x + lean, y + 2.0 + 2.4 * full), 0.25, hair.scale(shade), 0.75 * full.max(0.6))
    }
}
