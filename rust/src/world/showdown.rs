//! The end of the night: with everybody out, a toy of a staple gun waits in the main corridor. Whoever takes
//! it has Daniel after them for good, until he falls or until he catches them. The badge that opens the
//! exit is in his pocket.

use crate::prelude::*;

/// The red box on the wall of the main corridor, between the storage and the human resources: far from
/// the exit, so that there is a way to go once he falls.
pub const GUN_CASE: Stand = Stand { at: Vec3 { x: 8.9, y: 0.0, z: -33.3 }, yaw: -90.0 };

/// Where the boxes of staples are, all around the gun so that there is always another way to run.
pub const STAPLE_BOXES: [Vec3; 7] = [
    Vec3 { x: 7.6, y: 0.0, z: -43.6 },
    Vec3 { x: -3.2, y: 0.0, z: -37.0 },
    Vec3 { x: -3.2, y: 0.0, z: -25.0 },
    Vec3 { x: 7.6, y: 0.0, z: -22.4 },
    Vec3 { x: -13.4, y: 0.0, z: -31.0 },
    Vec3 { x: 1.2, y: 0.0, z: -45.6 },
    Vec3 { x: 11.4, y: 0.0, z: -29.8 },
];

/// The whole fight never has more than this on the floor and in the air.
pub const MAX_SPECKS: usize = 44;

const GRAVITY: f32 = 9.8;
/// What can be hit of him, a little more than what is drawn.
const BODY: Vec3 = Vec3 { x: 0.72, y: 2.05, z: 0.72 };
/// What he takes of the floor, lying on his back.
const LENGTH: f32 = 2.1;
/// From his feet to the pocket, and how far over the floor it is.
const POCKET: f32 = 1.05;
pub const BADGE_HEIGHT: f32 = 0.45;
/// The directions in which he may fall.
const TURNS: usize = 48;

/// How he ends up on the floor, and from where the player can take the badge.
pub struct Rest {
    pub yaw: f32,
    pub badge: Vec3,
    pub stand: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// Nobody took the gun; it only shows with everybody saved.
    Peace,
    Fight,
    /// He is down, for so many seconds.
    Fallen(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    Blood,
    /// A shot that missed, stuck where it hit.
    Staple,
}

/// A square of blood or a staple, in the air or where it stopped.
#[derive(Clone, Copy)]
pub struct Speck {
    pub stuff: Stuff,
    pub at: Vec3,
    pub velocity: Vec3,
    pub size: f32,
    pub rests: bool,
}

pub struct Showdown {
    pub tuning: ShowdownTuning,
    pub stage: Stage,
    pub staples: usize,
    pub hits: usize,
    pub shots: usize,
    /// Until the next shot.
    pub cooldown: f32,
    /// He is reeling from a hit, or still taking in that the player is armed.
    pub stun_left: f32,
    /// On his knees while that lasts.
    pub kneels: bool,
    /// Where the badge can be taken, once he is down.
    pub badge: Vec3,
    /// Until each box is there again.
    pub boxes: [f32; STAPLE_BOXES.len()],
    pub specks: Vec<Speck>,
}

impl Default for Showdown {
    fn default() -> Showdown {
        Showdown {
            tuning: ShowdownTuning::default(),
            stage: Stage::Peace,
            staples: 0,
            hits: 0,
            shots: 0,
            cooldown: 0.0,
            stun_left: 0.0,
            kneels: false,
            badge: Vec3::ZERO,
            boxes: [0.0; STAPLE_BOXES.len()],
            specks: Vec::new(),
        }
    }
}

impl Showdown {
    pub fn is_on(&self) -> bool {
        self.stage == Stage::Fight
    }

    pub fn has_fallen(&self) -> bool {
        matches!(self.stage, Stage::Fallen(_))
    }

    pub fn hits_left(&self) -> usize {
        self.tuning.hits_to_fell.saturating_sub(self.hits)
    }

    fn is_kneeling_hit(&self) -> bool {
        self.hits.is_multiple_of(self.tuning.hits_to_kneel)
    }

    /// 1 right after a shot, then 0: the kick of the gun and its flash.
    pub fn recoil(&self) -> f32 {
        if self.shots == 0 { 0.0 } else { (self.cooldown / self.tuning.shot_interval).clamp(0.0, 1.0) }
    }

