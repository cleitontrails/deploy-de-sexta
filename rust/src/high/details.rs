//! What only shows up close in the high graphics: the keys of a keyboard, the screws, the frames and the
//! seams. Nothing here is built for the other levels of detail.

use crate::prelude::*;

const STEEL: Look = stuff(T_METAL, v3(1.15, 1.12, 1.05), 2.0);
const RUBBER: Look = stuff(T_PLASTIC, v3(0.2, 0.2, 0.21), 2.0);

impl Mesh {
    pub fn is_rich(&self) -> bool {
        self.detail == RICH
    }

    /// Keys that stand out of a face towards +Z, each with its part of the picture of the keys.
    pub fn keys(&mut self, face: Transform, (width, height): (f32, f32), (columns, rows): (usize, usize), look: Look) {
        if !self.is_rich() {
            return;
        }
        let (w, h) = (width / columns as f32, height / rows as f32);
        // The picture has 15 by 5 of them.
        let (across, down) = (1.0 / 15.0, 1.0 / 5.0);
        let tall = (w.min(h) * 0.3).min(0.006);
        for row in 0..rows {
            for column in 0..columns {
                let middle = v3((column as f32 + 0.5) * w - width * 0.5, height * 0.5 - (row as f32 + 0.5) * h, 0.0);
                let uv = |x: f32, y: f32| {
                    Vec2::new(((column % 15) as f32 + 0.52 + x * 0.34) * across, ((row % 5) as f32 + 0.5 - y * 0.34) * down)
                };
                let ring = |k: f32, z: f32| {
                    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                        .map(|(x, y): (f32, f32)| (middle.add(v3(x * w * k, y * h * k, z)), uv(x, y)))
                };
                let (low, high) = (ring(0.45, 0.0), ring(0.36, tall));
                let mut side = |corners: [(Vec3, Vec2); 4], normal: Vec3, shade: f32| {
                    let way = face.transform_vector3(normal.normalize_or_zero());
                    let [a, b, c, d] = corners.map(|(p, uv)| self.vertex(face.transform_point3(p), way, uv, shade, look));
                    self.quad(a, b, c, d)
                };
                side(high, Vec3::Z, 1.0);
                for i in 0..4 {
                    let k = (i + 1) % 4;
                    let out = low[i].0.add(low[k].0).scale(0.5).sub(middle);
                    side([low[i], low[k], high[k], high[i]], out.normalize_or_zero().add(v3(0.0, 0.0, 0.5)), 0.6)
                }
            }
        }
    }

    /// A round border around a face towards +Z.
    pub fn border(&mut self, face: Transform, (width, height): (f32, f32), radius: f32, look: Look) {
        if !self.is_rich() {
            return;
        }
        let (x, y) = (width * 0.5, height * 0.5);
        for side in [-1.0, 1.0] {
            self.wire(face, &[(-x - radius * 0.6, y * side, 0.0), (x + radius * 0.6, y * side, 0.0)], radius, 5, look);
            self.wire(face, &[(x * side, -y, 0.0), (x * side, y, 0.0)], radius, 5, look)
        }
    }

    /// Heads of screws on a face towards +Z.
    pub fn screws(&mut self, face: Transform, points: &[(f32, f32)], radius: f32) {
        if !self.is_rich() {
            return;
        }
        for (x, y) in points {
            let place = face.mul(placed(v3(*x, *y, 0.0), v3(90.0, 0.0, 0.0)));
            self.turned(place, &[(radius, 0.0), (radius * 0.8, radius * 0.4), (0.0005, radius * 0.5)], 5, STEEL)
        }
    }

    /// One in each corner of a face, so far from its sides.
    pub fn corner_screws(&mut self, face: Transform, (width, height): (f32, f32), inside: f32, radius: f32) {
        let (x, y) = (width * 0.5 - inside, height * 0.5 - inside);
        self.screws(face, &[(-x, -y), (x, -y), (x, y), (-x, y)], radius)
    }

    /// Slits for the air on a face towards +Z, one over the other.
    pub fn slits(&mut self, face: Transform, (width, height): (f32, f32), count: usize) {
        if !self.is_rich() {
            return;
        }
        let each = height / count as f32;
        for i in 0..count {
            let y = (i as f32 + 0.5) * each - height * 0.5;
            self.face_with(at_point(face, 0.0, y, 0.0012), width, each * 0.42, HOLE);
            self.wire(face, &[(-width * 0.5, y + each * 0.3, 0.0), (width * 0.5, y + each * 0.3, 0.0)], each * 0.13, 3, IRON)
        }
    }

    /// Half a hoop to pull something by, towards +Z.
    pub fn grip(&mut self, face: Transform, width: f32, radius: f32, look: Look) {
        if !self.is_rich() {
            return;
        }
        let (x, far) = (width * 0.5, radius * 3.6);
        let points = [
            (-x, 0.0, 0.0),
            (-x * 0.96, 0.0, far * 0.7),
            (-x * 0.8, 0.0, far),
            (x * 0.8, 0.0, far),
            (x * 0.96, 0.0, far * 0.7),
            (x, 0.0, 0.0),
        ];
        self.wire(face, &points, radius, 6, look)
    }

