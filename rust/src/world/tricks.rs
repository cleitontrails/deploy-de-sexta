//! What the player can do against Daniel with empty hands: throw something so that he goes and looks,
//! slam a door in his face and get under any desk.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    /// Loud, and gone once it breaks.
    Mug,
    /// Not as loud, but it can be picked up and thrown again.
    Stapler,
    /// Puts out a piece of the fire, a few times.
    Extinguisher,
    /// Brings the light of a sector back.
    Fuse,
    /// Gives the breath back, and leaves a mug.
    Coffee,
    /// Of the rooms that are locked.
    Key,
    /// Força o que está emperrado.
    Crowbar,
}

pub const THINGS: [Thing; 7] =
    [Thing::Mug, Thing::Stapler, Thing::Extinguisher, Thing::Fuse, Thing::Coffee, Thing::Key, Thing::Crowbar];

impl Thing {
    pub fn name(self) -> &'static str {
        match self {
            Thing::Mug => "caneca",
            Thing::Stapler => "grampeador",
            Thing::Extinguisher => "extintor",
            Thing::Fuse => "fusível",
            Thing::Coffee => "café",
            Thing::Key => "chave",
            Thing::Crowbar => "pé de cabra",
        }
    }
}

#[derive(Clone, Copy)]
pub struct LooseSpot {
    pub thing: Thing,
    pub at: Vec3,
    pub yaw: f32,
    /// It was thrown there, and did not come with the floor.
    pub thrown: bool,
    /// Of the extinguisher, from 1 to 0.
    pub charge: f32,
}

/// Something in the air.
#[derive(Clone, Copy)]
pub struct Flight {
    pub thing: Thing,
    pub at: Vec3,
    pub velocity: Vec3,
    /// Where it was thrown from: whoever is hit looks there.
    pub from: Vec3,
    pub has_landed: bool,
}

const GRAVITY: f32 = 9.8;

impl Plan {
    /// On desks and tables all over the floor. The first one is near where the player begins.
    pub fn loose_things(&mut self) {
        let slots = [
            slot(4, 2, 1),
            slot(1, 1, 1),
            slot(4, 4, -1),
            slot(6, 0, 1),
            slot(9, 3, 1),
            slot(10, 2, -1),
            slot(13, 1, 1),
            slot(16, 2, -1),
            slot(18, 3, 1),
            slot(21, 1, -1),
            slot(25, 1, 1),
            slot(22, 0, 1),
            slot(27, 1, 1),
            slot(31, 0, -1),
            slot(36, 2, -1),
        ];
        for (i, slot) in slots.into_iter().enumerate() {
            let place = slot_place(slot);
            let thing = if i % 3 == 1 { Thing::Stapler } else { Thing::Mug };
            self.loose.push(LooseSpot {
                thing,
                at: place.transform_point3(v3(0.5, 0.765, 0.2)),
                yaw: i as f32 * 50.0,
                thrown: false,
                charge: 1.0,
            })
        }
        let tables: [(Thing, f32, f32, f32); 34] = [
            (Thing::Mug, 1.5, 0.77, -128.5),
            (Thing::Mug, 2.0, 1.15, -77.0),
            (Thing::Stapler, 0.9, 0.97, -81.2),
            (Thing::Mug, -5.3, 0.41, -70.4),
            (Thing::Mug, 12.4, 0.77, -23.3),
            (Thing::Mug, 9.4, 0.87, -10.0),
            (Thing::Stapler, 9.4, 0.87, -5.0),
            (Thing::Mug, -10.0, 0.77, -91.0),
            (Thing::Mug, 0.5, 0.77, -89.0),
            (Thing::Stapler, -7.5, 0.77, -110.0),
            (Thing::Mug, 1.5, 0.77, -119.5),
            (Thing::Mug, -23.9, 0.77, -100.5),
            (Thing::Mug, -23.9, 0.77, -113.5),
            (Thing::Stapler, -23.9, 0.77, -126.0),
            (Thing::Mug, -20.0, 0.77, -143.0),
            (Thing::Mug, -14.0, 0.77, -146.5),
            (Thing::Mug, -42.0, 0.97, -139.5),
            (Thing::Mug, 14.0, 0.77, -71.6),
            (Thing::Mug, 17.0, 1.11, -83.0),
            (Thing::Stapler, -22.5, 0.63, -21.8),
            (Thing::Mug, -18.6, 0.77, -10.3),
            (Thing::Mug, 10.2, 0.02, -102.0),
            (Thing::Mug, 17.5, 0.87, -85.4),
            (Thing::Mug, 18.0, 0.87, -92.0),
            (Thing::Mug, 20.0, 0.87, -102.5),
            (Thing::Mug, -60.0, 0.83, -144.6),
            (Thing::Mug, -2.0, 0.77, -151.0),
            (Thing::Mug, -46.0, 0.02, -126.0),
            (Thing::Mug, -6.0, 0.02, -95.0),
            // By the wall of the north west corridor.
            (Thing::Mug, -15.6, 0.02, -109.0),
            (Thing::Mug, -12.6, 0.02, -60.0),
            (Thing::Mug, 12.0, 0.02, -1.0),
            (Thing::Mug, 12.0, 0.02, -14.0),
            (Thing::Mug, -22.0, 0.02, -3.0),
        ];
        for (thing, x, y, z) in tables {
            self.loose.push(LooseSpot { thing, at: v3(x, y, z), yaw: x * 40.0, thrown: false, charge: 1.0 })
        }
    }
}