    /// Each hit makes him angrier.
    pub fn rush(&self) -> f32 {
        if self.is_on() { self.hits as f32 * self.tuning.rush_per_hit } else { 0.0 }
    }

    fn drop(&mut self, speck: Speck) {
        if self.specks.len() >= MAX_SPECKS {
            self.specks.remove(0);
        }
        self.specks.push(speck)
    }
}

impl Office {
    /// The gun is there to be taken.
    pub fn is_gun_offered(&self) -> bool {
        self.showdown.stage == Stage::Peace && self.mission.step() == Goal::Fight
    }

    pub fn take_gun(&mut self) {
        let t = self.showdown.tuning;
        self.showdown.stage = Stage::Fight;
        self.showdown.staples = t.magazine;
        self.sting(S_PICKUP, 0.0);
        self.sting(S_SWITCH, -4.0);
        if !self.daniel.active {
            self.summon(MANAGER_ENTRY, MANAGER_YAW)
        }
        // A head start, wherever he is.
        self.showdown.stun_left = t.head_start;
        self.daniel.brain.start_chase(Reason::Showdown);
        self.daniel.brain.events.clear();
        self.daniel.voice_left = 6.0;
        self.cues.push(Cue::Voice { line: V_ANGRY + 2, subtitle: true });
        self.sting(S_SPOTTED, -5.0);
        self.notice(&format!("Pistola de grampos! Clique atira: {} acertos derrubam {}.", t.hits_to_fell, names().manager))
    }

    /// Runs before Daniel's own step.
    pub fn tick_showdown(&mut self, delta: f32) {
        self.tick_specks(delta);
        self.showdown.cooldown = (self.showdown.cooldown - delta).max(0.0);
        match self.showdown.stage {
            Stage::Peace => {}
            Stage::Fight => {
                self.showdown.stun_left = (self.showdown.stun_left - delta).max(0.0);
                self.keep_after_player();
                self.tick_staple_boxes(delta)
            }
            Stage::Fallen(time) => {
                let time = time + delta;
                self.showdown.stage = Stage::Fallen(time);
                self.daniel.pose.stride = (time / self.showdown.tuning.fall_seconds).min(1.0);
            }
        }
    }

    /// From here on he always knows where the player is, also inside a hiding place.
    fn keep_after_player(&mut self) {
        let brain = &mut self.daniel.brain;
        if brain.mood != Mood::Chase {
            brain.start_chase(Reason::Showdown)
        }
        brain.unseen_time = 0.0;
        if let Some(i) = self.player.spot {
            brain.player_hid(self.hideouts[i].place.entrance)
        } else {
            brain.hiding_place_known = false;
            brain.reason = Reason::Showdown;
        }
    }

    // --- Shooting
    /// Where a shot fired now would end, and whether it would be in him.
    pub fn aim(&self) -> (Vec3, bool) {
        let from = self.eye();
        let to = from.add(self.player.gaze().scale(self.showdown.tuning.range));
        let mut nearest: f32 = 1.0;
        for s in &self.solids {
            if s.layer & BLOCKS_BODY != 0
                && let Some(t) = s.hit(from, to)
            {
                nearest = nearest.min(t);
            }
        }
        // The body, or its picture, which moves a few times per second only.
        let him = [self.daniel.at, self.daniel.pose.at].into_iter().filter_map(|at| {
            let body = Solid::centered(at.add(v3(0.0, BODY.y * 0.5, 0.0)), BODY, 0);
            let inside = (at.x - from.x).abs() < BODY.x * 0.5 && (at.z - from.z).abs() < BODY.z * 0.5;
            let t = if inside { 0.0 } else { body.hit(from, to)? };
            // The box is wider than he is, and comes out of the other side of a door he leans on.
            let end = from.lerp(to, t);
            line_clear(&self.solids, end, v3(at.x, end.y, at.z), BLOCKS_BODY).then_some(t)
        });
        let hit = him.reduce(f32::min).filter(|t| self.daniel.active && *t < nearest);
        (from.lerp(to, hit.unwrap_or(nearest)), hit.is_some())
    }

