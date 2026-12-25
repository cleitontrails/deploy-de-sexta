//! The colleagues on their feet: the rescued one who walks with the player, and the three who go
//! and wait by the exit.

use crate::prelude::*;

/// A body that finds its way and opens doors. Nobody collides with it.
pub struct Walker {
    pub at: Vec3,
    /// Radians.
    pub yaw: f32,
    pub velocity: Vec3,
    /// The next corner is the last one.
    pub path: Vec<Vec3>,
    pub path_target: Option<Vec3>,
    /// The door that has to get out of the way first.
    pub door: Option<usize>,
    pub stuck_origin: Vec3,
    pub stuck_time: f32,
    pub stride: f32,
    pub step_left: f32,
}

impl Default for Walker {
    fn default() -> Walker {
        Walker {
            at: Vec3::ZERO,
            yaw: 0.0,
            velocity: Vec3::ZERO,
            path: Vec::new(),
            path_target: None,
            door: None,
            stuck_origin: Vec3::ZERO,
            stuck_time: 0.0,
            stride: 0.0,
            step_left: 0.0,
        }
    }
}

/// How a colleague is drawn: few poses per second.
#[derive(Clone, Copy)]
pub struct BodyPose {
    pub at: Vec3,
    pub yaw: f32,
    pub stride: f32,
    pub moving: bool,
    pub low: bool,
    /// 0..1, how far under a desk.
    pub tuck: f32,
    pub glide_clock: f32,
    pub pose_clock: f32,
}

impl Default for BodyPose {
    fn default() -> BodyPose {
        BodyPose {
            at: Vec3::ZERO,
            yaw: 0.0,
            stride: 0.0,
            moving: false,
            low: false,
            tuck: 0.0,
            glide_clock: 0.0,
            pose_clock: 0.0,
        }
    }
}

impl BodyPose {
    pub fn snap(&mut self, w: &Walker) {
        self.at = w.at;
        self.yaw = w.yaw;
    }

    pub fn advance(&mut self, delta: f32, w: &Walker, moving: bool, low: bool, tuck: f32, pose_fps: f32) {
        self.glide_clock += delta;
        if self.glide_clock >= 1.0 / 18.0 {
            self.glide_clock = 0.0;
            self.snap(w)
        }
        self.pose_clock += delta;
        if self.pose_clock >= 1.0 / pose_fps {
            self.pose_clock = 0.0;
            self.stride = w.stride;
            self.moving = moving;
            self.low = low;
            self.tuck = tuck;
        }
    }
}

impl Walker {
    pub fn head_for(&mut self, grid: &NavGrid, target: Vec3) {
        self.path = grid.path(self.at, target);
        self.path_target = Some(target);
    }

    /// The direction to the next corner, or none when there.
    pub fn direction(&mut self) -> Vec3 {
        while !self.path.is_empty() && flat_distance(self.at, self.path[self.path.len() - 1]) < 0.15 {
            let _ = self.path.pop();
        }
        if self.path.is_empty() {
            return Vec3::ZERO;
        }
        let gap = self.path[self.path.len() - 1].sub(self.at);
        v3(gap.x, 0.0, gap.z).normalize_or_zero()
    }

    pub fn turn_to(&mut self, facing: Vec3, rate: f32) {
        if facing.x.hypot(facing.z) > 0.05 {
            self.yaw += angle_difference(self.yaw, yaw_of(facing)) * rate;
        }
    }

    /// True when it has been pushing against something for a while.
    pub fn is_stuck(&mut self, delta: f32, wants_to_move: bool, seconds: f32, distance: f32) -> bool {
        if !wants_to_move || self.at.distance(self.stuck_origin) > distance {
            self.stuck_origin = self.at;
            self.stuck_time = 0.0;
            return false;
        }
        self.stuck_time += delta;
        if self.stuck_time < seconds {
            return false;
        }
        self.stuck_time = 0.0;
        true
    }
}

