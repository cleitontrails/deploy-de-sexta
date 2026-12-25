//! The colleagues on their feet: whoever is saved walks out of the building.

use crate::prelude::*;

/// A body that finds its way and opens doors. Nobody collides with it.
pub struct Walker {
    pub at: Vec3,
    /// Radians.
    pub yaw: f32,
    pub velocity: Vec3,
    /// The next corner is the last one.
    pub path: Vec<Vec3>,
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
    pub glide_clock: f32,
    pub pose_clock: f32,
}

impl Default for BodyPose {
    fn default() -> BodyPose {
        BodyPose { at: Vec3::ZERO, yaw: 0.0, stride: 0.0, moving: false, glide_clock: 0.0, pose_clock: 0.0 }
    }
}

impl BodyPose {
    pub fn snap(&mut self, w: &Walker) {
        self.at = w.at;
        self.yaw = w.yaw;
    }

    pub fn advance(&mut self, delta: f32, w: &Walker, moving: bool, pose_fps: f32) {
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
        }
    }
}

impl Walker {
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

// --- Whoever was saved
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Leaving {
    /// Still at the desk.
    Stuck,
    Walking,
    /// Out of the building.
    Gone,
}

pub struct Evacuee {
    pub who: Who,
    pub state: Leaving,
    pub body: Walker,
    pub pose: BodyPose,
    pub greeted: bool,
}

impl Evacuee {
    pub fn new(who: Who) -> Evacuee {
        Evacuee { who, state: Leaving::Stuck, body: Walker::default(), pose: BodyPose::default(), greeted: false }
    }

    /// In the doorway of the exit, or about to be.
    pub fn is_at_exit(&self) -> bool {
        self.state == Leaving::Walking && flat_distance(self.body.at, EXIT_AT) < 1.7
    }
}

impl Office {
    /// Gets up beside the chair and walks out of the building, without waiting for anybody.
    pub fn release_evacuee(&mut self, who: Who) {
        self.free_coworker(who);
        let at = self.grid.nearest_point(coworker_stand(who).at);
        let mut e =
            Evacuee { state: Leaving::Walking, body: Walker { at, stuck_origin: at, ..Default::default() }, ..Evacuee::new(who) };
        e.body.head_out(&self.grid);
        e.pose.snap(&e.body);
        self.evacuees[who.index()] = e;
        self.evacuee_says(who, V_THANKS + who.index(), true)
    }
}

impl Walker {
    /// To the door and then down the stairs, right behind it.
    pub fn head_out(&mut self, grid: &NavGrid) {
        self.path = vec![STAIRS_AT];
        if !STAIRS.holds(self.at) {
            self.path.extend(grid.path(self.at, EXIT.point(v3(0.0, 0.0, 0.4))))
        }
    }
}

impl Office {
    pub fn evacuee_says(&mut self, who: Who, line: usize, from_afar: bool) {
        let near = flat_distance(self.evacuees[who.index()].body.at, self.player.at) <= ColleagueTuning::default().greet_distance;
        self.cues.push(Cue::Speech { who, line, subtitle: from_afar || near })
    }

    pub fn tick_evacuees(&mut self, delta: f32) {
        let t = ColleagueTuning::default();
        for i in 0..self.evacuees.len() {
            if self.evacuees[i].state != Leaving::Walking {
                continue;
            }
            let who = self.evacuees[i].who;
            let mut e = std::mem::replace(&mut self.evacuees[i], Evacuee::new(who));
            let before = e.body.at;
            let wanted = e.body.direction();
            if wanted == Vec3::ZERO {
                e.state = Leaving::Gone;
            }
            let direction = self.walk(&mut e.body, delta, wanted, t.walk_speed, t.acceleration, t.door_reach);
            e.body.turn_to(direction, 1.0 - (-t.turn_speed * delta).exp());
            if e.body.is_stuck(delta, direction != Vec3::ZERO, t.stuck_seconds, t.stuck_distance) {
                e.body.head_out(&self.grid)
            }
            let walked = flat_distance(before, e.body.at);
            e.body.stride += walked / t.step_distance;
            e.body.step_left -= walked;
            if e.body.step_left <= 0.0 && walked > 0.0 {
                e.body.step_left = t.step_distance;
                self.cues.push(Cue::Sound { id: S_STEP_CREW + self.rng.below(3), at: Some(e.body.at), db: -14.0, pitch: 1.0 })
            }
            e.pose.advance(delta, &e.body, walked > 0.2 * delta, t.pose_fps);
            // Once on the way, a word to whoever they pass by.
            let passes = e.body.stride > 8.0 && flat_distance(e.body.at, self.player.at) <= t.greet_distance;
            let greets = passes && !e.greeted;
            e.greeted |= passes;
            self.evacuees[i] = e;
            if greets {
                self.evacuee_says(who, V_GREETING + i, false)
            }
        }
    }
}