    pub fn shoot(&mut self) {
        if !self.showdown.is_on() || self.showdown.cooldown > 0.0 {
            return;
        }
        if self.showdown.staples == 0 {
            self.sting(S_SWITCH, -8.0);
            self.notice("Sem grampos! Corra até uma caixa amarela.");
            return;
        }
        self.showdown.staples -= 1;
        self.showdown.shots += 1;
        self.showdown.cooldown = self.showdown.tuning.shot_interval;
        let pitch = self.rng.range_f32(0.95, 1.06);
        self.cues.push(Cue::Sound { id: S_SHOT, at: None, db: -2.0, pitch });
        let (end, is_hit) = self.aim();
        if is_hit {
            self.hit_daniel(end)
        } else {
            let end = end.sub(self.player.gaze().scale(0.02));
            self.showdown.drop(Speck { stuff: Stuff::Staple, at: end, velocity: Vec3::ZERO, size: 0.03, rests: true })
        }
    }

    pub fn hit_daniel(&mut self, at: Vec3) {
        let t = self.showdown.tuning;
        self.showdown.hits += 1;
        self.sound(S_SHOT_HIT, at, 3.0);
        let away = v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z).normalize_or_zero();
        self.bleed(at, away);
        if self.showdown.hits_left() == 0 {
            self.fell_daniel(away);
            return;
        }
        let kneels = self.showdown.is_kneeling_hit();
        self.showdown.kneels = kneels || (self.showdown.kneels && self.showdown.stun_left > 0.0);
        let still = if kneels { t.kneel_seconds } else { t.stun_seconds };
        self.showdown.stun_left = self.showdown.stun_left.max(still);
        self.daniel.velocity = Vec3::ZERO;
        // In short stretches: `slide` wants them shorter than his radius.
        for _ in 0..2 {
            self.daniel.at = slide(&self.solids, self.daniel.at, away.scale(t.knockback * 0.5), 0.28, 2.0, BLOCKS_WALKER);
        }
        self.daniel.path_target = None;
        if kneels {
            self.sound(S_BODY_FALL, self.daniel.at, -6.0);
            self.notice(&format!("{} caiu de joelhos! Recarregue numa caixa amarela.", names().manager))
        } else if self.showdown.staples == 0 {
            self.notice("Acabaram os grampos! Pegue uma caixa amarela.")
        }
    }

    // --- Blood: few big squares, as in the consoles of the time
    fn bleed(&mut self, at: Vec3, away: Vec3) {
        for _ in 0..self.showdown.tuning.drops_per_hit {
            let mut spread = |reach: f32| self.rng.range_f32(-reach, reach);
            let velocity = away.scale(1.3).add(v3(spread(1.5), 1.5 + spread(1.2), spread(1.5)));
            let size = 0.085 + spread(0.03);
            self.showdown.drop(Speck { stuff: Stuff::Blood, at, velocity, size, rests: false })
        }
    }

    fn tick_specks(&mut self, delta: f32) {
        for s in &mut self.showdown.specks {
            if s.rests {
                continue;
            }
            s.velocity.y -= GRAVITY * delta;
            let to = s.at.add(s.velocity.scale(delta));
            if to.y <= 0.012 {
                s.at = v3(to.x, 0.012, to.z);
                s.rests = true;
            } else if line_clear(&self.solids, s.at, to, BLOCKS_WALKER) {
                s.at = to;
            } else {
                // Stays on the wall or on the desk.
                s.rests = true;
            }
        }
    }

    // --- His end
    fn fell_daniel(&mut self, away: Vec3) {
        self.showdown.stage = Stage::Fallen(0.0);
        self.showdown.stun_left = 0.0;
        self.mission.fell_daniel();
        self.daniel.active = false;
        self.daniel.velocity = Vec3::ZERO;
        let reached = self.grid.reached(MANAGER_ENTRY);
        let Rest { yaw, badge, stand } = self.rest_for(self.daniel.at, away, &reached);
        self.showdown.badge = badge;
        // The fire begins with the badge: thinking of it from now on, a bit at a time, costs no picture.
        self.fire_plan = Some(FirePlan::new(stand, FireTuning::default(), self.rng.draw()));
        self.daniel.yaw = yaw;
        self.daniel.pose = Pose { at: self.daniel.at, yaw, stance: Stance::Fallen, stride: 0.0, moving: false };
        self.cues.push(Cue::Stop(S_VOICE + V_ANGRY + 2));
        self.cues.push(Cue::Voice { line: 0, subtitle: true });
        self.sound(S_BODY_FALL, self.daniel.at, 4.0);
        self.notice(&format!("{} caiu! O crachá está no bolso dele.", names().manager))
    }

