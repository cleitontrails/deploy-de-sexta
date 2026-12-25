//! A robot that plays the whole night, cautious or careless, with the same hearing and the same
//! habits as `tests/support/mission_bot.gd` and `rescue_bot.gd`. It only uses what a player has:
//! the controls and what is seen and heard.

use crate::prelude::*;

pub const HEARING: f32 = 15.0;

/// Coming closer than this, it is time to hide.
pub const EARLY: f32 = 11.0;

pub struct Robot {
    pub careless: bool,
    pub use_helps: bool,
    pub order: Vec<Who>,
    /// Keys kept down.
    pub keys: Controls,
    /// From where it was, with the corners in order.
    pub way: Vec<Vec3>,
    pub cursor: usize,
    pub door_rest: usize,
    pub was_chased: bool,
    pub unseen: f32,
    pub saved_before: usize,
    pub hides: usize,
    pub chases: usize,
    /// The longest time without any sign of Daniel, once he is on the floor.
    pub quietest: f32,
    /// How good it is with the gun.
    pub hands: Fighter,
    pub seed: usize,
}

impl Default for Robot {
    fn default() -> Robot {
        Robot {
            careless: false,
            use_helps: true,
            order: vec![Who::Expenses, Who::Meeting, Who::Contract],
            keys: Controls::default(),
            way: Vec::new(),
            cursor: 0,
            door_rest: 0,
            was_chased: false,
            unseen: 0.0,
            saved_before: 0,
            hides: 0,
            chases: 0,
            quietest: 0.0,
            hands: Fighter::Moves,
            seed: 1,
        }
    }
}

/// One of the six orders, chosen by the seed.
pub fn order_for(seed: usize) -> Vec<Who> {
    let first = seed % 3;
    let mut left: Vec<Who> = Vec::new();
    for i in 0..3 {
        if i != first {
            left.push(OTHERS[i])
        }
    }
    let second = seed / 3 % 2;
    vec![OTHERS[first], left[second], left[1 - second]]
}

impl Robot {
    /// Plays until the end, a capture or the time limit.
    pub fn play(&mut self, o: &mut Office, seconds: f32) {
        let limit = o.elapsed + seconds;
        self.saved_before = o.colleagues.roster.count();
        while o.running && o.elapsed < limit {
            let before = o.elapsed;
            self.pursue(o);
            // Without helps: whatever is left behind is thrown away.
            if !self.use_helps && o.colleagues.roster.count() != self.saved_before {
                self.saved_before = o.colleagues.roster.count();
                for who in OTHERS {
                    o.colleagues.roster.use_help(who);
                }
                o.player.spare_light = 0.0;
            }
            // Only when nothing was done: a step with every key up would make it stand while it flees.
            if o.elapsed == before {
                self.step(o)
            }
        }
        self.release()
    }

    pub fn step(&mut self, o: &mut Office) {
        o.tick(STEP_SECONDS, self.keys);
        self.keys = Controls { turn: 0.0, tilt: 0.0, use_pressed: false, light_pressed: false, ..self.keys };
        if o.daniel.active {
            self.quietest = self.quietest.max(o.director.quiet_time);
        }
    }
}

pub const STEP_SECONDS: f32 = 0.016666668;

impl Robot {
    pub fn release(&mut self) {
        self.keys = Controls::default();
    }

    pub fn wait(&mut self, o: &mut Office, seconds: f32) {
        for _ in 0..((seconds * 60.0) as usize) {
            if !o.running {
                return;
            }
            self.step(o)
        }
    }

    pub fn look(&mut self, o: &Office, point: Vec3) {
        let look = Bot::look_at(o, point);
        self.keys.turn = look.turn;
        self.keys.tilt = look.tilt;
    }

    /// Looks at the point and presses the key once.
    pub fn use_it(&mut self, o: &mut Office, point: Vec3) {
        self.look(o, point);
        self.step(o);
        if o.is_groping() {
            self.light(o, true)
        }
        self.look(o, point);
        self.step(o);
        self.keys.use_pressed = true;
        self.step(o);
        self.step(o);
        self.finish_passage(o)
    }