impl Office {
    // --- Throwing
    pub fn throw_carried(&mut self) {
        // The rest is put down with the bag open.
        if !matches!(self.held(), Some(Thing::Mug | Thing::Stapler)) {
            return;
        }
        let Some(Carried { thing, .. }) = self.spend_held() else {
            return;
        };
        let gaze = self.player.gaze();
        self.flight = Some(Flight {
            thing,
            at: self.eye().add(gaze.scale(0.2)),
            velocity: gaze.scale(self.tuning.throw_speed).add(v3(0.0, 1.6, 0.0)),
            from: self.player.at,
            has_landed: false,
        });
        self.sting(S_STEP_PLAYER, -14.0)
    }

    pub fn tick_flight(&mut self, delta: f32) {
        let Some(mut f) = self.flight else {
            return;
        };
        f.velocity.y -= GRAVITY * delta;
        let mut to = f.at.add(f.velocity.scale(delta));
        // The ceiling is not among the solids.
        if to.y > HEIGHT - 0.08 {
            to.y = HEIGHT - 0.08;
            f.velocity.y = 0.0;
        }
        // It hits him: he knows where it came from.
        if self.daniel.active && !f.has_landed {
            let gap = closest_on_segment(self.daniel.at.add(v3(0.0, f.at.y.min(1.9), 0.0)), f.at, to)
                .distance(self.daniel.at.add(v3(0.0, f.at.y.min(1.9), 0.0)));
            if gap < 0.35 {
                self.flight = None;
                self.land(Flight { at: self.daniel.at.add(v3(0.0, 0.02, 0.0)), ..f });
                self.daniel.noise = Some(f.from);
                return;
            }
        }
        let mut nearest = 1.0;
        let mut blocked = false;
        for s in &self.solids {
            if s.layer & (BLOCKS_BODY | ON_COVER) != 0
                && let Some(t) = s.hit(f.at, to)
                && t <= nearest
            {
                nearest = t;
                blocked = true;
            }
        }
        if !blocked && to.y > 0.02 {
            f.at = to;
            self.flight = Some(f);
            return;
        }
        // Just short of what it touched, so that it does not get inside.
        let stop = (nearest - 0.02 / f.velocity.scale(delta).length().max(0.02)).clamp(0.0, 1.0);
        f.at = f.at.lerp(to, stop);
        f.at.y = f.at.y.max(0.02);
        if !f.has_landed {
            f.has_landed = true;
            self.crash(f);
            if f.thing == Thing::Mug {
                self.flight = None;
                return;
            }
        }
        // Falls straight down from there until something holds it.
        let below = f.at.sub(v3(0.0, 0.06, 0.0));
        let rests = f.at.y <= 0.04 || !line_clear(&self.solids, f.at, below, BLOCKS_BODY | ON_COVER);
        if rests {
            self.flight = None;
            self.land(f)
        } else {
            f.velocity = v3(0.0, -0.5, 0.0);
            self.flight = Some(f)
        }
    }

