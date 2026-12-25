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
    /// Behind the player, and told to wait: only the first one found.
    Following,
    Waiting,
    /// To the stairs.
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
    /// Until the partner looks for the way again.
    pub rethink: f32,
}

impl Evacuee {
    pub fn new(who: Who) -> Evacuee {
        Evacuee { who, state: Leaving::Stuck, body: Walker::default(), pose: BodyPose::default(), greeted: false, rethink: 0.0 }
    }

    /// In the doorway of the exit, or about to be.
    pub fn is_at_exit(&self) -> bool {
        self.state == Leaving::Walking && flat_distance(self.body.at, EXIT_AT) < 1.7
    }
}

/// How far behind the player the partner stops, and from where on he hurries.
const PARTNER_GAP: f32 = 1.9;
const PARTNER_HURRY: f32 = 5.0;

impl Office {
    /// Beside the chair, on their feet.
    fn stand_up(&mut self, who: Who, state: Leaving) {
        self.free_coworker(who);
        let at = self.grid.nearest_point(coworker_stand(who).at);
        let mut e = Evacuee { state, body: Walker { at, stuck_origin: at, ..Default::default() }, ..Evacuee::new(who) };
        e.body.yaw = yaw_of(self.player.at.sub(at));
        e.pose.snap(&e.body);
        self.evacuees[who.index()] = e;
    }

    /// Walks out of the building, without waiting for anybody.
    pub fn release_evacuee(&mut self, who: Who) {
        if self.evacuees[who.index()].state == Leaving::Stuck {
            self.stand_up(who, Leaving::Walking)
        }
        self.evacuees[who.index()].state = Leaving::Walking;
        self.evacuees[who.index()].body.head_out(&self.grid);
        if who == Who::Deploy {
            self.chat(Speaker::Crew(who), PARTNER_LEAVES, 0)
        } else {
            self.chat_any(Speaker::Crew(who), who.pool(FREED))
        }
        // The goodbye comes after the conversation, however long that is.
        if self.speech.meeting.is_none_or(|(with, _)| with == who) {
            self.speech.keep_last()
        }
    }

    // --- The partner
    pub fn is_partner_along(&self) -> bool {
        matches!(self.evacuees[Who::Deploy.index()].state, Leaving::Following | Leaving::Waiting)
    }

    pub fn partner_gets_up(&mut self) {
        if self.evacuees[Who::Deploy.index()].state == Leaving::Stuck {
            self.stand_up(Who::Deploy, Leaving::Following);
            self.tell_about_partner()
        }
    }

    /// Waits there, or comes along again.
    pub fn order_partner(&mut self) {
        let e = &mut self.evacuees[Who::Deploy.index()];
        e.body.path.clear();
        if e.state == Leaving::Following {
            e.state = Leaving::Waiting;
            self.chat_any(Speaker::Crew(Who::Deploy), PARTNER_WAITS)
        } else {
            e.state = Leaving::Following;
            self.chat_any(Speaker::Crew(Who::Deploy), PARTNER_FOLLOWS)
        }
    }

    /// Where the partner goes now, and how fast: he runs only when the player gets far.
    fn follow_player(&mut self, e: &mut Evacuee, delta: f32) -> (Vec3, f32) {
        let t = ColleagueTuning::default();
        let gap = flat_distance(e.body.at, self.player.at);
        // Crouching beside the hiding place, he does not try to get in.
        if e.state == Leaving::Waiting || gap < PARTNER_GAP || (self.player.spot.is_some() && gap < 4.0) {
            e.body.path.clear();
            return (Vec3::ZERO, t.walk_speed);
        }
        e.rethink -= delta;
        if e.rethink <= 0.0 {
            e.rethink = 0.4;
            e.body.path = if self.grid.is_straight(e.body.at, self.player.at) {
                vec![self.player.at]
            } else {
                self.grid.path(e.body.at, self.player.at)
            };
        }
        (e.body.direction(), if gap > PARTNER_HURRY { t.walk_speed * 1.75 } else { t.walk_speed })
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
    pub fn tick_evacuees(&mut self, delta: f32) {
        let t = ColleagueTuning::default();
        for i in 0..self.evacuees.len() {
            if matches!(self.evacuees[i].state, Leaving::Stuck | Leaving::Gone) {
                continue;
            }
            let who = self.evacuees[i].who;
            let mut e = std::mem::replace(&mut self.evacuees[i], Evacuee::new(who));
            let before = e.body.at;
            let leaves = e.state == Leaving::Walking;
            // Nobody leaves in the middle of a conversation.
            let talks = self.speech.meeting.is_some_and(|(with, _)| with == who);
            let (wanted, speed) = if talks {
                (Vec3::ZERO, t.walk_speed)
            } else if leaves {
                (e.body.direction(), t.walk_speed)
            } else {
                self.follow_player(&mut e, delta)
            };
            if leaves && !talks && wanted == Vec3::ZERO {
                e.state = Leaving::Gone;
            }
            let direction = self.walk(&mut e.body, delta, wanted, speed, t.acceleration, t.door_reach);
            let facing = if direction == Vec3::ZERO && (talks || !leaves) { self.player.at.sub(e.body.at) } else { direction };
            e.body.turn_to(facing, 1.0 - (-t.turn_speed * delta).exp());
            if e.body.is_stuck(delta, direction != Vec3::ZERO, t.stuck_seconds, t.stuck_distance) {
                if leaves { e.body.head_out(&self.grid) } else { e.rethink = 0.0 }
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
            let passes = leaves && e.body.stride > 8.0 && flat_distance(e.body.at, self.player.at) <= t.greet_distance;
            let greets = passes && !e.greeted;
            e.greeted |= passes;
            self.evacuees[i] = e;
            if greets && self.speech.is_quiet() {
                if who == Who::Deploy {
                    self.chat(Speaker::Crew(who), PARTNER_LEAVES, 1)
                } else {
                    self.chat_any(Speaker::Crew(who), who.pool(FREED))
                }
            }
        }
    }
}
