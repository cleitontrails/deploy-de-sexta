//! What changes on the floor without walking: the colleagues, the screens and their texts, the small
//! lamps, the Christmas lights and the balloons. The renderer only draws the lists made here.

use crate::prelude::*;

// After the pieces of the four colleagues.
pub const P_BIG_SCREEN: usize = 36;
pub const P_LENS: usize = 37;
pub const P_SWITCH_LAMP: usize = 38;
pub const P_PHONE_LAMP: usize = 39;
pub const P_DOOR_MARK: usize = 40;
pub const P_RECEIPT: usize = 41;
pub const P_TREE_STRINGS: usize = 42;
pub const P_RACK_STRINGS: usize = 44;
pub const P_FLAMES: usize = 46;
pub const P_BALLOONS: usize = 49;
pub const TREE_AT: Vec3 = Vec3 { x: 3.9, y: 0.0, z: -50.6 };
pub const TREE_SWAP: f32 = 0.9;
pub const RACK_SWAP: f32 = 0.37;
pub const PHONE_BLINK: f32 = 0.6;

/// What the camera takes in.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub ahead: Vec3,
    /// Nothing farther than this counts.
    pub reach: f32,
    /// Sine and cosine of half of the cone that holds the picture.
    pub cone: (f32, f32),
}

impl View {
    /// What the player sees: half of the diagonal of the picture is 50.4 degrees.
    pub fn of_player(eye: Vec3, ahead: Vec3) -> View {
        View { eye, ahead, reach: 60.0, cone: (0.7705, 0.6374) }
    }

    /// What a light sees, given half of its cone in radians.
    pub fn of_light(eye: Vec3, ahead: Vec3, reach: f32, half: f32) -> View {
        // Its picture is square, and holds a little more than the cone.
        let corner = ((half + 0.02).tan() * std::f32::consts::SQRT_2).atan();
        View { eye, ahead, reach, cone: corner.sin_cos() }
    }

    /// Whether a ball may show in the picture: a cone around the view that holds its corners.
    pub fn holds(&self, center: Vec3, radius: f32) -> bool {
        let to = center.sub(self.eye);
        let along = to.dot(self.ahead);
        if along > self.reach + radius {
            return false;
        }
        if along < -radius {
            return false;
        }
        let aside = (to.length_sq() - along * along).max(0.0).sqrt();
        aside * self.cone.1 - along * self.cone.0 <= radius
    }
}

/// Things drawn together, lit as one.
pub struct Cluster {
    pub center: Vec3,
    pub radius: f32,
    /// Its props are those from this one to the first of the next cluster.
    first: usize,
}

/// The clusters that may show, in lists that are used again in every picture.
#[derive(Default)]
pub struct Scene {
    /// None takes everything, wherever it is.
    pub view: Option<View>,
    clusters: Vec<Cluster>,
    props: Vec<Prop>,
}

impl Scene {
    /// Whatever is added next belongs to this cluster. False when it would not show.
    pub fn open(&mut self, center: Vec3, radius: f32, reach: f32) -> bool {
        // With some room for what casts a shadow from just outside the picture.
        let shows = self.view.is_none_or(|v| v.eye.distance(center) <= reach && v.holds(center, radius + 0.3));
        if shows {
            self.clusters.push(Cluster { center, radius, first: self.props.len() });
        }
        shows
    }

    pub fn put(&mut self, mesh: usize, at: Transform) {
        self.props.push(Prop { mesh, at });
    }

    pub fn clusters(&self) -> impl Iterator<Item = (&Cluster, &[Prop])> {
        self.clusters.iter().enumerate().map(|(i, c)| {
            let end = self.clusters.get(i + 1).map_or(self.props.len(), |next| next.first);
            (c, &self.props[c.first..end])
        })
    }
}

/// A text that may change, drawn on a screen.
pub struct Board {
    pub how: Lettering,
    pub text: String,
}