    /// What everybody hears.
    fn crash(&mut self, f: Flight) {
        let (id, radius) = match f.thing {
            Thing::Mug => (S_MUG, self.tuning.mug_noise),
            _ => (S_STAPLER, self.tuning.stapler_noise),
        };
        self.sound(id, f.at, 2.0);
        let at = v3(f.at.x, 0.0, f.at.z);
        // Only what he hears can fool him, or teach him.
        let old = self.would_hear(at, radius) && self.memory.is_old_trick(self.elapsed);
        if old && self.showdown.stage == Stage::Peace && knows(self.stage(), Habit::Tricks) {
            self.daniel.noise = Some(f.from)
        } else {
            self.make_noise(at, radius)
        }
    }

    /// Only what does not break stays on the floor.
    fn land(&mut self, f: Flight) {
        if !f.has_landed {
            self.crash(f)
        }
        if f.thing == Thing::Stapler {
            let at = self.within_reach(f.at.sub(v3(0.0, 0.02, 0.0)));
            self.loose.push(LooseSpot { thing: f.thing, at, yaw: f.at.x * 90.0, thrown: true, charge: 1.0 })
        }
    }

    /// The same place, or the floor beside it when nobody could get it from there: behind a piece of
    /// furniture, on top of a tall one or in the thickness of a wall.
    pub fn within_reach(&self, at: Vec3) -> Vec3 {
        let (row, column) = (self.grid.row_of(at.z), self.grid.column_of(at.x));
        // Beside a closed desk, E would always be for it; on the printer or the chest of a safe room too.
        let taken = |p: Vec3| {
            let closed = (0..self.closed_hideouts).map(|i| self.closed_hideout_box(i));
            let havens = (0..HAVEN_ZONES.len()).flat_map(|i| [printer_box(i), chest_box(i)]);
            closed.chain(havens).any(|b| p.x > b.lo.x && p.x < b.hi.x && p.z > b.lo.z && p.z < b.hi.z)
        };
        // And on top of something still waiting to be picked up, for that.
        let is_on_pickup = self.pickups.iter().any(|p| {
            !p.taken && flat_distance(p.spot.at, at) < 0.45 && (p.spot.at.y - at.y).abs() < 0.4
        });
        // Nor in a slit between a wall and what stands a hand from it: seen from above, never taken.
        let near = |dx: f32, dz: f32| {
            let p = at.add(v3(dx, 0.05, dz));
            self.solids.iter().any(|s| s.layer & BLOCKS_BODY != 0 && s.contains(p))
        };
        let in_slit = (near(-0.12, 0.0) && near(0.12, 0.0)) || (near(0.0, -0.12) && near(0.0, 0.12));
        // At the foot of a door E is for the door.
        let at_a_door = self.doors.iter().any(|d| {
            let local = turn_y(at.sub(d.spot.at), -radians(d.spot.yaw));
            local.x.abs() < DOOR_WIDTH * 0.5 + 0.2 && local.z.abs() < 0.35
        });
        let is_taken = taken(at) || is_on_pickup || in_slit || at_a_door;
        // Two metres around, in cells.
        let around = 10;
        let mut beside: Option<Vec3> = None;
        let mut nearest = f32::MAX;
        // One lucky spot is not enough: nobody would find it.
        let mut stands = 0;
        for r in row.saturating_sub(around)..=(row + around).min(self.grid.rows - 1) {
            for c in column.saturating_sub(around)..=(column + around).min(self.grid.columns - 1) {
                let cell = r * self.grid.columns + c;
                let stand = self.grid.center(cell);
                let gap = flat_distance(stand, at);
                if !self.grid.open[cell] {
                    continue;
                }
                let how = self.player.tuning;
                let aim = at.add(v3(0.0, 0.07, 0.0));
                // Standing or crouching.
                for height in [how.stand_height, how.crouch_height] {
                    let eye = stand.add(v3(0.0, height - how.eye_offset, 0.0));
                    // Os olhos e a mão: atrás de um móvel baixo se vê o que o braço não pega.
                    let case = Solid::centered(at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0);
                    if !is_taken
                        && eye.distance(aim) < how.use_reach
                        && line_clear(&self.solids, eye, aim, BLOCKS_BODY)
                        && self.near_from(stand, eye, case.lo, case.hi, crate::world::assist::ITEM_REACH).is_some()
                    {
                        stands += 1;
                        if stands >= 6 {
                            return at;
                        }
                        break;
                    }
                }
                // Over the furniture but not through the walls.
                let over = |p: Vec3| v3(p.x, 2.05, p.z);
                if gap < nearest && !taken(stand) && line_clear(&self.solids, over(stand), over(at), BLOCKS_WALKER) {
                    nearest = gap;
                    beside = Some(stand);
                }
            }
        }
        beside.unwrap_or_else(|| self.grid.nearest_point(at))
    }