    /// In or out of a hiding place, there is nothing else to do.
    fn finish_passage(&mut self, o: &mut Office) {
        while o.running && o.player.passage.is_some() {
            self.step(o)
        }
    }

    // --- What to do
    pub fn pursue(&mut self, o: &mut Office) {
        match o.mission.step() {
            Goal::Find => {
                if self.travel(o, loop_aisle(), 0.5) {
                    self.use_it(o, Errand::Shake.aim(o))
                }
            }
            Goal::Rollback => self.roll_back(o),
            Goal::Rescue => self.rescue(o),
            Goal::Fight => self.fight(o),
            Goal::Badge => {
                if self.travel(o, Errand::Badge.stand(o), 0.35) {
                    self.use_it(o, Errand::Badge.aim(o))
                }
            }
            Goal::Exit => self.leave(o),
            Goal::Done => {}
        }
    }

    pub fn rescue(&mut self, o: &mut Office) {
        let next = self.order.iter().find(|who| !o.colleagues.roster.is_saved(**who));
        match next {
            Some(Who::Expenses) => self.rescue_expenses(o),
            Some(Who::Meeting) => self.end_meeting(o),
            Some(Who::Contract) => {
                if self.travel(o, Errand::Renew.stand(o), 0.35) {
                    self.hold_until(o, Errand::Renew)
                }
            }
            Some(Who::Deploy) | None => {}
        }
    }

    /// Gets to the gun, calling him away from the door first, and shoots until somebody falls.
    pub fn fight(&mut self, o: &mut Office) {
        if o.is_gun_offered() {
            if self.use_helps && o.is_exit_guarded() && o.colleagues.roster.help(Who::Meeting) == Help::Ready {
                self.call_for_distraction(o);
                return;
            }
            if self.travel(o, Errand::Gun.stand(o), 0.4) {
                self.use_it(o, Errand::Gun.aim(o))
            }
            return;
        }
        self.release();
        let mut hands = Gunslinger::new(self.hands, self.seed);
        while o.running && o.showdown.is_on() {
            let c = hands.controls(o);
            o.tick(STEP_SECONDS, c)
        }
    }

    pub fn roll_back(&mut self, o: &mut Office) {
        if !self.travel(o, Errand::Rollback.stand(o), 0.35) {
            return;
        }
        self.look(o, Errand::Rollback.aim(o));
        self.step(o);
        if !o.login.unlocked && !self.type_password(o) {
            return;
        }
        self.look(o, Errand::Rollback.aim(o));
        self.step(o);
        self.keys.use_pressed = true;
        self.keys.use_held = true;
        while o.running && !o.mission.rolled_back && !self.is_in_danger(o) {
            self.step(o)
        }
        self.keys.use_held = false;
        if !o.running || self.careless || !(o.mission.rolled_back || self.is_in_danger(o)) {
            return;
        }
        let near = nearest_hideout(o, o.player.at);
        self.hide_in(o, near);
        // The noise brings him: waits for the visit before leaving.
        if o.mission.rolled_back {
            self.wait(o, 4.0)
        }
        self.stay_hidden(o)
    }

    /// Reads the notes and types, unless he comes.
    fn type_password(&mut self, o: &mut Office) -> bool {
        assert!(!o.known_pieces().contains(&None), "nobody told a piece");
        self.keys.use_pressed = true;
        self.step(o);
        self.wait(o, 2.0);
        while o.running && o.login.is_open {
            if self.is_in_danger(o) {
                o.close_login();
                return false;
            }
            self.keys = o.next_key();
            self.step(o);
            self.release();
            self.wait(o, 0.25)
        }
        o.login.unlocked
    }

    pub fn leave(&mut self, o: &mut Office) {
        if o.exit.lock == Lock::Open {
            let _ = self.travel(o, STAIRS_AT, 0.4);
        } else if self.travel(o, Errand::Reader.stand(o), 0.4) {
            self.use_it(o, Errand::Reader.aim(o));
            while o.running && o.exit.lock == Lock::Unlocking {
                self.step(o)
            }
        }
    }