    /// On his back, away from the shot or to the nearest side with room for all of him, and with the badge
    /// where the player gets. Between chairs and desks there may be no such side: then the one with the
    /// most room, and the badge slips out of the pocket to the nearest place that can be reached.
    pub fn rest_for(&self, at: Vec3, away: Vec3, reached: &[bool]) -> Rest {
        let straight = yaw_of(away.scale(-1.0));
        let turn = |k: usize| k.div_ceil(2) as f32 * TAU / TURNS as f32 * if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let from = at.add(v3(0.0, 0.3, 0.0));
        let room = |yaw: f32| {
            let along = |side: f32| {
                let start = from.add(forward_of(yaw + PI * 0.5).scale(side));
                let end = start.sub(forward_of(yaw).scale(LENGTH));
                let hits = self.solids.iter().filter(|s| s.layer & BLOCKS_BODY != 0).filter_map(|s| s.hit(start, end));
                hits.fold(1.0, f32::min)
            };
            along(-0.25).min(along(0.0)).min(along(0.25))
        };
        let pocket = |yaw: f32, far: f32| at.sub(forward_of(yaw).scale(far)).add(v3(0.0, BADGE_HEIGHT, 0.0));
        let mut most = (0.0, straight);
        for yaw in (0..TURNS).map(|k| straight + turn(k)) {
            let room = room(yaw);
            if room == 1.0
                && let Some(stand) = self.stand_for_badge(pocket(yaw, POCKET), reached)
            {
                return Rest { yaw, badge: pocket(yaw, POCKET), stand };
            }
            if room > most.0 {
                most = (room, yaw)
            }
        }
        let yaw = most.1;
        for far in [POCKET, 0.8, 0.6, 0.4, 0.2, 0.0] {
            let badge = pocket(yaw, far);
            if let Some(stand) = self.stand_for_badge(badge, reached) {
                return Rest { yaw, badge, stand };
            }
        }
        // Where somebody can stand, whoever is there can also take it.
        let gap = |cell: &usize| flat_distance(self.grid.center(*cell), at);
        let nearest = (0..reached.len()).filter(|cell| reached[*cell]).min_by(|a, b| gap(a).total_cmp(&gap(b)));
        let stand = nearest.map_or(at, |cell| self.grid.center(cell));
        Rest { yaw, badge: stand.add(v3(0.0, BADGE_HEIGHT, 0.0)), stand }
    }

    /// The nearest place to stand from which the badge is in sight and within reach.
    fn stand_for_badge(&self, badge: Vec3, reached: &[bool]) -> Option<Vec3> {
        let t = &self.player.tuning;
        let eye = v3(0.0, t.stand_height - t.eye_offset, 0.0);
        let serves = |at: &Vec3| {
            let eye = at.add(eye);
            eye.distance(badge) < t.use_reach - 0.1 && line_clear(&self.solids, eye, badge, BLOCKS_BODY)
        };
        let around = self.grid.cells_around(badge, t.use_reach).filter(|cell| reached[*cell]).map(|cell| self.grid.center(cell));
        let mut near: Vec<Vec3> = around.collect();
        near.sort_unstable_by(|a, b| flat_distance(*a, badge).total_cmp(&flat_distance(*b, badge)));
        near.into_iter().find(serves)
    }

    /// Under his chest once he is on the floor, and how much it has spread, from 0 to 1.
    pub fn blood_pool(&self) -> Option<(Vec3, f32)> {
        let Stage::Fallen(time) = self.showdown.stage else {
            return None;
        };
        let t = self.showdown.tuning;
        let spread = ((time - t.fall_seconds) / t.pool_seconds).clamp(0.0, 1.0);
        let pose = self.daniel.pose;
        (spread > 0.0).then(|| (pose.at.sub(forward_of(pose.yaw).scale(1.25)), spread))
    }