/// Every mesh of the clusters, in the order of the constants above.
pub fn build_catalogue(p: &Plan) -> Vec<Mesh> {
    let mut all = build_people();
    let mut screen = Mesh::default();
    screen.panel(HERE, 5.6, 2.0, BIG_SCREEN);
    all.push(screen);
    let mut lens = Mesh::default();
    lens.block(HERE, v3(0.12, 0.09, 0.03), Vec3::ZERO, v3(0.5, 0.7, 1.0), TUBE, NO_TURN);
    all.push(lens);
    let mut lamp = Mesh::default();
    lamp.block(HERE, v3(0.09, 0.05, 0.03), Vec3::ZERO, v3(1.0, 0.25, 0.15), BULB, NO_TURN);
    all.push(lamp);
    let mut phone = Mesh::default();
    phone.block(HERE, v3(0.09, 0.06, 0.05), Vec3::ZERO, v3(0.35, 1.0, 0.45), BULB, NO_TURN);
    all.push(phone);
    let mut mark = Mesh::default();
    mark.block(HERE, v3(0.34, 0.16, 0.075), Vec3::ZERO, v3(0.3, 1.0, 0.45), BULB, NO_TURN);
    all.push(mark);
    let mut receipt = Mesh::default();
    receipt.block(HERE, v3(0.2, 0.012, 0.42), v3(0.0, 0.02, 0.0), WHITE, RECEIPT_PAPER, v3(3.0, 0.0, 0.0));
    for i in 0..5 {
        let k = i as f32;
        receipt.paint(
            HERE,
            v3(if i % 2 == 0 { 0.14 } else { 0.1 }, 0.004, 0.02),
            v3(0.0, 0.03 - 0.0037 * (k - 2.0), -0.14 + 0.07 * k),
            v3(0.3, 0.3, 0.34),
        )
    }
    all.push(receipt);
    for which in 0..2 {
        let mut string = Mesh::default();
        string.tree_string(which);
        all.push(string)
    }
    let mut rng = Rng::seeded(404);
    for _ in 0..2 {
        let mut leds = Mesh::default();
        let colors: [Vec3; 4] = [v3(0.3, 1.0, 0.4), v3(0.3, 1.0, 0.4), v3(0.3, 0.6, 1.0), v3(1.0, 0.5, 0.1)];
        for _ in 0..26 {
            let at = v3(-0.26 + 0.06 * (rng.below(10) as f32), 0.22 + 0.16 * (rng.below(11) as f32), 0.37);
            leds.block(HERE, v3(0.03, 0.03, 0.02), at, colors[rng.below(4)], BULB, NO_TURN)
        }
        all.push(leds)
    }
    for moment in 0..3 {
        let mut flames = Mesh::default();
        flames.flames(moment);
        all.push(flames)
    }
    for b in &p.balloons {
        let mut bunch = Mesh::default();
        bunch.balloons(HERE, b.seed);
        all.push(bunch)
    }
    all
}

/// Which of the two strings is lit; the first one begins.
pub fn is_first_string(elapsed: f32, swap: f32) -> bool {
    ((elapsed / swap) as usize) % 2 == 0
}

impl Office {
    /// Fills the scene with what may show in its view.
    pub fn set_scene(&self, all: &mut Scene) {
        all.clusters.clear();
        all.props.clear();
        for c in self.coworkers.iter().filter(|c| c.is_here) {
            if all.open(coworker_stand(c.who).at.add(v3(0.0, 0.8, 0.0)), 1.1, 21.0) {
                stuck_body(c.who, self.elapsed, &mut all.props);
            }
        }
        for e in self.evacuees.iter().filter(|e| e.state == Leaving::Walking) {
            all.body(e.who, e.pose);
        }
        self.set_screens(all);
        self.set_flames(all);
        self.set_lamps(all);
        if all.open(TREE_AT.add(v3(0.0, 1.1, 0.0)), 1.5, 21.0) {
            let string = usize::from(!is_first_string(self.elapsed, TREE_SWAP));
            all.put(P_TREE_STRINGS + string, placed_yaw(TREE_AT, 0.0));
        }
        let leds = P_RACK_STRINGS + usize::from(!is_first_string(self.elapsed, RACK_SWAP));
        for rack in RACKS {
            let at = v3(rack.0, 0.0, rack.1);
            if all.open(at.add(Vec3::Y), 1.2, 21.0) {
                all.put(leds, placed_yaw(at, rack.2));
            }
        }
        for (i, b) in self.balloons.iter().enumerate() {
            if all.open(b.at.sub(v3(0.0, 0.6, 0.0)), 1.3, 21.0) {
                all.put(P_BALLOONS + i, placed(b.at, v3(b.tilt_x, 0.0, b.tilt_z)));
            }
        }
    }

    /// The big screen, the projectors and the switches that turn them off.
    fn set_screens(&self, all: &mut Scene) {
        let off = self.colleagues.meeting.off;
        let screen = WALL_SCREEN.point(v3(0.0, 1.45, 0.065));
        if !off[2] && all.open(screen, 3.1, 40.0) {
            all.put(P_BIG_SCREEN, placed_yaw(screen, WALL_SCREEN.yaw));
        }
        for (i, x) in [1.42, -1.58].into_iter().enumerate() {
            let at = WALL_SCREEN.point(v3(x, HEIGHT - 0.36, 4.03));
            if !off[i] && all.open(at, 0.2, 21.0) {
                all.put(P_LENS, placed_yaw(at, WALL_SCREEN.yaw + 180.0));
            }
        }
        if !self.colleagues.meeting.is_over() && all.open(PANEL.point(v3(0.0, 1.6, 0.08)), 0.5, 21.0) {
            for i in (0..3).filter(|i| !off[*i]) {
                all.put(P_SWITCH_LAMP, PANEL.place().mul(placed_yaw(v3(-0.27 + 0.27 * i as f32, 1.62, 0.085), 0.0)));
            }
        }
    }