    pub fn rescue_expenses(&mut self, o: &mut Office) {
        if !o.colleagues.report.has_receipt {
            if self.travel(o, Errand::Receipt.stand(o), 0.4) {
                self.use_it(o, RECEIPT_AT.add(v3(0.0, 0.05, 0.0)))
            }
            return;
        }
        if self.travel(o, expense_aisle(), 0.4) {
            self.hold_until(o, Errand::Attach)
        }
    }

    pub fn end_meeting(&mut self, o: &mut Office) {
        if !self.travel(o, PANEL.point(v3(0.0, 0.0, 1.1)), 0.35) {
            return;
        }
        for i in 0..3 {
            if o.running && !o.colleagues.meeting.off[i] {
                self.use_it(o, Errand::Switch(i).aim(o))
            }
        }
        // That was heard on the whole floor: away from there.
        if o.running && !self.careless && o.daniel.active {
            self.avoid(o)
        }
    }

    pub fn call_for_distraction(&mut self, o: &mut Office) {
        let mut best: usize = 0;
        let mut shortest: f32 = 100000.0;
        for i in 0..PHONES.len() {
            let length = length_of(&forward_way(o, o.player.at, PHONES[i].at));
            if length < shortest {
                shortest = length;
                best = i;
            }
        }
        if self.travel(o, PHONES[best].point(v3(0.0, 0.0, 0.9)), 0.35) {
            self.use_it(o, Errand::Call(best).aim(o))
        }
    }

    /// Crouches (and the first coworker with it) when he is heard, lets go when he comes near.
    pub fn hold_until(&mut self, o: &mut Office, e: Errand) {
        // Standing still: any approach is towards here.
        self.cursor = self.way.len();
        self.look(o, e.aim(o));
        self.step(o);
        self.keys.use_pressed = true;
        for _ in 0..1800 {
            if !o.running || e.is_done(o) || self.is_in_danger(o) || self.is_chased(o) {
                break;
            }
            self.keys.crouch = !self.careless && self.hears(o);
            self.look(o, e.aim(o));
            self.keys.use_held = true;
            self.step(o)
        }
        self.release();
        if !o.running || self.careless {
            return;
        }
        if self.is_chased(o) {
            self.escape_chase(o)
        } else if self.is_in_danger(o) {
            self.avoid(o)
        }
    }

    // --- Walking
    /// Walks to the point, reacting to what is heard on the way. False if interrupted.
    pub fn travel(&mut self, o: &mut Office, target: Vec3, tolerance: f32) -> bool {
        self.set_course(o, target);
        let mut stalled: usize = 0;
        let mut last = o.player.at;
        while o.running {
            if flat_distance(o.player.at, target) <= tolerance {
                self.release();
                return true;
            }
            if self.careless {
                self.light(o, true);
                self.keys.run = true;
            } else if self.is_chased(o) {
                self.escape_chase(o);
                return false;
            } else if self.is_in_danger(o) {
                self.avoid(o);
                return false;
            } else if self.should_crouch(o) {
                self.light(o, false);
                self.keys.crouch = true;
            } else {
                self.keys.crouch = false;
                // Without it there is no way to walk around; it goes off as soon as he is heard.
                self.light(o, !self.hears(o))
            }
            self.steer(o, target);
            self.step(o);
            stalled = if flat_distance(last, o.player.at) < 0.005 { stalled + 1 } else { 0 };
            last = o.player.at;
            if stalled > 120 {
                self.release();
                return false;
            }
        }
        false
    }

    pub fn set_course(&mut self, o: &Office, target: Vec3) {
        self.way = forward_way(o, o.player.at, target);
        self.cursor = 0;
    }

    pub fn steer(&mut self, o: &Office, target: Vec3) {
        while self.cursor < self.way.len() && flat_distance(o.player.at, self.way[self.cursor]) < 0.25 {
            self.cursor += 1;
        }
        let next = if self.cursor < self.way.len() { self.way[self.cursor] } else { target };
        self.look(o, v3(next.x, o.eye().y, next.z));
        self.keys.ahead = 1.0;
        // A closed door ahead: opens it, one press at a time.
        if self.door_rest > 0 {
            self.door_rest -= 1;
        }
        if self.door_rest == 0 && o.is_groping() && !o.player.battery.is_on {
            self.keys.light_pressed = true;
            self.door_rest = 3;
        } else if self.door_rest == 0
            && let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
        {
            self.keys.use_pressed = true;
            self.door_rest = 10;
        }
    }
}