impl Office {
    /// Opens the door ahead and waits for it. Closed again meanwhile, it is opened again.
    pub fn is_door_ahead(&mut self, waiting: &mut Option<usize>, at: Vec3, direction: Vec3, reach: f32) -> bool {
        if let Some(i) = *waiting {
            let clear = self.doors[i].is_open && self.doors[i].angle == self.doors[i].spot.open_degrees;
            if !clear {
                if !self.doors[i].is_open {
                    self.open_by_itself(i)
                }
                return true;
            }
            *waiting = None;
        }
        let from = at.add(Vec3::Y);
        let to = from.add(direction.scale(reach));
        for i in 0..self.doors.len() {
            let leaf = self.solids[self.doors[i].solid];
            if leaf.layer != 0 && leaf.hit(from, to).is_some() {
                self.open_by_itself(i);
                *waiting = Some(i);
                return true;
            }
        }
        false
    }

    /// One step of walking in a direction; returns the direction left after the doors.
    pub fn walk(&mut self, w: &mut Walker, delta: f32, wanted: Vec3, speed: f32, acceleration: f32, door_reach: f32) -> Vec3 {
        let mut direction = wanted;
        if direction != Vec3::ZERO && self.is_door_ahead(&mut w.door, w.at, direction, door_reach) {
            direction = Vec3::ZERO;
        }
        w.velocity = move_toward_flat(w.velocity, direction.scale(speed), acceleration * delta);
        w.at = slide(&self.solids, w.at, w.velocity.scale(delta), 0.24, 1.7, BLOCKS_WALKER);
        direction
    }
}

// --- The rescued coworker
pub struct Companion {
    pub brain: CompanionBrain,
    /// On the floor, freed from the loop.
    pub active: bool,
    pub body: Walker,
    pub pose: BodyPose,
    /// The desk he goes under, among the covers of the plan.
    pub cover: Option<usize>,
    pub cover_approach: Vec3,
    /// 0..1, how far under it.
    pub tuck: f32,
    pub tuck_from: Vec3,
    pub warn_left: f32,
    pub chat_left: f32,
}

impl Default for Companion {
    fn default() -> Companion {
        Companion {
            brain: CompanionBrain::default(),
            active: false,
            body: Walker::default(),
            pose: BodyPose::default(),
            cover: None,
            cover_approach: Vec3::ZERO,
            tuck: 0.0,
            tuck_from: Vec3::ZERO,
            warn_left: 0.0,
            chat_left: 0.0,
        }
    }
}

impl Office {
    /// Leaves his chair, stands up at the point and waits there for the player to come.
    pub fn release_companion(&mut self, at: Vec3) {
        self.free_coworker(Who::Deploy);
        self.companion = Companion {
            active: true,
            body: Walker { at, stuck_origin: at, ..Default::default() },
            chat_left: CompanionTuning::default().chat_interval,
            ..Default::default()
        };
        self.companion.pose.snap(&self.companion.body)
    }

    pub fn is_companion_low(&self) -> bool {
        self.companion.brain.is_low(self.player.crouching)
    }
}

impl Companion {
    #[cfg(test)]
    pub fn is_under_desk(&self) -> bool {
        self.tuck >= 1.0
    }

    pub fn is_near(&self, point: Vec3, distance: f32) -> bool {
        self.active && self.brain.state != Company::Idle && flat_distance(self.body.at, point) <= distance
    }
}

impl Office {
    pub fn companion_eye(&self) -> Vec3 {
        let t = self.companion.brain.tuning;
        self.companion.body.at.add(v3(0.0, if self.is_companion_low() { t.low_eyes } else { t.stand_eyes }, 0.0))
    }

    /// Called at Daniel's footsteps.
    pub fn warn_player(&mut self, at: Vec3) {
        if !self.companion.active || self.companion.brain.state == Company::Idle || self.companion.warn_left > 0.0 {
            return;
        }
        let t = self.companion.brain.tuning;
        if at.distance(self.companion.body.at) > t.warn_distance {
            return;
        }
        self.companion.warn_left = t.warn_interval;
        self.companion_says(&[V_BRIAN_WARN, V_BRIAN_WARN + 1], false)
    }