    // --- Staples
    /// Whoever passes over a box takes it: there is no time for keys.
    fn tick_staple_boxes(&mut self, delta: f32) {
        let t = self.showdown.tuning;
        for (i, at) in STAPLE_BOXES.into_iter().enumerate() {
            self.showdown.boxes[i] = (self.showdown.boxes[i] - delta).max(0.0);
            let near = self.player.spot.is_none() && flat_distance(at, self.player.at) < t.box_reach;
            if near && self.showdown.boxes[i] == 0.0 && self.showdown.staples < t.magazine {
                self.showdown.boxes[i] = t.box_rest;
                self.showdown.staples = t.magazine;
                self.sting(S_PICKUP, 0.0);
                // With a coffee: out of breath there is no fight, only a capture.
                self.player.stamina = Stamina::new(self.player.tuning);
                self.notice("Pistola recarregada, e um café: fôlego cheio.")
            }
        }
    }

    pub fn is_box_there(&self, i: usize) -> bool {
        self.showdown.is_on() && self.showdown.boxes[i] == 0.0
    }

    /// Which way the nearest box is, for whoever has nothing left to shoot.
    pub fn staples_hint(&self) -> String {
        if !self.showdown.is_on() || self.showdown.staples > 0 {
            return String::new();
        }
        let here = self.player.at;
        let there = (0..STAPLE_BOXES.len()).filter(|i| self.is_box_there(*i)).map(|i| STAPLE_BOXES[i]);
        let Some(at) = there.min_by(|a, b| flat_distance(*a, here).total_cmp(&flat_distance(*b, here))) else {
            return "Sem grampos: as caixas já voltam.".to_string();
        };
        let turn = angle_difference(self.player.yaw, yaw_of(at.sub(here)));
        let side = if turn.abs() < 0.6 {
            "à frente"
        } else if turn.abs() > 2.4 {
            "atrás"
        } else if turn > 0.0 {
            "à esquerda"
        } else {
            "à direita"
        };
        format!("Caixa de grampos: {:.0} m {side}", flat_distance(at, here))
    }

    /// The badge half out of his pocket, once he is on the floor and while it is still there.
    pub fn badge_on_body(&self) -> Option<Vec3> {
        let Stage::Fallen(time) = self.showdown.stage else {
            return None;
        };
        let is_there = time >= self.showdown.tuning.fall_seconds && !self.mission.has_badge;
        is_there.then_some(self.showdown.badge)
    }

    pub fn take_badge(&mut self) {
        if !self.mission.take_badge() {
            return;
        }
        self.sting(S_PICKUP, 0.0);
        self.start_fire()
    }
}

const TOY_ORANGE: Vec3 = Vec3 { x: 1.0, y: 0.45, z: 0.08 };
const TOY_BLUE: Vec3 = Vec3 { x: 0.12, y: 0.5, z: 0.85 };
const STAPLE_YELLOW: Vec3 = Vec3 { x: 1.0, y: 0.8, z: 0.12 };
/// A trace of their own light: the office is dark.
const TOY: Look = Look { glow: WHITE, energy: 0.12, ..PAINT };
const BLOOD: Look = Look { tile: T_BLOOD, glow: WHITE, energy: 0.22, finish: Finish::Cutout, ..PAINT };

impl Mesh {
    /// A stapler with a grip: orange and blue plastic, pointing to -Z. Origin at the hand.
    pub fn staple_gun(&mut self, at: Transform) {
        let part = |tint: Vec3| Look { tint, ..TOY };
        self.rounded(at.mul(placed(v3(0.0, -0.05, 0.03), v3(-14.0, 0.0, 0.0))), v3(0.044, 0.13, 0.055), 0.016, part(TOY_BLUE));
        self.soft(at, v3(0.05, 0.035, 0.27), v3(0.0, 0.02, -0.07), 0.013, part(TOY_BLUE));
        self.rounded(at.mul(placed(v3(0.0, 0.068, -0.06), v3(-5.0, 0.0, 0.0))), v3(0.056, 0.05, 0.25), 0.02, part(TOY_ORANGE));
        self.soft(at, v3(0.028, 0.028, 0.045), v3(0.0, 0.03, -0.22), 0.0, METAL);
        self.wire(
            at,
            &[(0.0, 0.004, -0.05), (0.0, -0.036, -0.045), (0.0, -0.04, -0.01), (0.0, -0.02, 0.01)],
            0.004,
            5,
            part(TOY_BLUE),
        );
        self.wire(at, &[(0.0, 0.005, -0.03), (0.0, -0.018, -0.026), (0.0, -0.03, -0.031)], 0.0055, 5, part(STAPLE_YELLOW));
        // Tape around the grip: it broke once.
        self.rounded(
            at.mul(placed(v3(0.0, -0.075, 0.037), v3(-14.0, 0.0, 0.0))),
            v3(0.047, 0.03, 0.058),
            0.016,
            stuff(T_PLAIN, v3(0.5, 0.48, 0.42), 4.0),
        )
    }