pub fn forward_way(o: &Office, from: Vec3, to: Vec3) -> Vec<Vec3> {
    let corners = o.path(from, to);
    let mut way: Vec<Vec3> = vec![from];
    for i in 0..corners.len() {
        way.push(corners[corners.len() - 1 - i])
    }
    way
}

pub fn length_of(way: &[Vec3]) -> f32 {
    let mut length: f32 = 0.0;
    for i in 1..way.len() {
        length += way[i - 1].distance(way[i]);
    }
    length
}

// --- Hearing him
pub fn gap_to_him(o: &Office) -> f32 {
    o.daniel.at.distance(o.player.at)
}

impl Robot {
    pub fn hears(&self, o: &Office) -> bool {
        if !o.daniel.active {
            return false;
        }
        let reach = HEARING * (if o.daniel.is_occluded { 0.7 } else { 1.0 }) * (if o.is_in_server_room() { 0.6 } else { 1.0 });
        gap_to_him(o) <= reach
    }
}

pub fn is_coming(o: &Office) -> bool {
    o.daniel.velocity.dot(o.player.at.sub(o.daniel.at).normalize_or_zero()) > 0.3
}

impl Robot {
    /// Footsteps that fade away are no reason to crawl.
    pub fn should_crouch(&self, o: &Office) -> bool {
        self.hears(o) && (gap_to_him(o) < 9.0 || is_coming(o))
    }

    /// Heard nearby and coming, or simply too close.
    pub fn is_in_danger(&self, o: &Office) -> bool {
        if self.careless || !self.hears(o) {
            return false;
        }
        let gap = gap_to_him(o);
        gap < 5.0 || (gap < EARLY && is_coming(o))
    }

    pub fn is_chased(&mut self, o: &Office) -> bool {
        let chased = o.daniel.active && o.daniel.brain.mood == Mood::Chase;
        if chased && !self.was_chased {
            self.chases += 1;
        }
        self.was_chased = chased;
        chased
    }

    // --- Hiding
    /// To the hiding place that can be reached well before him; without one, behind the furniture.
    pub fn avoid(&mut self, o: &mut Office) {
        self.release();
        self.light(o, false);
        let spot = self.reachable_spot(o);
        let goal = if let Some(i) = spot { o.hideouts[i].place.entrance } else { self.point_away(o, 7.0) };
        self.set_course(o, goal);
        for i in 0..900 {
            if !o.running || self.is_chased(o) || flat_distance(o.player.at, goal) < 0.45 {
                break;
            }
            // He changed his way: this one no longer serves.
            let turned = i % 30 == 29 && (gap_to_him(o) < 4.0 || spot.is_none());
            if turned && way_gap(o, &self.way, self.cursor) < gap_to_him(o).min(4.0) - 0.5 {
                break;
            }
            self.keys.crouch = gap_to_him(o) < 8.0;
            self.steer(o, goal);
            self.step(o)
        }
        self.release();
        if !o.running || self.is_chased(o) {
            return;
        }
        if let Some(i) = spot
            && flat_distance(o.player.at, goal) < 0.5
        {
            self.hide_in(o, i);
            self.stay_hidden(o);
            return;
        }
        self.keys.crouch = true;
        for _ in 0..240 {
            if !o.running || self.is_chased(o) || !self.hears(o) || (gap_to_him(o) < 5.0 && is_coming(o)) {
                break;
            }
            self.step(o)
        }
        self.release()
    }