    /// The subtitle normally needs the player nearby; from afar, it shows anyway.
    pub fn companion_says(&mut self, lines: &[usize], from_afar: bool) {
        let t = self.companion.brain.tuning;
        let line = lines[self.rng.below(lines.len())];
        self.companion.chat_left = self.companion.chat_left.max(t.chat_interval * 0.5);
        let near = flat_distance(self.companion.body.at, self.player.at) <= t.subtitle_distance;
        self.cues.push(Cue::Speech { who: Who::Deploy, line, subtitle: from_afar || near })
    }

    pub fn tick_companion(&mut self, delta: f32) {
        if !self.companion.active {
            return;
        }
        let mut c = std::mem::take(&mut self.companion);
        let t = c.brain.tuning;
        let before = c.body.at;
        let senses = CompanionSenses {
            player_position: self.player.at,
            player_distance: flat_distance(self.player.at, c.body.at),
            player_running: self.player.running,
            player_crouching: self.player.crouching,
            player_hidden: self.player.spot.is_some(),
            cover_approach: c.cover_approach,
            arrived: c.body.path_target == Some(c.brain.target) && c.body.path.is_empty(),
        };
        let was = c.brain.state;
        let changed = c.brain.tick(senses);
        if c.brain.state == Company::Hide && c.brain.under_cover {
            self.slide_under(&mut c, delta, 1.0)
        } else if c.tuck > 0.0 {
            self.slide_under(&mut c, delta, 0.0)
        } else {
            self.walk_companion(&mut c, delta, senses.player_distance)
        }
        let walked = flat_distance(before, c.body.at);
        c.pose.advance(delta, &c.body, walked > 0.2 * delta, c.brain.is_low(self.player.crouching), c.tuck, t.pose_fps);
        c.warn_left -= delta;
        c.chat_left -= delta;
        self.companion = c;
        if changed {
            self.follow_companion(was)
        }
        self.companion_steps(walked);
        if self.companion.chat_left <= 0.0 && self.companion.brain.state == Company::Follow && !self.is_companion_low() {
            self.companion.chat_left = t.chat_interval;
            self.companion_says(&[V_BRIAN_CHAT, V_BRIAN_CHAT + 1, V_BRIAN_CHAT + 2], false)
        }
    }

    pub fn follow_companion(&mut self, was: Company) {
        match self.companion.brain.state {
            Company::Follow => {
                if was != Company::Idle {
                    return;
                }
                if self.mission.join() {
                    self.notice(&format!("{} está com você. Saiam juntos.", names().coworkers[3]))
                }
                self.companion_says(&[V_BRIAN_JOIN], false)
            }
            // He only stops when farther than the subtitles reach.
            Company::Wait => self.companion_says(&[V_BRIAN_WAIT], true),
            Company::Hide => self.companion_says(&[V_BRIAN_HIDE, V_BRIAN_HIDE + 1], false),
            Company::Idle => {}
        }
    }

    pub fn walk_companion(&mut self, c: &mut Companion, delta: f32, player_distance: f32) {
        let t = c.brain.tuning;
        let following = c.brain.state == Company::Follow;
        let target = c.brain.target;
        // While following, the target moves every step: a new path only when it matters.
        let fresh = match c.body.path_target {
            None => false,
            Some(old) => old == target || (following && old.distance(target) <= 0.4),
        };
        if !fresh && c.brain.state != Company::Idle {
            c.body.head_for(&self.grid, target)
        }
        let mut speed = c.brain.speed();
        let mut direction = Vec3::ZERO;
        if speed > 0.0 {
            direction = c.body.direction();
        } else if following && player_distance < t.personal_space {
            let away = c.body.at.sub(self.player.at);
            direction = v3(away.x, 0.0, away.z).normalize_or_zero();
            speed = t.crouch_speed;
        }
        direction = self.walk(&mut c.body, delta, direction, speed, t.acceleration, t.door_reach);
        let facing = if direction == Vec3::ZERO { self.player.at.sub(c.body.at) } else { direction };
        c.body.turn_to(facing, 1.0 - (-t.turn_speed * delta).exp());
        if c.body.is_stuck(delta, direction != Vec3::ZERO, t.stuck_seconds, t.stuck_distance) {
            c.body.path_target = None;
        }
    }

