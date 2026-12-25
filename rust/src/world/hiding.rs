//! Getting into a locker or under a desk, and out of it. The camera goes with the body, and whoever
//! sees it happen knows where to look.

use crate::prelude::*;

pub const HIDE_SECONDS: f32 = 1.2;
pub const LEAVE_SECONDS: f32 = 0.8;

/// On the way in or out of a hiding place.
#[derive(Clone, Copy)]
pub struct Passage {
    pub place: usize,
    pub is_entering: bool,
    /// 0..1.
    pub done: f32,
    from: Vec3,
    from_yaw: f32,
    from_pitch: f32,
    /// Where the feet were.
    feet: Vec3,
}

/// Slow, fast and slow again.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Passage {
    /// The last part of the way in is already behind the door or under the top.
    pub fn is_covered(&self) -> bool {
        self.is_entering && self.done > 0.6
    }

    /// The eyes on the way in: to the front of it, and then backwards into the dark.
    fn way_in(&self, place: &HidingPlace, tall: f32) -> Vec3 {
        // Ducks before going under the top of the desk.
        let high = if place.low { place.view.y + 0.12 } else { tall };
        let front = place.entrance.add(v3(0.0, high, 0.0));
        self.from.lerp(front, ease(self.done / 0.55)).lerp(place.view, ease((self.done - 0.4) / 0.6))
    }

    /// Out from under it first, and only then up.
    fn way_out(&self, place: &HidingPlace, to: Vec3) -> Vec3 {
        let flat = self.from.lerp(to, ease(self.done / 0.8));
        let rise = if place.low { ease((self.done - 0.35) / 0.65) } else { ease(self.done) };
        v3(flat.x, self.from.y + (to.y - self.from.y) * rise, flat.z)
    }
}

impl Office {
    /// The eyes while getting in or out.
    pub fn eye_on_the_way(&self, p: &Passage) -> Vec3 {
        let place = &self.hideouts[p.place].place;
        let tuning = self.player.tuning;
        if p.is_entering {
            p.way_in(place, tuning.stand_height - tuning.eye_offset)
        } else {
            p.way_out(place, self.player.at.add(v3(0.0, self.player.height - tuning.eye_offset, 0.0)))
        }
    }

    fn passage(&self, place: usize, is_entering: bool) -> Passage {
        let p = &self.player;
        Passage { place, is_entering, done: 0.0, from: self.eye(), from_yaw: p.yaw, from_pitch: p.pitch, feet: p.at }
    }

    /// What the key does: the whole movement.
    pub fn start_hiding(&mut self, i: usize) {
        let place = self.hideouts[i].place;
        if place.open {
            self.notice(&format!("Mesa aberta: se {} passar bem na frente, ele vê você.", names().manager))
        }
        self.player.passage = Some(self.passage(i, true));
        self.put_phone_away();
        self.player.velocity = Vec3::ZERO;
        self.player.running = false;
        // Whoever came crouched gets in crouched.
        self.player.crouching |= place.low;
        self.sound(if place.low { S_STEP_PLAYER } else { S_LOCKER }, place.view, -3.0);
        if !place.low {
            self.hideouts[i].open_left = HIDE_SECONDS * 0.55;
        }
        self.make_noise(place.entrance, self.player.tuning.hide_noise);
        if self.daniel.active {
            self.daniel.brain.player_hid(place.entrance)
        }
    }

    /// Already inside.
    fn settle_in(&mut self, i: usize) {
        let place = self.hideouts[i].place;
        self.player.passage = None;
        self.player.battery.turn_off();
        self.player.spot = Some(i);
        self.player.at = v3(place.view.x, 0.0, place.view.z);
        self.player.yaw = radians(place.yaw + 180.0);
        self.player.pitch = 0.0;
        self.player.crouching = false;
    }

    /// In at once, for what does not depend on the movement.
    pub fn enter_hiding(&mut self, i: usize) {
        self.start_hiding(i);
        self.hideouts[i].open_left = 0.0;
        self.settle_in(i)
    }

    pub fn start_leaving(&mut self, quietly: bool) {
        let Some(i) = self.player.spot else {
            return;
        };
        let way = self.passage(i, false);
        self.leave_hiding(quietly);
        self.player.passage = Some(way);
        let place = self.hideouts[i].place;
        if place.low {
            self.player.height = self.player.tuning.crouch_height;
        } else {
            self.hideouts[i].open_left = 0.55;
        }
    }

    /// Out at once. In a hurry it makes noise; crouching, it does not.
    pub fn leave_hiding(&mut self, quietly: bool) {
        let Some(i) = self.player.spot else {
            return;
        };
        let place = self.hideouts[i].place;
        self.player.spot = None;
        self.player.at = place.entrance;
        self.sound(if place.low { S_STEP_PLAYER } else { S_LOCKER }, place.view, -3.0);
        if !quietly {
            self.make_noise(place.entrance, self.player.tuning.leave_noise)
        }
        if self.daniel.active {
            self.daniel.brain.player_left_hiding()
        }
    }

    /// One step of the movement. Nothing else is done with the body meanwhile.
    pub fn tick_passage(&mut self, delta: f32) {
        let Some(mut p) = self.player.passage else {
            return;
        };
        let place = self.hideouts[p.place].place;
        p.done = (p.done + delta / if p.is_entering { HIDE_SECONDS } else { LEAVE_SECONDS }).min(1.0);
        self.player.bob *= 0.9;
        if p.is_entering {
            // It shows the way in, and then would only give the player away.
            if p.done >= 0.6 && self.player.battery.is_on {
                self.player.battery.turn_off();
                self.sting(S_FLASHLIGHT, -8.0)
            }
            // He saw it, from wherever he is.
            if self.daniel.active && self.daniel.sees_player {
                self.daniel.brain.saw_player_hide(place.entrance)
            }
            self.player.at = p.feet.lerp(place.entrance, ease(p.done / 0.5));
            let inward = radians(place.yaw);
            let facing = p.from_yaw + angle_difference(p.from_yaw, inward) * ease(p.done / 0.4);
            self.player.yaw = facing + PI * ease((p.done - 0.35) / 0.6);
            let duck = if place.low { 0.5 } else { 0.14 };
            self.player.pitch = p.from_pitch * (1.0 - ease(p.done / 0.4)) - duck * (p.done * PI).sin();
        }
        self.player.passage = Some(p);
        if p.done >= 1.0 {
            self.player.passage = None;
            if p.is_entering {
                self.settle_in(p.place)
            }
        }
    }
}