    pub fn escape_chase(&mut self, o: &mut Office) {
        self.release();
        self.light(o, false);
        self.unseen = 0.0;
        while o.running && self.is_chased(o) {
            let spot = self.best_spot(o, 60.0);
            let goal = if let Some(i) = spot { o.hideouts[i].place.entrance } else { self.point_away(o, 15.0) };
            self.set_course(o, goal);
            for _ in 0..30 {
                if !o.running || flat_distance(o.player.at, goal) < 0.4 {
                    break;
                }
                self.keys.run = true;
                self.steer(o, goal);
                self.step(o);
                self.unseen = if o.daniel.sees_player { 0.0 } else { self.unseen + STEP_SECONDS };
            }
            if !o.running || flat_distance(o.player.at, goal) >= 0.5 {
                continue;
            }
            if self.unseen > 1.4
                && let Some(i) = spot
            {
                self.hide_in(o, i)
            } else {
                // In sight there is no hiding: keeps moving.
                let far = self.point_away(o, 18.0);
                self.set_course(o, far);
                for _ in 0..90 {
                    if !o.running {
                        break;
                    }
                    self.steer(o, far);
                    self.step(o)
                }
            }
            break;
        }
        self.release();
        if o.running && o.player.spot.is_some() {
            self.stay_hidden(o)
        }
    }

    /// Nearest by path, discarding those closer to him than to the player.
    pub fn best_spot(&self, o: &Office, reach: f32) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_cost = reach;
        for i in 0..o.closed_hideouts {
            let entrance = o.hideouts[i].place.entrance;
            let his = o.daniel.at.distance(entrance);
            if o.is_shut_away(entrance) || his < 3.0 || o.player.at.distance(entrance) >= best_cost {
                continue;
            }
            let mine = length_of(&forward_way(o, o.player.at, entrance));
            if his < mine * 0.6 || mine >= best_cost {
                continue;
            }
            best_cost = mine;
            best = Some(i);
        }
        best
    }

    pub fn reachable_spot(&self, o: &Office) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_length: f32 = 32.0;
        for i in 0..o.closed_hideouts {
            let entrance = o.hideouts[i].place.entrance;
            if o.is_shut_away(entrance) || o.player.at.distance(entrance) >= best_length {
                continue;
            }
            let way = forward_way(o, o.player.at, entrance);
            let length = length_of(&way);
            let his = o.daniel.at.distance(entrance);
            if length < best_length
                && length / 1.9 + HIDE_SECONDS < his / 1.45 - 1.0
                && way_gap(o, &way, 0) > (gap_to_him(o) - 0.5).min(4.0)
            {
                best_length = length;
                best = Some(i);
            }
        }
        best
    }
}

pub fn segment_gap(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let along = b.sub(a);
    let t = if along.length_sq() < 0.000001 { 0.0 } else { (p.sub(a).dot(along) / along.length_sq()).clamp(0.0, 1.0) };
    p.distance(a.lerp(b, t))
}

/// How near him the way passes.
pub fn way_gap(o: &Office, way: &[Vec3], from: usize) -> f32 {
    let mut gap: f32 = 100000.0;
    for i in (if from > 1 { from } else { 1 })..way.len() {
        gap = gap.min(segment_gap(o.daniel.at, if i > from { way[i - 1] } else { o.player.at }, way[i]));
    }
    gap
}

impl Robot {
    /// Out of his way and behind something, not just farther along the line he is walking.
    pub fn point_away(&self, o: &Office, distance: f32) -> Vec3 {
        let him = o.daniel.at;
        let heading = if o.daniel.velocity.length() > 0.2 { o.daniel.velocity } else { o.player.at.sub(him) };
        let ahead = him.add(heading.normalize_or_zero().scale(12.0));
        let mut best = o.player.at;
        let mut best_score: f32 = -100000.0;
        for ring in [0.0_f32, 0.5, 1.0] {
            for i in 0..12 {
                if ring == 0.0 && i > 0 {
                    break;
                }
                let turn = turn_y(v3(0.0, 0.0, -1.0), (i as f32) * TAU / 12.0).scale(distance * ring);
                let point = o.grid.nearest_point(o.player.at.add(turn));
                if o.is_shut_away(point) {
                    continue;
                }
                let way = forward_way(o, o.player.at, point);
                let length = length_of(&way);
                let mut nearest: f32 = 100000.0;
                for p in way {
                    nearest = nearest.min(p.distance(him));
                }
                let hidden =
                    !line_clear(&o.solids, him.add(v3(0.0, 1.6, 0.0)), point.add(v3(0.0, 0.8, 0.0)), ON_WORLD | ON_COVER);
                let off_way = segment_gap(point, him, ahead);
                let score = 0.5 * point.distance(him) + 1.2 * off_way.min(5.0) + (if hidden { 4.0 } else { 0.0 })
                    - 0.4 * length
                    - 3.0 * (gap_to_him(o).min(5.0) - nearest).max(0.0);
                if score > best_score {
                    best_score = score;
                    best = point;
                }
            }
        }
        best
    }
}