    /// In and out from under the desk, which is solid: the only moment he ignores collisions.
    pub fn slide_under(&self, c: &mut Companion, delta: f32, wanted: f32) {
        let t = c.brain.tuning;
        c.body.velocity = Vec3::ZERO;
        // No desk nearby: crouches right there.
        let Some(i) = c.cover else {
            return;
        };
        if c.tuck == 0.0 {
            c.tuck_from = c.body.at;
        }
        c.tuck = move_toward(c.tuck, wanted, delta / t.tuck_seconds);
        c.body.at = c.tuck_from.lerp(self.covers[i].at, c.tuck);
        c.body.yaw += angle_difference(c.body.yaw, radians(self.covers[i].yaw)) * (1.0 - (-t.turn_speed * delta).exp());
    }

    /// The nearest desk, but not the one the player is using.
    pub fn pick_cover(&mut self) {
        if !self.companion.active {
            return;
        }
        let at = self.companion.body.at;
        let mut best = self.companion.brain.tuning.cover_reach;
        let mut chosen: Option<usize> = None;
        for i in 0..self.covers.len() {
            let gap = flat_distance(at, self.covers[i].at);
            if gap < best && self.covers[i].at.distance(self.player.at) > 1.3 {
                best = gap;
                chosen = Some(i);
            }
        }
        self.companion.cover = chosen;
        self.companion.cover_approach = if let Some(i) = chosen { self.cover_approach(i) } else { at };
    }

    /// Where to stand before getting under a desk.
    pub fn cover_approach(&self, i: usize) -> Vec3 {
        self.grid.nearest_point(self.covers[i].at.add(turn_y(v3(-1.0, 0.0, 0.0), radians(self.covers[i].yaw))))
    }

    pub fn companion_steps(&mut self, distance: f32) {
        let t = self.companion.brain.tuning;
        let running = self.companion.brain.gait == Gait::Run;
        let length = if running { t.run_step_distance } else { t.step_distance };
        self.companion.body.stride += distance / length;
        self.companion.body.step_left -= distance;
        if self.companion.body.step_left > 0.0 {
            return;
        }
        self.companion.body.step_left = length;
        let radius = self.companion.brain.noise_radius();
        let db: f32 = if radius <= 0.0 {
            -24.0
        } else if running {
            -8.0
        } else {
            -14.0
        };
        let at = self.companion.body.at;
        let pitch = self.rng.range_f32(1.08, 1.22);
        self.cues.push(Cue::Sound { id: S_STEP_CREW + self.rng.below(3), at: Some(at), db, pitch });
        self.make_noise(at, radius)
    }
}

// --- Whoever was saved after him
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Leaving {
    Away,
    Walking,
    Waiting,
    /// On the way down the stairs.
    Outside,
}

pub struct Evacuee {
    pub who: Who,
    pub state: Leaving,
    pub body: Walker,
    pub pose: BodyPose,
    pub greeted: bool,
}

impl Office {
    /// Gets up beside the chair and starts walking to the exit.
    pub fn release_evacuee(&mut self, who: Who) {
        self.free_coworker(who);
        let i = who.index();
        let at = self.grid.nearest_point(coworker_stand(who).at);
        self.evacuees[i] = Evacuee {
            who,
            state: Leaving::Walking,
            body: Walker { at, stuck_origin: at, ..Default::default() },
            pose: BodyPose::default(),
            greeted: false,
        };
        self.evacuees[i].body.head_for(&self.grid, WAITING[i].at);
        let e = &mut self.evacuees[i];
        e.pose.snap(&e.body);
        // In the middle of the fight the door stays open, and there is nothing to wait for. If the
        // rescue locks it, `call_back` sends him to wait.
        if self.exit.lock == Lock::Open {
            let e = &mut self.evacuees[i];
            e.state = Leaving::Outside;
            e.body.head_out(&self.grid)
        }
        self.evacuee_says(who, V_THANKS + i, true)
    }

    /// Already there, for the pictures.
    pub fn put_evacuee(&mut self, who: Who) {
        self.free_coworker(who);
        let stand = WAITING[who.index()];
        let mut e = Evacuee {
            who,
            state: Leaving::Waiting,
            body: Walker { at: stand.at, yaw: radians(stand.yaw), ..Default::default() },
            pose: BodyPose::default(),
            greeted: false,
        };
        e.pose.snap(&e.body);
        e.pose.low = true;
        self.evacuees[who.index()] = e;
    }