    /// The lamps of the phones, and the green mark on the doors somebody would hold.
    fn set_lamps(&self, all: &mut Scene) {
        let blinking = self.elapsed.rem_euclid(PHONE_BLINK * 2.0) < PHONE_BLINK;
        if self.colleagues.roster.help(Who::Meeting) == Help::Ready && blinking {
            for phone in PHONES {
                let at = phone.place().mul(placed_yaw(v3(0.05, 1.52, 0.085), 0.0));
                if all.open(at.translation, 0.2, 25.0) {
                    all.put(P_PHONE_LAMP, at);
                }
            }
        }
        if self.colleagues.roster.help(Who::Contract) == Help::Ready {
            for d in &self.doors[..HOLDABLE_DOORS] {
                let at = hinged(d.spot.at, d.spot.yaw, DOOR_WIDTH * -0.5, 0.0, d.angle)
                    .mul(placed_yaw(v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5 + 0.62, 0.0), 0.0));
                if all.open(at.translation, 0.3, 21.0) {
                    all.put(P_DOOR_MARK, at);
                }
            }
        }
    }
}

impl Scene {
    fn body(&mut self, who: Who, pose: BodyPose) {
        if self.open(pose.at.add(v3(0.0, 0.8, 0.0)), 1.1, 30.0) {
            standing_body(who, pose, &mut self.props);
        }
    }
}

/// A leaf that turns around a hinge at (x, z) of its frame.
pub fn hinged(at: Vec3, yaw: f32, x: f32, z: f32, angle: f32) -> Transform {
    placed_yaw(at, yaw).mul(placed_yaw(v3(x, 0.0, z), angle))
}

impl Office {
    /// The lights that change with the game. The lamps on the ceiling and the exit are apart.
    pub fn scenery_lights(&self, all: &mut Vec<Light>) {
        let first = all.len();
        self.lights_of_things(all);
        for light in &mut all[first..] {
            if self.is_light_out(light) {
                light.color = Vec3::ZERO;
            }
        }
        self.fire_lights(all)
    }

    fn lights_of_things(&self, all: &mut Vec<Light>) {
        let left = (self.colleagues.meeting.remaining() as f32) / 3.0;
        if left > 0.0 {
            all.push(glow_at(WALL_SCREEN.point(v3(0.0, 1.5, 1.8)), v3(0.4, 0.62, 1.0), 1.5 * left, 7.5, L_OPEN))
        }
        let tree: f32 = if is_first_string(self.elapsed, TREE_SWAP) { 1.3 } else { 1.066 };
        all.push(glow_at(TREE_AT.add(v3(-0.9, 1.5, 0.5)), v3(1.0, 0.62, 0.28), tree * 0.4, 6.5, L_OPEN));
        let racks: f32 = if is_first_string(self.elapsed, RACK_SWAP) { 0.8 } else { 0.656 };
        for rack in RACKS {
            all.push(glow_at(
                placed_yaw(v3(rack.0, 0.0, rack.1), rack.2).transform_point3(v3(0.0, 1.2, 0.8)),
                v3(0.35, 0.75, 1.0),
                racks,
                3.5,
                L_SERVERS,
            ))
        }
        let totem = if self.colleagues.renewal.is_done() { v3(0.5, 1.0, 0.6) } else { v3(1.0, 0.72, 0.4) };
        all.push(glow_at(TOTEM.point(v3(0.0, 1.4, 0.5)), totem, 0.9, 2.6, L_OPEN));
    }
}

pub fn glow_at(at: Vec3, color: Vec3, energy: f32, reach: f32, layers: u32) -> Light {
    Light { at, color: to_linear(color).scale(energy), reach, layers: layers | L_MOVING, decay: 1.0 }
}

// --- Texts
/// Between two lines of each log.
const LOG_SECONDS: f32 = 1.7;
const TV_SECONDS: f32 = 1.4;
const INVITE_SECONDS: f32 = 0.45;

/// So many lines of a log that rolls without end.
pub fn rolling(lines: &[&str], count: usize, seconds: f32, elapsed: f32) -> String {
    let first = (elapsed / seconds) as usize;
    let mut shown = String::new();
    for i in 0..count {
        shown = format!("{shown}{}{}", if i == 0 { "" } else { "\n" }, lines[(first + i) % lines.len()]);
    }
    shown
}

