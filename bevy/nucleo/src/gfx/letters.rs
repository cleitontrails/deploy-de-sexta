//! The letters of the game drawn with a pen instead of in pixels, for the high graphics: the same font,
//! with the same widths, as sharp as the screen. The strokes come from the pixels themselves, joined and
//! rounded; the letters whose diagonals the pixels tell badly are written out below.

use super::rl::Image;
use crate::prelude::*;

pub type Point = (f32, f32);
/// Between two pixels.
type Edge = ((i32, i32), (i32, i32));

/// Half of the width of the pen, in pixels of the font.
const PEN: f32 = 0.52;
/// How far from a corner its curve begins.
const CURVE: f32 = 1.1;

/// Lines over the capital letters and over the small ones, as in the font.
const TOP: f32 = 3.0;

/// The middles of the pixels are whole numbers here, from the left and from the top of the capitals.
fn by_hand(letter: char) -> Option<&'static [&'static [Point]]> {
    Some(match letter {
        'A' => &[&[(0.0, 6.0), (0.0, 2.2), (2.0, 0.0), (4.0, 2.2), (4.0, 6.0)], &[(0.0, 3.6), (4.0, 3.6)]],
        'K' => &[&[(0.0, 0.0), (0.0, 6.0)], &[(3.9, 0.0), (0.0, 3.4)], &[(1.4, 2.3), (4.0, 6.0)]],
        'M' => &[&[(0.0, 6.0), (0.0, 0.0), (2.0, 3.0), (4.0, 0.0), (4.0, 6.0)]],
        'N' => &[&[(0.0, 6.0), (0.0, 0.0), (4.0, 6.0), (4.0, 0.0)]],
        'Q' => &[
            &[(1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0), (0.0, 1.0), (1.0, 0.0)],
            &[(2.4, 4.3), (4.2, 6.2)],
        ],
        'R' => {
            &[&[(0.0, 6.0), (0.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.0), (3.0, 3.0), (0.0, 3.0)], &[(2.2, 3.0), (4.0, 6.0)]]
        }
        'V' => &[&[(0.0, 0.0), (2.0, 6.0), (4.0, 0.0)]],
        'W' => &[&[(0.0, 0.0), (0.7, 6.0), (2.0, 2.6), (3.3, 6.0), (4.0, 0.0)]],
        'X' => &[&[(0.0, 0.0), (4.0, 6.0)], &[(4.0, 0.0), (0.0, 6.0)]],
        'Y' => &[&[(0.0, 0.0), (2.0, 3.0), (4.0, 0.0)], &[(2.0, 3.0), (2.0, 6.0)]],
        'Z' => &[&[(0.0, 0.0), (4.0, 0.0), (0.0, 6.0), (4.0, 6.0)]],
        'k' => &[&[(0.0, 0.0), (0.0, 6.0)], &[(3.0, 2.0), (0.0, 4.4)], &[(1.1, 3.6), (3.0, 6.0)]],
        'v' => &[&[(0.0, 2.0), (2.0, 6.0), (4.0, 2.0)]],
        'w' => &[&[(0.0, 2.0), (0.9, 6.0), (2.0, 3.4), (3.1, 6.0), (4.0, 2.0)]],
        'x' => &[&[(0.0, 2.0), (4.0, 6.0)], &[(4.0, 2.0), (0.0, 6.0)]],
        'z' => &[&[(0.0, 2.0), (4.0, 2.0), (0.0, 6.0), (4.0, 6.0)]],
        'r' => &[&[(0.0, 2.0), (0.0, 6.0)], &[(0.0, 3.6), (1.4, 2.0), (3.0, 2.0)]],
        '1' => &[&[(0.8, 1.3), (2.0, 0.0), (2.0, 6.0)], &[(1.0, 6.0), (3.0, 6.0)]],
        '2' => &[&[(0.0, 1.0), (1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.2), (0.0, 6.0), (4.0, 6.0)]],
        '4' => &[&[(3.0, 6.0), (3.0, 0.0), (0.0, 4.0), (4.0, 4.0)]],
        '0' => &[
            &[(1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0), (0.0, 1.0), (1.0, 0.0)],
            &[(1.6, 3.9), (2.4, 2.1)],
        ],
        '7' => &[&[(0.0, 0.0), (4.0, 0.0), (1.6, 6.0)]],
        '%' => &[&[(4.0, 0.0), (0.0, 6.0)], &[(0.2, 0.5), (0.7, 0.5)], &[(3.3, 5.5), (3.8, 5.5)]],
        '#' => &[&[(1.4, 0.3), (0.9, 5.7)], &[(3.3, 0.3), (2.8, 5.7)], &[(0.0, 2.0), (4.2, 2.0)], &[(-0.1, 4.0), (4.0, 4.0)]],
        '*' => &[&[(2.0, 1.0), (2.0, 5.0)], &[(0.3, 2.0), (3.7, 4.0)], &[(3.7, 2.0), (0.3, 4.0)]],
        '/' => &[&[(4.0, 0.0), (0.0, 6.0)]],
        '<' => &[&[(3.0, 0.6), (0.0, 3.0), (3.0, 5.4)]],
        '>' => &[&[(0.0, 0.6), (3.0, 3.0), (0.0, 5.4)]],
        '(' => &[&[(1.0, 0.0), (0.0, 1.6), (0.0, 4.4), (1.0, 6.0)]],
        ')' => &[&[(0.0, 0.0), (1.0, 1.6), (1.0, 4.4), (0.0, 6.0)]],
        ',' => &[&[(1.0, 5.8), (0.2, 7.2)]],
        _ => return None,
    })
}