    /// He puts away the stapler he came to look at: the same trick does not work for ever.
    pub fn tidy_up(&mut self) {
        if self.daniel.brain.mood != Mood::Investigate || !self.daniel.arrived {
            return;
        }
        // In the step in which he hears it, he has arrived only at where he was going before.
        if flat_distance(self.daniel.at, self.daniel.brain.target) > 2.5 {
            return;
        }
        // On a wide table it may be out of his arm's reach, but it is what he came for.
        let (him, noise) = (self.daniel.at, self.daniel.brain.target);
        self.loose.retain(|l| !l.thrown || (flat_distance(l.at, him) > 1.2 && flat_distance(l.at, noise) > 1.2))
    }

    // --- Slamming doors
    /// The open door beside the player, whichever way they look.
    pub fn door_to_slam(&self) -> Option<usize> {
        if self.player.spot.is_some() {
            return None;
        }
        let mut best = None;
        let mut nearest = self.tuning.slam_reach;
        for (i, d) in self.doors.iter().enumerate() {
            let gap = flat_distance(d.spot.at, self.player.at);
            if d.is_open && gap < nearest && self.is_unobstructed(Target::Door(i)) {
                nearest = gap;
                best = Some(i);
            }
        }
        best
    }

    /// A shut door only holds him when it is between the two.
    fn is_between(&self, i: usize) -> bool {
        self.doors[i].side_of(self.daniel.at) != self.doors[i].side_of(self.player.at)
    }

    /// Worth telling on the screen: he is after the player, or near, and on the other side.
    pub fn can_slam_now(&self) -> bool {
        self.daniel.active
            && (self.daniel.brain.is_hunting() || self.daniel.at.distance(self.player.at) < 10.0)
            && self.door_to_slam().is_some_and(|i| self.doors[i].latch_left <= 0.0 && self.is_between(i))
    }

    pub fn slam_door(&mut self) {
        let Some(i) = self.door_to_slam() else {
            return;
        };
        if !self.is_doorway_clear(i) {
            return;
        }
        let at = self.doors[i].spot.at;
        // The latch does not take two of those in a row: then it only closes.
        if self.doors[i].latch_left > 0.0 {
            self.swing_door(i, false);
            self.make_noise(at, self.tuning.slam_noise);
            return;
        }
        // On the same side it would only shut the player in with him: the latch is kept for later.
        if self.daniel.active && !self.is_between(i) {
            self.swing_door(i, false);
            self.make_noise(at, self.tuning.slam_noise);
            return;
        }
        let seconds = self.tuning.slam_seconds;
        if self.hold_door(i, seconds) {
            self.doors[i].is_slammed = true;
            self.doors[i].latch_left = self.tuning.latch_rest;
            self.make_noise(at, self.tuning.slam_noise)
        }
    }