impl Office {
    /// Changes only when some text of the boards does.
    pub fn board_state(&self) -> [usize; 7] {
        let round = |seconds: f32| (self.elapsed / seconds) as usize;
        [
            round(LOG_SECONDS),
            round(TV_SECONDS),
            round(INVITE_SECONDS),
            usize::from(self.colleagues.meeting.off[2]),
            (self.colleagues.rollback * 100.0) as usize + usize::from(self.mission.rolled_back),
            self.colleagues.renewal.signed_steps() + usize::from(self.colleagues.renewal.progress > 0.0),
            usize::from(self.colleagues.roster.is_online()),
        ]
    }

    /// Always the same ones in the same order; an empty text is a screen that is off.
    pub fn boards(&self) -> Vec<Board> {
        let green = v3(0.55, 1.0, 0.65);
        let red = v3(1.0, 0.42, 0.36);
        let pale = v3(0.75, 0.92, 1.0);
        let t = self.elapsed;
        let on = !self.colleagues.meeting.off[2];
        let n = names();
        let calling = format!("> avisando {}", n.manager);
        let log = rolling(
            &["> build ok", "> tabela travada", "> rollback: segunda", "> tentando de novo", &calling],
            2,
            LOG_SECONDS,
            t,
        );
        let tv = rolling(
            &[&n.access, "  sem rede", &n.expenses, "  212 na fila", &n.projects, "  0%", &n.meetings, "  47 novas"],
            4,
            TV_SECONDS,
            t,
        );
        let invites = rolling(&[&n.meetings, " aceitar?", " > SIM", " conflito", " remarcando", ""], 3, INVITE_SECONDS, t);
        let desk = slot_place(LOOP_SLOT);
        vec![
            Board {
                how: Lettering {
                    at: WALL_SCREEN.point(v3(-2.65, 2.5, 0.09)),
                    yaw: WALL_SCREEN.yaw,
                    pixel: 0.085,
                    color: red,
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: if on { format!("{} CAIU", names().deploy_system) } else { "".to_string() },
            },
            Board {
                how: Lettering {
                    at: WALL_SCREEN.point(v3(-2.65, 1.5, 0.09)),
                    yaw: WALL_SCREEN.yaw,
                    pixel: 0.042,
                    color: green,
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: if on { log } else { "".to_string() },
            },
            Board {
                how: Lettering {
                    at: ROOM_TV.point(v3(-0.74, 1.68, 0.0)),
                    yaw: ROOM_TV.yaw,
                    pixel: 0.0142,
                    color: pale,
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: tv,
            },
            Board {
                how: Lettering {
                    at: desk.transform_point3(v3(0.0, 1.07, -0.105)),
                    yaw: if LOOP_SLOT.side > 0 { 0.0 } else { 180.0 },
                    pixel: 0.0066,
                    color: pale,
                    centered: true,
                    limit: 0.0,
                    layers: 2,
                },
                text: invites,
            },
            Board {
                how: Lettering {
                    at: TERMINAL.point(v3(-0.25, 1.21, -0.105)),
                    yaw: TERMINAL.yaw,
                    pixel: 0.0068,
                    color: green,
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: format!("{}\nROLLBACK\n{}", names().deploy_system, self.rollback_status()),
            },
            Board {
                how: Lettering {
                    at: TOTEM.point(v3(-0.26, 1.49, 0.012)),
                    yaw: TOTEM.yaw,
                    pixel: 0.0085,
                    color: v3(1.0, 0.85, 0.6),
                    centered: false,
                    limit: 0.0,
                    layers: 2,
                },
                text: format!("{}\n{}\n{}", names().access, names().coworkers[2], self.renewal_status()),
            },
        ]
    }

    pub fn rollback_status(&self) -> String {
        if self.mission.rolled_back {
            return "concluído".to_string();
        }
        let percent = (self.colleagues.rollback * 100.0) as usize;
        if percent == 0 { "pronto".to_string() } else { format!("{percent}%") }
    }

    pub fn renewal_status(&self) -> String {
        let r = self.colleagues.renewal;
        if r.is_done() {
            return "renovado".to_string();
        }
        if !self.colleagues.roster.is_online() {
            return "fora do ar".to_string();
        }
        if r.progress <= 0.0 {
            return "VENCIDO".to_string();
        }
        match r.signed_steps() {
            0 => "1/3 cadastro".to_string(),
            1 => "2/3 termo".to_string(),
            _ => "3/3 assinatura".to_string(),
        }
    }
}