/// A capital with an accent has the strokes of the plain one.
fn plain_of(letter: char) -> char {
    match letter {
        'À' | 'Á' | 'Â' | 'Ã' => 'A',
        other => other,
    }
}

/// The marks over the letters, with the same middle as in the pixels; `low` is where they stand.
fn accent(letter: char) -> Option<(&'static [Point], f32)> {
    let mark: &[Point] = match letter {
        'à' | 'À' => &[(1.2, -0.3), (2.6, 0.8)],
        'á' | 'é' | 'ó' | 'ú' | 'Á' | 'É' | 'Ó' | 'Ú' => &[(2.8, -0.3), (1.4, 0.8)],
        'â' | 'ê' | 'ô' | 'Â' | 'Ê' | 'Ô' => &[(0.9, 0.9), (2.0, -0.2), (3.1, 0.9)],
        'ã' | 'õ' | 'Ã' | 'Õ' => &[(0.4, 0.8), (1.3, 0.0), (2.7, 0.8), (3.6, 0.0)],
        _ => return None,
    };
    Some((mark, if letter.is_uppercase() { -3.0 } else { 0.0 }))
}

/// The lines that join the pixels, each until it ends or meets another.
fn joined(is_on: &dyn Fn(i32, i32) -> bool, (wide, tall): (i32, i32)) -> Vec<Vec<Point>> {
    let mut edges: Vec<Edge> = Vec::new();
    let mut lines = Vec::new();
    for y in 0..tall {
        for x in (0..wide).filter(|x| is_on(*x, y)) {
            let before = edges.len();
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                // A diagonal only where no other way joins the two.
                let is_direct = dx == 0 || dy == 0 || !(is_on(x + dx, y) || is_on(x, y + dy));
                if is_on(x + dx, y + dy) && is_direct {
                    edges.push(((x, y), (x + dx, y + dy)))
                }
            }
            let is_alone = edges.len() == before && !edges.iter().any(|e| e.1 == (x, y));
            if is_alone {
                lines.push(vec![(x as f32, y as f32), (x as f32, y as f32)])
            }
        }
    }
    let count = |edges: &[Edge], p| edges.iter().filter(|e| e.0 == p || e.1 == p).count();
    let all = edges.clone();
    while !edges.is_empty() {
        // From an end or a crossing, while there is one: a loop begins anywhere.
        let start = edges.iter().flat_map(|e| [e.0, e.1]).find(|p| count(&all, *p) != 2).unwrap_or(edges[0].0);
        let mut line = vec![start];
        let mut at = start;
        while let Some(i) = edges.iter().position(|e| e.0 == at || e.1 == at) {
            let e = edges.remove(i);
            at = if e.0 == at { e.1 } else { e.0 };
            line.push(at);
            if count(&all, at) != 2 {
                break;
            }
        }
        lines.push(line.into_iter().map(|(x, y)| (x as f32, y as f32)).collect())
    }
    lines
}

