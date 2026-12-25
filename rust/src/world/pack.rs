//! The backpack: four things at most, one of them in the hand. What each one does only works from the
//! hand, and nothing in it is needed to get out of the building.

use crate::prelude::*;

pub const PACK_SLOTS: usize = 4;
/// Seconds to bring a thing up to the hand, and to put it down.
const RAISE_SECONDS: f32 = 0.3;
const LOWER_SECONDS: f32 = 0.2;
pub const DRINK_SECONDS: f32 = 1.4;
/// How long the extinguisher sprays, and how long a piece of the floor takes of it.
pub const SPRAY_SECONDS: f32 = 6.0;
pub const SOAK_SECONDS: f32 = 1.4;
/// What was put out catches fire again.
pub const QUENCHED_SECONDS: f32 = 12.0;
const SPRAY_REACH: f32 = 4.5;
/// How many small clouds there may be in the air.
const PUFFS: usize = 28;

/// The rooms that ask for the key: the ladies' room and room 1. No colleague and nothing of the mission
/// is in them. By their places in `DOORS` and in `ZONES`.
pub const KEY_DOORS: [(usize, usize); 2] = [(8, 11), (15, 19)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Carried {
    pub thing: Thing,
    /// Of the extinguisher, from 1 to 0.
    pub charge: f32,
}

/// Foam in the air.
#[derive(Clone, Copy)]
pub struct Puff {
    pub at: Vec3,
    velocity: Vec3,
    pub age: f32,
}

#[derive(Default)]
pub struct Pack {
    pub slots: [Option<Carried>; PACK_SLOTS],
    /// The slot whose thing is in the hand.
    pub hand: Option<usize>,
    pub is_open: bool,
    /// The slot chosen while it is open.
    pub cursor: usize,
    /// What the hand shows, and how far up, while it changes from one to the other.
    pub shown: Option<Thing>,
    pub raise: f32,
    /// Seconds of coffee still to drink.
    pub drinking: f32,
    pub is_spraying: bool,
    pub spray_clock: f32,
    pub foam: Vec<Puff>,
    /// The kinds the player has already remarked on.
    pub known: Vec<Thing>,
    /// What there is still to say about them, for lack of silence.
    pub unsaid: Vec<Thing>,
}

impl Pack {
    pub fn count(&self) -> usize {
        self.slots.iter().flatten().count()
    }
}

impl Office {
    /// What is in the hand.
    pub fn held(&self) -> Option<Thing> {
        Some(self.pack.slots[self.pack.hand?]?.thing)
    }

    fn drop_from_slot(&mut self, slot: usize) -> Option<Carried> {
        let carried = self.pack.slots[slot].take()?;
        if self.pack.hand == Some(slot) {
            self.pack.hand = None;
            self.pack.drinking = 0.0
        }
        Some(carried)
    }

    /// A bag with nothing else, for the tests and the pictures.
    pub fn hold_only(&mut self, thing: Thing) {
        self.pack = Pack { shown: Some(thing), raise: 1.0, ..Pack::default() };
        self.stow(Carried { thing, charge: 1.0 });
    }

    /// Takes the thing out of the hand for good.
    pub fn spend_held(&mut self) -> Option<Carried> {
        self.drop_from_slot(self.pack.hand?)
    }

    /// Puts it in the first free slot, and in the hand if it is empty. None when it does not fit.
    pub fn stow(&mut self, carried: Carried) -> Option<usize> {
        let slot = self.pack.slots.iter().position(Option::is_none)?;
        self.pack.slots[slot] = Some(carried);
        self.pack.hand = self.pack.hand.or(Some(slot));
        Some(slot)
    }

    pub fn pick_up(&mut self, i: usize) {
        let LooseSpot { thing, charge, .. } = self.loose[i];
        let Some(slot) = self.stow(Carried { thing, charge }) else {
            self.notice("Mochila cheia: largue alguma coisa. [B] abre.");
            if self.may_remark() {
                self.chat(Speaker::Leo, LEO_THINGS, LEO_THINGS_FULL)
            }
            return;
        };
        self.loose.remove(i);
        self.sting(S_PICKUP, -4.0);
        let how = match thing {
            Thing::Mug | Thing::Stapler => format!("[R] arremessa: o barulho atrai {}.", names().manager),
            Thing::Extinguisher => "Segure o clique para apagar o fogo. A carga é curta.".to_string(),
            Thing::Fuse => "Na mão, [E] num disjuntor religa o setor.".to_string(),
            Thing::Coffee => "Na mão, o clique bebe e devolve o fôlego.".to_string(),
            Thing::Key => "Na mão, [E] abre uma porta trancada à chave.".to_string(),
        };
        let place = if self.pack.hand == Some(slot) { "na mão".to_string() } else { format!("na mochila, [{}]", slot + 1) };
        self.notice(&format!("{} {place}. {how}", capital(thing.name())));
        if !self.pack.known.contains(&thing) {
            self.pack.known.push(thing);
            self.pack.unsaid.push(thing);
            self.remark_on_what_was_taken()
        }
    }

    /// Not while he is after the player, nor over somebody else.
    fn may_remark(&self) -> bool {
        !self.is_hunted() && self.speech.is_quiet()
    }

    /// As soon as there is silence for it, if the thing is still there.
    pub fn remark_on_what_was_taken(&mut self) {
        if self.pack.unsaid.is_empty() || !self.may_remark() {
            return;
        }
        let thing = self.pack.unsaid.remove(0);
        let line = match thing {
            Thing::Extinguisher => 0,
            Thing::Fuse => 1,
            Thing::Coffee => 2,
            Thing::Key => 3,
            Thing::Mug | Thing::Stapler => return,
        };
        if self.pack.slots.iter().flatten().any(|carried| carried.thing == thing) {
            self.chat(Speaker::Leo, LEO_THINGS, line)
        }
    }

    /// The slot goes to the hand; the one that is already there goes back to the bag.
    pub fn choose_slot(&mut self, slot: usize) {
        self.pack.drinking = 0.0;
        self.pack.hand = if self.pack.hand == Some(slot) || self.pack.slots[slot].is_none() { None } else { Some(slot) };
        self.put_phone_away();
        self.sting(S_PICKUP, -12.0)
    }

    /// On the floor beside the player, where it can be taken again.
    pub fn put_down(&mut self, slot: usize) {
        let ahead = forward_of(self.player.yaw);
        let Some(Carried { thing, charge }) = self.drop_from_slot(slot) else { return };
        let from = self.player.at.add(v3(0.0, 0.3, 0.0));
        let to = from.add(ahead.scale(0.55));
        let at = if line_clear(&self.solids, from, to, BLOCKS_BODY) { to } else { from };
        let at = self.within_reach(v3(at.x, 0.0, at.z));
        self.loose.push(LooseSpot { thing, at, yaw: degrees_of(self.player.yaw), thrown: false, charge });
        self.sting(S_PICKUP, -10.0);
        self.notice(&format!("{} no chão.", capital(thing.name())))
    }

    /// What the click does with the thing in the hand, once.
    fn use_held(&mut self) {
        match self.held() {
            Some(Thing::Mug | Thing::Stapler) => self.throw_carried(),
            Some(Thing::Coffee) if self.pack.drinking <= 0.0 => {
                self.pack.drinking = DRINK_SECONDS;
                self.sting(S_GULP, -4.0)
            }
            Some(Thing::Fuse) => self.notice("O fusível vai num disjuntor: chegue perto e use [E]."),
            Some(Thing::Key) => self.notice("A chave vai numa porta trancada: chegue perto e use [E]."),
            _ => {}
        }
    }

    /// Before everything else the player does. With the bag open the hands are busy and the feet stand
    /// still, but the floor does not wait. Returns what is left to do.
    pub fn tick_pack(&mut self, delta: f32, mut c: Controls) -> Controls {
        if c.pack_pressed && self.player.passage.is_none() {
            self.pack.is_open ^= true;
            self.pack.cursor = self.pack.hand.unwrap_or(0);
            self.put_phone_away();
            self.sting(S_STEP_PLAYER, -14.0)
        }
        if self.pack.is_open {
            self.browse_pack(c);
            c = Controls { crouch: c.crouch, ..Controls::default() }
        } else if let Some(slot) = c.slot_pressed {
            self.choose_slot(slot.min(PACK_SLOTS - 1))
        }
        let is_free = self.player.spot.is_none()
            && self.player.passage.is_none()
            && !self.player.handset.is_in_hand()
            && !self.login.is_open
            && !self.showdown.holds_gun();
        if is_free && c.fire_pressed {
            self.use_held()
        }
        if self.pack.drinking > 0.0 {
            self.tick_drinking(delta)
        }
        let sprays = is_free && c.fire_held && self.held() == Some(Thing::Extinguisher) && self.pack.raise > 0.7;
        self.tick_spray(delta, sprays);
        let wanted = if is_free { self.held() } else { None };
        let pack = &mut self.pack;
        if pack.shown != wanted {
            pack.raise = move_toward(pack.raise, 0.0, delta / LOWER_SECONDS);
            // Coffee turns into a mug without leaving the hand.
            if pack.raise <= 0.0 || (pack.shown == Some(Thing::Coffee) && wanted == Some(Thing::Mug)) {
                pack.shown = wanted
            }
        } else if wanted.is_some() {
            pack.raise = move_toward(pack.raise, 1.0, delta / RAISE_SECONDS)
        }
        c
    }

    fn browse_pack(&mut self, c: Controls) {
        let count = PACK_SLOTS as i32;
        self.pack.cursor = (self.pack.cursor as i32 + c.step).rem_euclid(count) as usize;
        if let Some(slot) = c.slot_pressed {
            self.pack.cursor = slot.min(PACK_SLOTS - 1)
        }
        if c.use_pressed || c.fire_pressed {
            let slot = self.pack.cursor;
            if self.pack.slots[slot].is_some() && self.pack.hand != Some(slot) {
                self.choose_slot(slot)
            }
            self.pack.is_open = false
        } else if c.throw_pressed && self.player.spot.is_none() {
            self.put_down(self.pack.cursor)
        }
    }

    fn tick_drinking(&mut self, delta: f32) {
        self.pack.drinking -= delta;
        if self.pack.drinking > 0.0 {
            return;
        }
        self.pack.drinking = 0.0;
        if let Some(Some(held)) = self.pack.hand.map(|slot| &mut self.pack.slots[slot]) {
            held.thing = Thing::Mug
        }
        let s = &mut self.player.stamina;
        s.amount = s.tuning.stamina_seconds;
        s.exhausted = false;
        self.notice("Fôlego de volta. A caneca vazia ainda serve para arremessar: [R].")
    }

    fn tick_spray(&mut self, delta: f32, sprays: bool) {
        for p in &mut self.pack.foam {
            p.age += delta;
            p.velocity = p.velocity.scale(1.0 - 1.8 * delta).add(v3(0.0, -1.2 * delta, 0.0));
            p.at = p.at.add(p.velocity.scale(delta));
            p.at.y = p.at.y.max(0.05)
        }
        self.pack.foam.retain(|p| p.age < 0.9);
        let Some(slot) = self.pack.hand.filter(|_| sprays) else {
            self.pack.is_spraying = false;
            return;
        };
        let Some(Some(held)) = self.pack.slots.get_mut(slot) else { return };
        if held.charge <= 0.0 {
            if !std::mem::replace(&mut self.pack.is_spraying, true) {
                self.sting(S_DENIED, -14.0);
                self.notice("Extintor vazio.")
            }
            return;
        }
        held.charge = (held.charge - delta / SPRAY_SECONDS).max(0.0);
        if !self.pack.is_spraying {
            self.pack.is_spraying = true;
            self.pack.spray_clock = 0.0
        }
        let before = self.pack.spray_clock;
        self.pack.spray_clock += delta;
        let every = |seconds: f32| before == 0.0 || (before / seconds) as usize != ((before + delta) / seconds) as usize;
        let gaze = self.player.gaze();
        if every(0.4) {
            self.sound(S_SPRAY, self.eye().add(gaze.scale(0.5)), 0.0);
            self.make_noise(self.player.at, 5.0)
        }
        if every(0.05) && self.pack.foam.len() < PUFFS {
            let right = v3(-forward_of(self.player.yaw).z, 0.0, forward_of(self.player.yaw).x);
            let mut stray = || self.rng.range_f32(-0.6, 0.6);
            let stray = v3(stray(), stray(), stray());
            let at = self.eye().add(gaze.scale(0.6)).add(right.scale(0.14)).sub(v3(0.0, 0.14, 0.0));
            // At the foot of the flames, when there are any.
            let way = self.burning_ahead().map_or(gaze, |(_, foot)| foot.add(v3(0.0, 0.4, 0.0)).sub(at).normalize_or_zero());
            let velocity = way.scale(6.5).add(stray);
            self.pack.foam.push(Puff { at, velocity, age: 0.0 })
        }
        self.soak_fire(delta)
    }

    /// The nearest burning piece of the floor in front, and where to aim: where it begins, but never at the player's own feet.
    fn burning_ahead(&self) -> Option<(usize, Vec3)> {
        let (from, ahead) = (self.player.at, forward_of(self.player.yaw));
        let is_clear = |at: Vec3| line_clear(&self.solids, from.add(Vec3::Y), at.add(Vec3::Y), BLOCKS_WALKER);
        let fire = self.fire.as_ref()?;
        let steps = (SPRAY_REACH / 0.4) as usize;
        let mut points = (0..=steps).map(|i| from.add(ahead.scale(i as f32 * 0.4)));
        let (i, at) =
            points.find_map(|at| fire.piece_at(at).filter(|i| fire.strength(*i) > 0.0 && is_clear(at)).map(|i| (i, at)))?;
        Some((i, from.add(ahead.scale(flat_distance(from, at).max(2.6)))))
    }

    fn soak_fire(&mut self, delta: f32) {
        let Some((i, _)) = self.burning_ahead() else { return };
        let Some(fire) = &mut self.fire else { return };
        fire.pieces[i].soaked += delta / SOAK_SECONDS;
        if fire.pieces[i].soaked < 1.0 {
            return;
        }
        fire.pieces[i].soaked = 0.0;
        fire.pieces[i].starts = fire.age + KINDLING + QUENCHED_SECONDS;
        let opens = fire.blocked == Some(i);
        if opens {
            fire.blocked = None
        }
        self.notice(if opens { "Caminho aberto! Passe logo: o fogo volta." } else { "Trecho apagado. O fogo volta logo." })
    }

    // --- The key
    /// Whether the door asks for the key from the side the player is on.
    pub fn is_key_needed(&self, i: usize) -> bool {
        let d = &self.doors[i];
        d.needs_key && !d.is_open && d.side_of(self.player.at) != d.inside
    }

    /// The rooms still locked for a player outside.
    #[cfg(test)]
    pub fn is_shut_away(&self, at: Vec3) -> bool {
        let zone = zone_of(at);
        KEY_DOORS.iter().any(|(door, room)| zone == Some(*room) && self.doors[*door].needs_key && !self.doors[*door].is_open)
    }

    /// Locks the rooms, and leaves only one key on the floor.
    pub fn lock_rooms(&mut self, seed: usize) {
        for (i, room) in KEY_DOORS {
            let a = ZONES[room].area;
            let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
            self.doors[i].needs_key = true;
            self.doors[i].inside = self.doors[i].side_of(middle);
        }
        let keys = self.loose.iter().filter(|l| l.thing == Thing::Key).count();
        let chosen = Rng::seeded(seed as u64 * 7 + 91).below(keys.max(1));
        let mut seen = 0;
        self.loose.retain(|l| {
            let is_key = l.thing == Thing::Key;
            seen += usize::from(is_key);
            !is_key || seen == chosen + 1
        })
    }
}

fn degrees_of(yaw: f32) -> f32 {
    yaw * 180.0 / PI
}

impl Plan {
    /// The new things. The keys are places for the only one of each match.
    pub fn useful_things(&mut self) {
        for (thing, x, y, z) in [
            (Thing::Extinguisher, 6.4, 0.0, -47.0),
            (Thing::Extinguisher, -13.6, 0.0, -67.6),
            (Thing::Extinguisher, 15.3, 0.0, -9.2),
            (Thing::Fuse, 12.4, 0.87, -7.75),
            (Thing::Fuse, -8.0, 0.77, -90.0),
            (Thing::Fuse, -23.2, 0.77, -73.4),
            (Thing::Coffee, -4.6, 0.77, -106.0),
            (Thing::Coffee, -4.0, 0.77, -51.8),
            (Thing::Coffee, -9.4, 0.77, -90.0),
            (Thing::Key, 12.1, 0.77, -32.0),
            (Thing::Key, 0.75, 0.77, -57.5),
            (Thing::Key, -22.4, 0.77, -103.8),
            (Thing::Key, 0.2, 0.77, -92.0),
        ] {
            self.loose.push(LooseSpot { thing, at: v3(x, y, z), yaw: x * 40.0, thrown: false, charge: 1.0 })
        }
    }
}

const CHINA_BLUE: Look = Look { tint: v3(0.35, 0.5, 0.85), glow: WHITE, energy: 0.03, ..PAINT };
const SAFETY_RED: Look = Look { tint: v3(0.85, 0.08, 0.06), glow: WHITE, energy: 0.05, ..PAINT };

impl Mesh {
    /// Resting where it stands, around the origin.
    pub fn thing_of(&mut self, thing: Thing) {
        match thing {
            Thing::Mug => self.mug(HERE),
            Thing::Stapler => self.stapler(HERE),
            Thing::Coffee => {
                self.turned(HERE, &[(0.042, 0.0), (0.05, 0.012), (0.052, 0.12), (0.045, 0.12), (0.043, 0.1)], 12, CHINA_BLUE);
                self.turned(HERE, &[(0.045, 0.106), (0.001, 0.107)], 12, stuff(T_PLAIN, v3(0.42, 0.2, 0.08), 1.0));
                let handle = [(0.048, 0.1, 0.0), (0.085, 0.095, 0.0), (0.09, 0.05, 0.0), (0.048, 0.03, 0.0)];
                self.wire(HERE, &handle, 0.008, 6, CHINA_BLUE)
            }
            Thing::Extinguisher => {
                let body = [(0.066, 0.0), (0.072, 0.02), (0.072, 0.33), (0.055, 0.385), (0.024, 0.41), (0.02, 0.44)];
                self.turned(HERE, &body, 14, SAFETY_RED);
                self.turned(HERE, &[(0.0735, 0.13), (0.0735, 0.25)], 14, stuff(T_PLAIN, v3(0.95, 0.92, 0.8), 2.0));
                self.box_of(HERE, v3(0.03, 0.03, 0.05), v3(0.0, 0.45, 0.0), IRON);
                self.block(HERE, v3(0.022, 0.012, 0.15), v3(0.0, 0.462, 0.05), WHITE, IRON, v3(-6.0, 0.0, 0.0));
                self.block(HERE, v3(0.022, 0.01, 0.15), v3(0.0, 0.5, 0.05), v3(0.9, 0.1, 0.08), PAINT, v3(-18.0, 0.0, 0.0));
                let hose = [(0.0, 0.45, -0.02), (-0.05, 0.44, -0.07), (-0.095, 0.34, -0.05), (-0.1, 0.2, -0.02)];
                self.wire(HERE, &hose, 0.011, 6, PLASTIC_DARK);
                let horn = placed(v3(-0.1, 0.1, -0.02), NO_TURN);
                self.turned(horn, &[(0.026, 0.0), (0.012, 0.1), (0.001, 0.101)], 10, PLASTIC_DARK)
            }
            Thing::Fuse => {
                let glass = Look { tint: v3(0.95, 0.85, 0.6), glow: WHITE, energy: 0.12, ..PAINT };
                self.turned(HERE, &[(0.017, 0.02), (0.017, 0.085)], 10, glass);
                for y in [0.0, 0.08] {
                    self.turned(HERE, &[(0.001, y), (0.021, y), (0.021, y + 0.027), (0.001, y + 0.027)], 10, METAL)
                }
            }
            Thing::Key => {
                let brass = Look { tint: v3(1.0, 0.72, 0.25), glow: WHITE, energy: 0.08, ..METAL };
                self.wire(
                    HERE,
                    &[(0.0, 0.006, 0.03), (0.026, 0.006, 0.055), (0.0, 0.006, 0.08), (-0.026, 0.006, 0.055), (0.0, 0.006, 0.03)],
                    0.006,
                    6,
                    brass,
                );
                self.box_of(HERE, v3(0.011, 0.009, 0.1), v3(0.0, 0.006, -0.02), brass);
                self.box_of(HERE, v3(0.024, 0.008, 0.012), v3(0.012, 0.006, -0.06), brass);
                self.box_of(HERE, v3(0.018, 0.008, 0.01), v3(0.01, 0.006, -0.04), brass);
                self.block(HERE, v3(0.05, 0.004, 0.075), v3(-0.03, 0.003, 0.12), v3(0.9, 0.2, 0.15), PAINT, v3(0.0, 25.0, 0.0))
            }
        }
    }

    /// One unit across, to be stretched.
    pub fn puff(&mut self) {
        self.ball(HERE, v3(0.5, 0.5, 0.5), 7, Look { tint: v3(1.0, 1.0, 1.0), glow: WHITE, energy: 0.1, ..PAINT })
    }
}