    /// The door is open: whoever is on the floor goes.
    pub fn evacuate(&mut self) {
        for e in &mut self.evacuees {
            if e.state == Leaving::Away {
                continue;
            }
            e.state = Leaving::Outside;
            e.body.head_out(&self.grid)
        }
    }
}

impl Walker {
    /// To the door and then down the stairs, right behind it.
    pub fn head_out(&mut self, grid: &NavGrid) {
        self.path = vec![STAIRS_AT];
        if self.at.z > EXIT_AT.z {
            self.path.extend(grid.path(self.at, EXIT_AT.add(v3(0.0, 0.0, 0.4))))
        }
    }
}

impl Office {
    /// The door closed again: whoever had not reached it waits for the next time.
    pub fn call_back(&mut self) {
        for i in 0..self.evacuees.len() {
            if self.evacuees[i].state == Leaving::Outside && self.evacuees[i].body.at.z > EXIT_AT.z {
                self.evacuees[i].state = Leaving::Walking;
                self.evacuees[i].body.head_for(&self.grid, WAITING[i].at)
            }
        }
    }

    pub fn evacuee_says(&mut self, who: Who, line: usize, from_afar: bool) {
        let near = flat_distance(self.evacuees[who.index()].body.at, self.player.at) <= ColleagueTuning::default().greet_distance;
        self.cues.push(Cue::Speech { who, line, subtitle: from_afar || near })
    }

    pub fn tick_evacuees(&mut self, delta: f32) {
        let t = ColleagueTuning::default();
        for i in 0..self.evacuees.len() {
            if self.evacuees[i].state == Leaving::Away {
                continue;
            }
            let who = self.evacuees[i].who;
            let before = self.evacuees[i].body.at;
            let rate = 1.0 - (-t.turn_speed * delta).exp();
            if self.evacuees[i].state == Leaving::Waiting {
                let wanted = radians(WAITING[i].yaw);
                self.evacuees[i].body.yaw += angle_difference(self.evacuees[i].body.yaw, wanted) * rate;
                if !self.evacuees[i].greeted && flat_distance(before, self.player.at) <= t.greet_distance {
                    self.evacuees[i].greeted = true;
                    self.evacuee_says(who, V_GREETING + i, false)
                }
            } else {
                let mut w = std::mem::take(&mut self.evacuees[i].body);
                let wanted = w.direction();
                if wanted == Vec3::ZERO {
                    w.velocity = Vec3::ZERO;
                    if self.evacuees[i].state == Leaving::Walking {
                        self.evacuees[i].state = Leaving::Waiting;
                    }
                } else {
                    let direction = self.walk(&mut w, delta, wanted, t.walk_speed, t.acceleration, t.door_reach);
                    w.turn_to(direction, rate);
                    if w.is_stuck(delta, direction != Vec3::ZERO, t.stuck_seconds, t.stuck_distance) {
                        if self.evacuees[i].state == Leaving::Outside {
                            w.head_out(&self.grid)
                        } else {
                            w.head_for(&self.grid, WAITING[i].at)
                        }
                    }
                }
                self.evacuees[i].body = w;
            }
            let walked = flat_distance(before, self.evacuees[i].body.at);
            self.evacuees[i].body.stride += walked / t.step_distance;
            self.evacuees[i].body.step_left -= walked;
            if self.evacuees[i].body.step_left <= 0.0 && walked > 0.0 {
                self.evacuees[i].body.step_left = t.step_distance;
                let at = self.evacuees[i].body.at;
                self.cues.push(Cue::Sound { id: S_STEP_CREW + self.rng.below(3), at: Some(at), db: -14.0, pitch: 1.0 })
            }
            let mut e = std::mem::replace(
                &mut self.evacuees[i],
                Evacuee { who, state: Leaving::Away, body: Walker::default(), pose: BodyPose::default(), greeted: false },
            );
            e.pose.advance(delta, &e.body, walked > 0.2 * delta, e.state == Leaving::Waiting, 0.0, t.pose_fps);
            self.evacuees[i] = e;
        }
    }
}