/// Without the points in the middle of straight lines, and with the wide corners rounded. The square ones
/// stay: they tell an E from a C.
fn rounded(line: &[Point]) -> Vec<Point> {
    let way = |a: Point, b: Point| {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let long = x.hypot(y).max(0.0001);
        ((x / long, y / long), long)
    };
    let is_loop = line.len() > 3 && line[0] == line[line.len() - 1];
    let mut points: Vec<Point> = Vec::new();
    for (i, p) in line.iter().enumerate() {
        let is_end = i == 0 || i == line.len() - 1;
        let is_straight = !is_end && {
            let (a, b) = (way(line[i - 1], *p).0, way(*p, line[i + 1]).0);
            a.0 * b.0 + a.1 * b.1 > 0.999
        };
        if !is_straight {
            points.push(*p)
        }
    }
    let count = points.len();
    let mut out = Vec::new();
    for i in 0..count {
        let p = points[i];
        let (before, after) = match i {
            0 if is_loop => (points[count - 2], points[1]),
            i if i == count - 1 && is_loop => (points[count - 2], points[1]),
            0 => (p, p),
            i if i == count - 1 => (p, p),
            i => (points[i - 1], points[i + 1]),
        };
        let ((a, long), (b, far)) = (way(before, p), way(p, after));
        let turn = a.0 * b.0 + a.1 * b.1;
        if before == p || turn < 0.2 {
            out.push(p);
            continue;
        }
        let (from, to) = (CURVE.min(long * 0.5), CURVE.min(far * 0.5));
        let (from, to) = ((p.0 - a.0 * from, p.1 - a.1 * from), (p.0 + b.0 * to, p.1 + b.1 * to));
        for step in 0..=6 {
            let t = step as f32 / 6.0;
            let bend = |from: f32, p: f32, to: f32| from.lerp(p, t).lerp(p.lerp(to, t), t);
            out.push((bend(from.0, p.0, to.0), bend(from.1, p.1, to.1)))
        }
    }
    // The curve at the seam of a loop was made at both ends.
    out
}

/// The strokes of a letter, from the top left of its place in the font.
fn strokes(letter: char, is_on: &dyn Fn(i32, i32) -> bool, size: (i32, i32)) -> Vec<Vec<Point>> {
    let written = by_hand(plain_of(letter));
    let mark = accent(letter);
    let mut all: Vec<Vec<Point>> = match written {
        Some(lines) => lines.iter().map(|line| rounded(&line.iter().map(|(x, y)| (*x, y + TOP)).collect::<Vec<_>>())).collect(),
        None => {
            // An accent is not made of pixels, nor joined to its letter.
            let first = match mark {
                Some((_, low)) if low < 0.0 => 3,
                Some(_) => 5,
                None => 0,
            };
            joined(&|x, y| y >= first && is_on(x, y), size).iter().map(|line| rounded(line)).collect()
        }
    };
    if let Some((mark, low)) = mark {
        all.push(mark.iter().map(|(x, y)| (*x, y + low + TOP + 0.2)).collect())
    }
    for p in all.iter_mut().flatten() {
        *p = (p.0 + 0.5, p.1 + 0.5)
    }
    all
}

/// How far a point is from a line of several parts.
pub fn gap(p: Point, line: &[Point]) -> f32 {
    let to = |a: Point, b: Point| {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let long = x * x + y * y;
        let t = if long > 0.0 { (((p.0 - a.0) * x + (p.1 - a.1) * y) / long).clamp(0.0, 1.0) } else { 0.0 };
        (p.0 - a.0 - x * t).hypot(p.1 - a.1 - y * t)
    };
    line.windows(2).map(|pair| to(pair[0], pair[1])).fold(f32::MAX, f32::min)
}

/// The whole font with `scale` pixels for each one of the original, in a square of 128 of those: how far
/// inside the ink each pixel is, in pixels of the font; less than zero outside.
pub fn fine_letters(font: &Font, scale: usize) -> Option<Vec<f32>> {
    let old = Image::from_png(include_bytes!("../../../../assets/fonts/deploy_pixel.png"))?;
    let (width, height) = (old.width() as i32, old.height() as i32);
    let pixels = old.pixels();
    let side = FONT_WIDTH as usize * scale;
    let mut out = vec![-1.0_f32; side * side];
    let is_drawn = |g: &&Glyph| g.x + g.width <= width as f32 && g.y + g.height <= height as f32;
    for g in font.glyphs.iter().filter(is_drawn) {
        let (left, top) = (g.x as i32, g.y as i32);
        let size = (g.width as i32, g.height as i32);
        let is_on = |x: i32, y: i32| {
            let is_inside = x >= 0 && y >= 0 && x < size.0 && y < size.1 && left + x < width && top + y < height;
            is_inside && pixels[((top + y) * width + left + x) as usize][3] > 127
        };
        let lines = strokes(char::from_u32(g.code).unwrap_or(' '), &is_on, size);
        for y in 0..size.1 as usize * scale {
            for x in 0..size.0 as usize * scale {
                let p = ((x as f32 + 0.5) / scale as f32, (y as f32 + 0.5) / scale as f32);
                let near = lines.iter().map(|line| gap(p, line)).fold(f32::MAX, f32::min);
                let at = (top as usize * scale + y) * side + left as usize * scale + x;
                out[at] = (PEN - near).max(-1.0)
            }
        }
    }
    Some(out)
}