/// Where to look to get in: of a desk, the gap in front and not the middle, which the top covers.
pub fn hideout_aim(place: HidingPlace) -> Vec3 {
    placed_yaw(place.at, place.yaw).transform_point3(if place.low { v3(0.0, 0.34, 0.5) } else { v3(0.0, 1.0, 0.0) })
}

impl Robot {
    pub fn hide_in(&mut self, o: &mut Office, spot: usize) {
        if o.player.spot.is_some() {
            return;
        }
        let place = o.hideouts[spot].place;
        self.set_course(o, place.entrance);
        for _ in 0..900 {
            if !o.running || flat_distance(o.player.at, place.entrance) < 0.45 {
                break;
            }
            if !self.was_chased && self.is_chased(o) {
                return;
            }
            self.steer(o, place.entrance);
            self.step(o)
        }
        self.release();
        if !o.running {
            return;
        }
        // With him near, it does not stand up to open the door.
        self.keys.crouch = o.daniel.active && gap_to_him(o) < 14.0 && !self.was_chased;
        self.use_it(o, hideout_aim(place));
        if o.player.spot.is_some() {
            self.hides += 1;
        }
    }

    /// Until his steps have been far for a while.
    pub fn stay_hidden(&mut self, o: &mut Office) {
        let mut calm: f32 = 0.0;
        while o.running && o.player.spot.is_some() && calm < 1.5 {
            self.step(o);
            calm = if self.hears(o) && gap_to_him(o) < 10.0 { 0.0 } else { calm + STEP_SECONDS };
        }
        if !o.running || o.player.spot.is_none() {
            return;
        }
        self.keys.crouch = true;
        self.keys.use_pressed = true;
        self.step(o);
        self.step(o);
        self.finish_passage(o);
        self.release()
    }

    /// With the key, like a player: that is also what lights the stronger one.
    pub fn light(&mut self, o: &mut Office, on: bool) {
        // From its own to the stronger one, and only then off.
        for _ in 0..2 {
            if !o.running || o.player.spot.is_some() || o.player.battery.is_on == on {
                return;
            }
            self.keys.light_pressed = true;
            self.step(o);
            self.step(o)
        }
    }
}

// --- With the gun
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fighter {
    /// Shoots from afar, runs when he comes near and goes for the boxes.
    Moves,
    /// The same with the hands of who never played one of these.
    Clumsy,
    /// Shoots until it is empty and does not leave the place.
    Stands,
}

pub struct Gunslinger {
    kind: Fighter,
    rng: Rng,
    way: Vec<Vec3>,
    rethink: f32,
    /// Where the hand is, off the middle of him, in radians.
    error: (f32, f32),
    settle: f32,
    door_rest: f32,
}

impl Gunslinger {
    pub fn new(kind: Fighter, seed: usize) -> Gunslinger {
        let rng = Rng::seeded(seed as u64 + 900);
        Gunslinger { kind, rng, way: Vec::new(), rethink: 0.0, error: (0.0, 0.0), settle: 0.4, door_rest: 0.0 }
    }

    /// A mistake of the hand: bigger ones are rarer.
    fn miss(&mut self) -> f32 {
        let most = if self.kind == Fighter::Clumsy { 0.16 } else { 0.08 };
        (self.rng.range_f32(-most, most) + self.rng.range_f32(-most, most)) * 0.5
    }