    /// Where a key goes.
    pub fn lock(&mut self, face: Transform, radius: f32) {
        if !self.is_rich() {
            return;
        }
        let place = face.mul(placed(NONE, v3(90.0, 0.0, 0.0)));
        self.turned(
            place,
            &[(radius, 0.0), (radius, radius * 0.5), (radius * 0.8, radius * 0.65), (0.0005, radius * 0.6)],
            9,
            STEEL,
        );
        self.box_of(at_point(face, 0.0, 0.0, radius * 0.66), v3(radius * 0.22, radius * 0.9, 0.001), NONE, HOLE)
    }

    /// Knuckles of a hinge, along Y.
    pub fn hinge(&mut self, at: Transform, tall: f32, radius: f32) {
        if !self.is_rich() {
            return;
        }
        for i in 0..3 {
            let (from, each) = (tall * (i as f32 / 3.0 - 0.5), tall / 3.0);
            let outline = [(0.0005, from), (radius, from + 0.002), (radius, from + each - 0.003), (0.0005, from + each - 0.001)];
            self.turned(at, &outline, 6, STEEL)
        }
    }

    // --- The desk and the chair
    pub fn finer_desk_frame(&mut self) {
        if !self.is_rich() {
            return;
        }
        let back = -DESK_DEPTH * 0.5;
        let trim = stuff(T_PLASTIC, v3(0.62, 0.58, 0.52), 2.0);
        // The band that goes loose on the edge of the top, and the rail of the divider.
        let front = -back + 0.0005;
        self.wire(
            HERE,
            &[(-0.69, 0.74, front), (0.2, 0.74, front), (0.55, 0.737, front + 0.004), (0.69, 0.731, front + 0.012)],
            0.0075,
            5,
            trim,
        );
        let rail = stuff(T_METAL, v3(0.95, 0.95, 0.98), 1.4);
        self.wire(HERE, &[(-0.69, 1.052, back + 0.013), (0.69, 1.052, back + 0.013)], 0.0155, 6, rail);
        for x in [-0.685, 0.685] {
            self.wire(HERE, &[(x, 0.76, back + 0.013), (x, 1.052, back + 0.013)], 0.0145, 6, rail)
        }
        for x in [-0.66, 0.66] {
            self.wire(HERE, &[(x, 0.16, back + 0.07), (x, 0.16, -back - 0.07)], 0.014, 5, IRON);
            for z in [back + 0.07, -back - 0.07] {
                self.turned(at_point(HERE, x, 0.0, z), &[(0.034, 0.0), (0.034, 0.012), (0.024, 0.024)], 8, RUBBER);
                self.turned(at_point(HERE, x, 0.7, z), &[(0.024, 0.0), (0.04, 0.012), (0.04, 0.02)], 8, IRON)
            }
        }
    }

    /// The hole of the cables, and what goes through it.
    pub fn grommet(&mut self, at: Transform) {
        if !self.is_rich() {
            return;
        }
        self.turned(at, &[(0.036, 0.0), (0.036, 0.004), (0.028, 0.005), (0.027, 0.001), (0.0005, 0.001)], 10, RUBBER);
        for (i, x) in [-0.008, 0.01].into_iter().enumerate() {
            let away = 0.1 + 0.05 * i as f32;
            self.wire(at, &[(x, 0.0, 0.0), (x, 0.02, 0.01), (x * 3.0, 0.008, 0.05), (x * 5.0, 0.005, away)], 0.004, 4, RUBBER)
        }
    }

    /// Around the glass of a screen that faces +Z, with its light and its buttons.
    pub fn screen_rim(&mut self, glass: Transform, (width, height): (f32, f32)) {
        if !self.is_rich() {
            return;
        }
        self.border(glass, (width + 0.008, height + 0.008), 0.0065, PLASTIC_DARK);
        let below = -height * 0.5 - 0.016;
        for i in 0..4 {
            self.box_of(glass, v3(0.012, 0.004, 0.004), v3(width * 0.5 - 0.09 + 0.02 * i as f32, below, 0.0), STEEL)
        }
        let light = Look { glow: v3(1.0, 0.5, 0.15), energy: 0.5, ..PAINT };
        self.box_of(glass, v3(0.007, 0.003, 0.003), v3(width * 0.5 - 0.005, below, 0.0), light);
        // Behind it.
        let behind = glass.mul(placed(v3(0.0, height * 0.25, -0.0425), v3(0.0, 180.0, 0.0)));
        self.slits(behind, (width * 0.6, 0.06), 5)
    }