    /// He is pushing the door that was slammed on him, and knows who is behind it.
    pub fn is_at_slammed_door(&self) -> bool {
        self.daniel.door.is_some_and(|i| self.doors[i].is_slammed && self.doors[i].is_held())
    }

    // --- Under the desks
    /// Whether he looks straight at whoever is under an open desk: near, from the side of the chair and
    /// with nothing in between.
    pub fn is_seen_under_desk(&self, i: usize) -> bool {
        let place = self.hideouts[i].place;
        if !place.open {
            return false;
        }
        let him = self.daniel.at;
        let front = turn_y(v3(0.0, 0.0, 1.0), radians(place.yaw));
        let to_him = v3(him.x - place.at.x, 0.0, him.z - place.at.z);
        let near = to_him.length() <= self.tuning.open_desk_sight;
        near && to_him.normalize_or_zero().dot(front) > 0.35
            && in_cone(him, forward_of(self.daniel.yaw), place.at, self.daniel.tuning.vision_angle)
            && line_clear(&self.solids, self.daniel.eye(), place.entrance.add(v3(0.0, 0.4, 0.0)), BLOCKS_BODY)
    }
}

pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// The desks nobody uses, as places to get under: open at the front, so he sees who is there when he
/// passes close by.
pub fn open_desks(covers: &[Stand], grid: &NavGrid) -> Vec<HidingPlace> {
    covers
        .iter()
        .map(|c| {
            // `covers` lie along the desk, 16 cm to the side of its middle.
            let yaw = c.yaw - 90.0;
            let at = placed_yaw(c.at, yaw).transform_point3(v3(-0.16, 0.0, 0.05));
            let place = placed_yaw(at, yaw);
            HidingPlace {
                at,
                yaw,
                low: true,
                open: true,
                view: place.transform_point3(v3(-0.14, 0.5, 0.0)),
                entrance: grid.nearest_point(place.transform_point3(v3(0.0, 0.0, 1.35))),
            }
        })
        .collect()
}

impl Mesh {
    pub fn mug(&mut self, at: Transform) {
        let china = Look { tint: v3(1.0, 0.97, 0.88), ..PALE };
        self.turned(at, &[(0.042, 0.0), (0.05, 0.012), (0.052, 0.12), (0.045, 0.12), (0.043, 0.03)], 12, china);
        self.turned(at, &[(0.02, 0.09), (0.044, 0.1), (0.01, 0.101)], 12, stuff(T_PLAIN, v3(0.15, 0.08, 0.04), 1.0));
        self.wire(at, &[(0.048, 0.1, 0.0), (0.085, 0.095, 0.0), (0.09, 0.05, 0.0), (0.048, 0.03, 0.0)], 0.008, 6, china)
    }

    pub fn stapler(&mut self, at: Transform) {
        let red = Look { tint: v3(0.8, 0.14, 0.1), ..PALE };
        self.soft(at, v3(0.055, 0.02, 0.22), v3(0.0, 0.01, 0.0), 0.0, PLASTIC_DARK);
        self.rounded(at.mul(placed(v3(0.0, 0.06, 0.01), v3(-7.0, 0.0, 0.0))), v3(0.05, 0.04, 0.2), 0.018, red);
        self.block(at, v3(0.032, 0.018, 0.19), v3(0.0, 0.034, 0.0), WHITE, METAL, v3(-5.0, 0.0, 0.0))
    }
}

/// A trace of its own light, so that it can be found.
const PALE: Look = Look { glow: WHITE, energy: 0.03, ..PAINT };