    /// The frame on the wall, open at the front.
    pub fn gun_case(&mut self, _: u64) {
        let red = Look { tint: v3(0.8, 0.12, 0.1), ..TOY };
        self.box_of(HERE, v3(0.5, 0.42, 0.03), v3(0.0, 1.35, 0.045), PLASTIC_DARK);
        for side in [-1.0, 1.0] {
            self.box_of(HERE, v3(0.04, 0.5, 0.16), v3(0.25 * side, 1.35, 0.1), red);
            self.box_of(HERE, v3(0.54, 0.04, 0.16), v3(0.0, 1.35 + 0.23 * side, 0.1), red)
        }
    }

    /// Hides what is inside until everybody is saved.
    pub fn gun_shutter(&mut self, at: Transform) {
        self.box_of(at, v3(0.46, 0.42, 0.012), v3(0.0, 1.35, 0.15), IRON);
        for i in 0..7 {
            self.block(at, v3(0.46, 0.062, 0.008), v3(0.0, 1.17 + 0.06 * i as f32, 0.156), WHITE, METAL, v3(9.0, 0.0, 0.0))
        }
    }

    pub fn staple_box(&mut self, at: Transform) {
        let card = Look { tint: STAPLE_YELLOW, glow: WHITE, energy: 0.3, ..stuff(T_CARDBOARD, WHITE, 2.0) };
        self.soft(at, v3(0.34, 0.2, 0.24), v3(0.0, 0.1, 0.0), 0.012, card);
        self.box_of(at, v3(0.345, 0.05, 0.245), v3(0.0, 0.1, 0.0), Look { tint: v3(0.75, 0.12, 0.1), ..TOY });
        for (i, x) in [-0.08, 0.0, 0.09].into_iter().enumerate() {
            self.block(at, v3(0.05, 0.018, 0.13), v3(x, 0.208, 0.02), WHITE, METAL, v3(0.0, i as f32 * 25.0 - 20.0, 0.0))
        }
    }

    /// One unit of side, to be shrunk into each drop.
    pub fn blood_drop(&mut self, at: Transform) {
        self.ball(at, v3(0.5, 0.5, 0.5), 7, Look { tint: v3(0.8, 0.03, 0.035), ..BLOOD })
    }

    pub fn stuck_staple(&mut self, at: Transform) {
        self.box_of(at, v3(1.0, 1.0, 1.0), Vec3::ZERO, METAL)
    }

    /// Around the middle, a metre and a half across, with arms where the floor is lower.
    pub fn blood_pool(&mut self, at: Transform) {
        let rim =
            |turn: f32| 0.62 + 0.09 * (turn * 3.0 + 0.6).sin() + 0.07 * (turn * 5.0 + 2.0).sin() + 0.03 * (turn * 11.0).sin();
        for (y, part, tint) in [(0.004, 1.0, v3(0.55, 0.02, 0.025)), (0.007, 0.82, v3(0.75, 0.025, 0.03))] {
            let first = self.vertices.len();
            let look = Look { tint, ..BLOOD };
            self.put(at.transform_point3(v3(0.0, y, 0.0)), at.y, Vec2::new(0.5, 0.5), WHITE, look);
            let sides = 36;
            for i in 0..=sides {
                let turn = TAU * (i % sides) as f32 / sides as f32;
                let (x, z) = (turn.cos() * rim(turn) * part, turn.sin() * rim(turn) * part);
                self.put(at.transform_point3(v3(x, y, z)), at.y, Vec2::new(0.5 + x * 0.6, 0.5 + z * 0.6), WHITE, look)
            }
            for i in 0..sides {
                self.triangles(first, &[0, i + 2, i + 1])
            }
        }
    }
}