    /// The wheel between the buttons, and the cable up to the back of the desk.
    pub fn finer_mouse(&mut self, mouse: Transform) {
        if !self.is_rich() {
            return;
        }
        self.wire(mouse, &[(-0.004, 0.019, -0.026), (0.004, 0.019, -0.026)], 0.0065, 6, STEEL);
        self.wire(
            mouse,
            &[(0.0, 0.0, -0.05), (0.01, -0.005, -0.12), (-0.03, -0.006, -0.2), (0.0, -0.006, -0.3)],
            0.0025,
            4,
            RUBBER,
        )
    }

    pub fn finer_chair(&mut self) {
        if !self.is_rich() {
            return;
        }
        let seam = stuff(T_WEAVE, v3(0.36, 0.36, 0.4), 3.0);
        // The piping of the seat, and the shell under it.
        let around: Vec<_> = (0..=20)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / 20.0).sin_cos();
                let square = |t: f32| t.signum() * t.abs().powf(0.36);
                (square(c) * 0.241, 0.478 + 0.008 * square(s), square(s) * 0.231)
            })
            .collect();
        for piece in around.windows(2) {
            self.wire(HERE, piece, 0.0065, 4, seam)
        }
        self.soft(HERE, v3(0.42, 0.035, 0.4), v3(0.0, 0.415, 0.0), 0.016, PLASTIC_DARK);
        self.soft(HERE, v3(0.17, 0.045, 0.2), v3(0.0, 0.39, 0.02), 0.014, IRON);
        // The levers, with their paddles.
        for side in [-1.0, 1.0] {
            self.wire(
                HERE,
                &[(0.05 * side, 0.39, 0.05), (0.19 * side, 0.385, 0.06), (0.25 * side, 0.375, 0.06)],
                0.0055,
                5,
                STEEL,
            );
            self.ball(at_point(HERE, 0.262 * side, 0.374, 0.06), v3(0.026, 0.006, 0.014), 7, RUBBER)
        }
        // The shell behind the back, held by its screws.
        let shell = placed(v3(0.0, 0.8, 0.296), v3(-2.0, 0.0, 0.0));
        self.soft(shell, v3(0.24, 0.3, 0.022), NONE, 0.011, PLASTIC_DARK);
        self.corner_screws(at_point(shell, 0.0, 0.0, 0.011), (0.24, 0.3), 0.03, 0.008);
        // Pads on the arms.
        for side in [-1.0, 1.0] {
            let pad = [(0.06, 0.69, 0.018), (0.02, 0.696, 0.03), (-0.13, 0.696, 0.03), (-0.17, 0.69, 0.018)]
                .map(|(z, y, w)| (v3(0.27 * side, y, z), w, 0.011));
            self.limb(&pad, Vec3::X, round(7), 1.0, RUBBER)
        }
        // The rings of the gas spring.
        self.turned(HERE, &[(0.034, 0.2), (0.036, 0.21), (0.036, 0.29), (0.03, 0.3)], 9, PLASTIC_DARK)
    }

    /// Two wheels and their hood, in place of the ball that there is from afar.
    pub fn caster(&mut self, at: Transform) {
        if !self.is_rich() {
            return;
        }
        for side in [-1.0, 1.0] {
            let wheel = at.mul(placed(v3(0.012 * side, -0.002, 0.0), v3(0.0, 0.0, 90.0)));
            self.turned(
                wheel,
                &[(0.012, -0.008), (0.028, -0.008), (0.031, -0.004), (0.031, 0.004), (0.028, 0.008), (0.012, 0.008)],
                9,
                RUBBER,
            )
        }
        self.wire(at, &[(0.0, 0.05, 0.0), (0.0, 0.0, 0.0)], 0.006, 5, STEEL);
        self.ball(at_point(at, 0.0, 0.014, 0.0), v3(0.02, 0.022, 0.026), 7, PLASTIC_DARK)
    }

    // --- Doors
    /// Mouldings, the plate at the feet, the lock and what is written on neither side. `side` faces +Z.
    pub fn finer_door(&mut self, side: Transform, lock_x: f32) {
        if !self.is_rich() {
            return;
        }
        let wood = stuff(T_DOOR, v3(1.35, 1.22, 1.1), 1.0);
        for (y, tall) in [(0.52, 0.78), (-0.42, 0.7)] {
            self.border(at_point(side, 0.0, y, 0.0235), (0.78, tall), 0.011, wood);
            self.border(at_point(side, 0.0, y, 0.0235), (0.72, tall - 0.06), 0.006, wood)
        }
        let plate = at_point(side, 0.0, -0.97, 0.027);
        self.box_of(plate, v3(1.1, 0.2, 0.004), NONE, METAL);
        self.corner_screws(at_point(plate, 0.0, 0.0, 0.002), (1.1, 0.2), 0.025, 0.008);
        self.lock(at_point(side, lock_x, -0.1, 0.037), 0.012);
        self.screws(at_point(side, lock_x, -0.04, 0.037), &[(0.0, 0.085), (0.0, -0.085)], 0.006)
    }
}