    /// To a box when there is little left, or just away from him.
    fn choose(&mut self, o: &Office) {
        let him = o.daniel.at;
        let boxes = (0..STAPLE_BOXES.len()).filter(|i| o.showdown.staples < 2 && o.is_box_there(*i)).map(|i| STAPLE_BOXES[i]);
        let goals: Vec<(Vec3, f32)> = boxes.map(|p| (p, 14.0)).chain(patrol_points().into_iter().map(|p| (p, 0.0))).collect();
        let mut best = f32::MIN;
        for (goal, bonus) in goals {
            let gap = flat_distance(goal, o.player.at);
            if !(1.0..32.0).contains(&gap) {
                continue;
            }
            let way = forward_way(o, o.player.at, goal);
            let mut walked = 0.0;
            let mut risk: f32 = 0.0;
            for i in 1..way.len() {
                for k in 1..=4 {
                    let at = way[i - 1].lerp(way[i], k as f32 / 4.0);
                    let run = walked + way[i - 1].distance(way[i]) * k as f32 / 4.0;
                    risk = risk.max(run * 0.8 + 1.6 - flat_distance(him, at));
                }
                walked += way[i - 1].distance(way[i]);
            }
            let score = bonus - risk.max(0.0) * 6.0 - walked * 0.4 + flat_distance(goal, him).min(14.0);
            if way.len() > 1 && score > best {
                best = score;
                self.way = way;
            }
        }
        self.way.reverse()
    }

    pub fn controls(&mut self, o: &Office) -> Controls {
        let turned = |look: Controls| Controls { turn: look.turn.clamp(-7.0 * STEP, 7.0 * STEP), ..look };
        let gap = gap_to_him(o);
        let sees = line_clear(&o.solids, o.eye(), o.daniel.at.add(v3(0.0, 1.2, 0.0)), BLOCKS_BODY);
        let near = if self.kind == Fighter::Stands { 0.0 } else { 4.5 };
        if o.showdown.staples > 0 && sees && gap < 16.0 && (gap > near || o.showdown.stun_left > 0.25 && gap > 3.0) {
            self.way.clear();
            self.settle -= STEP;
            let to = o.daniel.at.add(v3(0.0, 1.2, 0.0)).sub(o.eye());
            let look = Bot::look_at(o, o.eye().add(to));
            let aimed = Controls { turn: look.turn + self.error.0, tilt: look.tilt + self.error.1, ..look };
            let steady = aimed.turn.abs() < 0.05;
            if self.settle <= 0.0 && steady && o.showdown.cooldown <= 0.0 {
                let fire = Controls { fire_pressed: true, ..aimed };
                self.error = (self.miss(), self.miss());
                self.settle = if self.kind == Fighter::Clumsy { 0.35 } else { 0.15 };
                return fire;
            }
            return turned(aimed);
        }
        if self.kind == Fighter::Stands {
            return Controls::default();
        }
        // It takes a moment to turn around and aim again.
        self.settle = if self.kind == Fighter::Clumsy { 0.6 } else { 0.35 };
        while self.way.last().is_some_and(|p| flat_distance(o.player.at, *p) < 0.3) {
            self.way.pop();
        }
        self.rethink -= STEP;
        if self.way.is_empty() || self.rethink <= 0.0 {
            self.rethink = 1.2;
            self.choose(o)
        }
        while self.way.len() > 1 && flat_distance(o.player.at, self.way[self.way.len() - 1]) < 0.3 {
            self.way.pop();
        }
        let Some(next) = self.way.last() else {
            return Controls::default();
        };
        let look = Bot::look_at(o, v3(next.x, o.eye().y, next.z));
        if o.is_groping() && !o.player.battery.is_on {
            return Controls { light_pressed: true, ..turned(look) };
        }
        self.door_rest -= STEP;
        if let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
            && self.door_rest <= 0.0
        {
            self.door_rest = 0.5;
            return Controls { use_pressed: true, ..turned(look) };
        }
        Controls { ahead: if look.turn.abs() < 0.6 { 1.0 } else { 0.3 }, run: gap < 7.5, ..turned(look) }
    }

    /// Until somebody falls. Never leaves by the exit: that would be giving up.
    pub fn fight(&mut self, o: &mut Office, seconds: f32) {
        let limit = o.elapsed + seconds;
        while o.running && !o.showdown.has_fallen() && o.elapsed < limit {
            let c = self.controls(o);
            o.tick(STEP, c)
        }
    }
}
