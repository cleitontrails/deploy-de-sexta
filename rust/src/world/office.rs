//! One attempt at the slice: the floor, the player and Daniel, without window, sound or GPU.
//! Whatever has to be shown or heard comes out as cues.

use crate::prelude::*;

pub enum Cue {
    Sound {
        id: usize,
        at: Option<Vec3>,
        db: f32,
        pitch: f32,
    },
    /// Comes from Daniel, wherever he is.
    Voice {
        line: usize,
        subtitle: bool,
    },
    /// Comes from one of the colleagues, wherever he is.
    Speech {
        who: Who,
        line: usize,
        subtitle: bool,
    },
    /// Michel, on the loudspeaker; always with a subtitle.
    Shout {
        line: usize,
        at: Vec3,
    },
    /// Goes on while it is asked for at every step.
    Keep {
        id: usize,
        at: Vec3,
        db: f32,
    },
    Stop(usize),
    Message {
        sender: String,
        text: String,
    },
    Notice(String),
    Vibrate,
    Caught(Reason),
    Escaped,
    /// Daniel fell.
    Won,
}

pub struct Door {
    pub spot: DoorSpot,
    /// Its box among the solids.
    pub solid: usize,
    pub is_open: bool,
    pub angle: f32,
    pub close_left: f32,
    /// By Ben Hur's contract, from outside only.
    pub locked: bool,
    /// The side of the locked room.
    pub inside: f32,
    /// While Ben Hur holds it shut.
    pub held_left: f32,
    /// Shut in his face by the player, who can still open it.
    pub is_slammed: bool,
    /// Until its latch takes another slam.
    pub latch_left: f32,
    /// Degrees per second of the leaf.
    pub speed: f32,
    /// The side by which the player entered the doorway.
    pub entered: Option<f32>,
}

/// Somebody still at a desk, or standing in a trance.
#[derive(Clone, Copy)]
pub struct Coworker {
    pub who: Who,
    pub solid: usize,
    pub is_here: bool,
}

/// What is left for later.
pub enum Later {
    Send { sender: String, text: String },
    Vent,
    ToExit,
}

pub struct Lamp {
    pub spot: LampSpot,
    pub level: f32,
    pub burst: usize,
    pub interference: f32,
}

/// A hiding place; the front of the lockers opens when Daniel looks inside.
pub struct Hideout {
    pub place: HidingPlace,
    pub front: f32,
    pub open_left: f32,
}

pub struct Pickup {
    pub spot: ItemSpot,
    pub taken: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lock {
    Locked,
    Unlocking,
    Open,
}

#[derive(Clone, Copy)]
pub struct Exit {
    pub lock: Lock,
    pub solid: usize,
    /// The failed deploy took the reader down; it comes back when the Manager arrives.
    pub reader_online: bool,
    /// False only without Daniel: then the time is enough.
    pub needs_approval: bool,
    pub approved: bool,
    pub unlock_left: f32,
    pub noise_left: f32,
    pub angle: f32,
}

#[derive(Clone, Copy)]
pub struct Elevator {
    pub solid: usize,
    pub hold_left: f32,
    pub ratio: f32,
}

/// What the player is pointing at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Door(usize),
    Place(usize),
    Item(usize),
    Reader,
    Terminal,
    Monitor,
    Totem,
    Switch(usize),
    Phone(usize),
    Coworker(Who),
    Loose(usize),
    Breaker(usize),
    Gun,
}

pub struct Office {
    pub tuning: SliceTuning,
    pub solids: Vec<Solid>,
    pub grid: NavGrid,
    pub doors: Vec<Door>,
    pub lamps: Vec<Lamp>,
    /// First the lockers and the closed desks, then every other desk.
    pub hideouts: Vec<Hideout>,
    /// How many of them are lockers or closed desks: the ones he looks into.
    pub closed_hideouts: usize,
    pub pickups: Vec<Pickup>,
    /// What can be thrown, what is in the hand and what is in the air.
    pub loose: Vec<LooseSpot>,
    pub carried: Option<Thing>,
    pub flight: Option<Flight>,
    /// One for each of the `SECTORS`.
    pub breakers: [Breaker; SECTORS.len()],
    pub showdown: Showdown,
    pub exit: Exit,
    pub elevator: Elevator,
    pub player: Player,
    pub daniel: Daniel,
    pub director: TensionDirector,
    pub mission: Mission,
    pub colleagues: Colleagues,
    pub companion: Companion,
    pub evacuees: Vec<Evacuee>,
    pub balloons: Vec<Balloons>,
    pub coworkers: Vec<Coworker>,
    pub covers: Vec<Stand>,
    pub later: Vec<(f32, Later)>,
    pub with_daniel: bool,
    /// The rollback, heard by Daniel as soon as he arrives.
    pub pending_noise: Option<Vec3>,
    /// Everybody saved: he keeps to the exit, except while something called him away.
    pub last_stretch: bool,
    pub opening_left: f32,
    pub was_guarding: bool,
    pub bright_noticed: bool,
    pub rng: Rng,
    pub cues: Vec<Cue>,
    pub elapsed: f32,
    /// 0..1: how close and how dangerous Daniel is.
    pub tension: f32,
    pub running: bool,
    pub arrival_time: f32,
    pub announced: bool,
    pub arrived: bool,
    pub intro_sent: usize,
    pub heartbeat_left: f32,
    pub lamp_clock: f32,
}

pub const EXIT_ZONE: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -47.1 };
pub const LAMP_STEP: f32 = 0.071428575;

impl Office {
    pub fn new(plan: &Plan, seed: usize) -> Office {
        let mut solids = plan.solids.clone();
        let mut doors: Vec<Door> = Vec::new();
        for spot in &plan.doors {
            let mut leaf = Solid::turned(
                spot.at,
                radians(spot.yaw),
                v3(0.0, DOOR_HEIGHT * 0.5, 0.0),
                v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.05),
                ON_DOORS,
            );
            if spot.starts_open {
                leaf.layer = 0;
            }
            doors.push(Door {
                spot: *spot,
                solid: solids.len(),
                is_open: spot.starts_open,
                angle: if spot.starts_open { spot.open_degrees } else { 0.0 },
                close_left: 0.0,
                locked: false,
                inside: 0.0,
                held_left: 0.0,
                is_slammed: false,
                latch_left: 0.0,
                speed: 213.0,
                entered: None,
            });
            solids.push(leaf)
        }
        let exit = Exit {
            solid: solids.len(),
            lock: Lock::Locked,
            reader_online: false,
            needs_approval: true,
            approved: false,
            unlock_left: 0.0,
            noise_left: 0.0,
            angle: 0.0,
        };
        solids.push(Solid::centered(
            EXIT_AT.add(v3(0.0, DOOR_HEIGHT * 0.5, 0.0)),
            v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.07),
            ON_DOORS,
        ));
        let elevator = Elevator { solid: solids.len(), hold_left: 0.0, ratio: 0.0 };
        for _ in 0..2 {
            solids.push(Solid::centered(ELEVATOR_AT, v3(0.7, DOOR_HEIGHT, 0.05), ON_DOORS))
        }
        let mut coworkers: Vec<Coworker> = Vec::new();
        for who in EVERYBODY {
            coworkers.push(Coworker { who, solid: solids.len(), is_here: true });
            solids.push(who.body_box(0.5, 0.44, ON_WORLD))
        }
        let tuning = SliceTuning::default();
        let grid = plan.navigation();
        let desks = open_desks(&plan.covers, &grid);
        let places = plan.places.iter().chain(&desks);
        let mut o = Office {
            solids,
            doors,
            lamps: plan
                .lamps
                .iter()
                .map(|spot| Lamp {
                    spot: *spot,
                    level: if spot.condition == Condition::Dead { 0.0 } else { 1.0 },
                    burst: 0,
                    interference: 0.0,
                })
                .collect::<Vec<_>>(),
            hideouts: places.map(|place| Hideout { place: *place, front: 0.0, open_left: 0.0 }).collect::<Vec<_>>(),
            closed_hideouts: plan.places.len(),
            grid,
            loose: plan.loose.clone(),
            carried: None,
            flight: None,
            breakers: Default::default(),
            showdown: Showdown::default(),
            pickups: plan.items.iter().map(|spot| Pickup { spot: *spot, taken: false }).collect::<Vec<_>>(),
            exit,
            elevator,
            player: Player::new(player_start()),
            daniel: Daniel::new(seed, plan.places.iter().map(|place| place.entrance).collect::<Vec<_>>()),
            evacuees: OTHERS
                .iter()
                .map(|who| Evacuee {
                    who: *who,
                    state: Leaving::Away,
                    body: Walker::default(),
                    pose: BodyPose::default(),
                    greeted: false,
                })
                .collect::<Vec<_>>(),
            coworkers,
            covers: plan.covers.clone(),
            balloons: plan.balloons.clone(),
            rng: Rng::seeded((seed + 17).try_into().unwrap()),
            arrival_time: tuning.arrival_delay,
            intro_sent: 0,
            tuning: SliceTuning::default(),
            director: TensionDirector::default(),
            mission: Mission::default(),
            colleagues: Colleagues::default(),
            companion: Companion::default(),
            later: Vec::new(),
            with_daniel: true,
            pending_noise: None,
            last_stretch: false,
            opening_left: 0.0,
            was_guarding: false,
            bright_noticed: false,
            cues: Vec::new(),
            elapsed: 0.0,
            tension: 0.0,
            running: false,
            announced: false,
            arrived: false,
            heartbeat_left: 0.0,
            lamp_clock: 0.0,
        };
        o.place_elevator();
        o
    }
}

impl Who {
    /// The solid part of somebody in a trance, or the larger box to look at them.
    pub fn body_box(&self, width: f32, depth: f32, layer: u32) -> Solid {
        let stand = coworker_stand(*self);
        let tall: f32 = if self.is_seated() { 1.49 } else { 1.83 };
        Solid::turned(stand.at, radians(stand.yaw), v3(0.0, tall * 0.5, 0.0), v3(width, tall, depth), layer)
    }
}

impl Office {
    /// The floor alone, for the tests of what does not depend on Daniel.
    pub fn without_daniel(&mut self) {
        self.with_daniel = false;
        self.exit.reader_online = true;
        self.exit.needs_approval = false;
    }

    pub fn begin(&mut self) {
        self.running = true;
    }

    /// Advances the whole floor by one step.
    pub fn tick(&mut self, delta: f32, controls: Controls) {
        if !self.running {
            return;
        }
        self.elapsed += delta;
        self.tick_player(delta, controls);
        self.tick_messages();
        self.tick_arrival();
        self.tick_later();
        self.tick_doors(delta);
        self.tick_flight(delta);
        self.tick_breakers(delta);
        self.tick_hideouts(delta);
        self.tick_elevator(delta);
        self.tick_colleagues(delta);
        self.tick_companion(delta);
        self.tick_evacuees(delta);
        self.tick_exit(delta);
        self.tick_bright_room();
        if self.running {
            self.tick_showdown(delta)
        }
        if self.running {
            self.tick_daniel(delta)
        }
        self.tick_tension(delta);
        self.tick_last_stretch(delta);
        for b in &mut self.balloons {
            b.tick(delta)
        }
        self.tick_lamps(delta)
    }

    pub fn sound(&mut self, id: usize, at: Vec3, db: f32) {
        self.cues.push(Cue::Sound { id, at: Some(at), db, pitch: 1.0 })
    }

    /// Played inside the player's head.
    pub fn sting(&mut self, id: usize, db: f32) {
        self.cues.push(Cue::Sound { id, at: None, db, pitch: 1.0 })
    }

    pub fn send(&mut self, sender: &str, text: &str) {
        self.sting(S_PHONE, -5.0);
        self.cues.push(Cue::Message { sender: sender.to_string(), text: text.to_string() })
    }

    pub fn notice(&mut self, text: &str) {
        self.cues.push(Cue::Notice(text.to_string()))
    }

    pub fn tick_messages(&mut self) {
        if self.intro_sent == 0 && self.elapsed >= self.tuning.intro_message_delay {
            self.intro_sent = 1;
            self.send(
                "CI/CD",
                &format!(
                    "Deploy do {} FALHOU. {} travou na mesa dele, no meio do andar.",
                    names().deploy_system,
                    names().coworkers[3]
                ),
            )
        } else if self.intro_sent == 1 && self.elapsed >= self.tuning.intro_message_delay + self.tuning.message_seconds + 1.0 {
            self.intro_sent = 2;
            self.send(
                "Portaria",
                &format!("Saída e servidores: só com crachá. O seu ficou na sala do {}, perto do elevador.", names().manager),
            )
        }
    }

    pub fn tick_arrival(&mut self) {
        if !self.with_daniel || self.arrived || self.elapsed < self.arrival_time {
            return;
        }
        if !self.announced {
            self.announced = true;
            self.arrival_time = self.elapsed + self.tuning.elevator_lead;
            self.send(&names().meetings, &format!("{} convocou você. Agora.", names().manager));
            self.sound(S_ELEVATOR, ELEVATOR_AT.add(v3(0.0, 1.5, 0.0)), 4.0)
        } else {
            self.elevator.hold_left = 7.1;
            self.summon(MANAGER_ENTRY, 0.0)
        }
    }

    /// Puts Daniel on the floor. Also used by the tests and by the screenshots.
    pub fn summon(&mut self, at: Vec3, yaw: f32) {
        self.announced = true;
        self.arrived = true;
        self.exit.reader_online = true;
        self.daniel.appear(at, yaw);
        self.daniel.region_center = self.director.region_of(self.player.at);
        self.on_daniel_step();
        if let Some(noise) = self.pending_noise {
            self.make_noise(noise, self.tuning.rollback_noise_radius * 2.0);
            self.pending_noise = None;
        }
    }

    pub fn after(&mut self, seconds: f32, what: Later) {
        self.later.push((self.elapsed + seconds, what))
    }

    pub fn tick_later(&mut self) {
        let waiting = std::mem::take(&mut self.later);
        for entry in waiting {
            if self.elapsed < entry.0 {
                self.later.push(entry);
                continue;
            }
            match entry.1 {
                Later::Send { sender, text } => self.send(&sender, &text),
                Later::Vent => self.vent(),
                Later::ToExit => self.send_to_exit(),
            }
        }
    }
}

impl Door {
    // --- Doors
    /// The position seen from the door: x along it, z across it.
    pub fn local(&self, p: Vec3) -> Vec3 {
        turn_y(p.sub(self.spot.at), -radians(self.spot.yaw))
    }

    pub fn has_in_doorway(&self, p: Vec3) -> bool {
        let q = self.local(p);
        q.x.abs() < 0.88 && q.z.abs() < 0.53
    }

    /// 1 or -1, by which side of the door the point is on.
    pub fn side_of(&self, p: Vec3) -> f32 {
        if self.local(p).z < 0.0 { -1.0 } else { 1.0 }
    }

    pub fn is_held(&self) -> bool {
        self.held_left > 0.0
    }
}

impl Office {
    pub fn is_doorway_clear(&self, i: usize) -> bool {
        let player_in = self.player.spot.is_none() && self.doors[i].has_in_doorway(self.player.at);
        !player_in && !(self.daniel.active && self.doors[i].has_in_doorway(self.daniel.at))
    }

    pub fn swing_door(&mut self, i: usize, open: bool) {
        self.doors[i].is_open = open;
        self.doors[i].speed = 96.0 / 0.45;
        let at = self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0));
        self.sound(if open { S_DOOR_OPEN } else { S_DOOR_CLOSE }, at, 0.0)
    }

    /// Without sound nor movement.
    #[cfg(test)]
    pub fn set_door(&mut self, i: usize, open: bool) {
        self.doors[i].is_open = open;
        self.doors[i].angle = if open { self.doors[i].spot.open_degrees } else { 0.0 };
        self.solids[self.doors[i].solid].layer = if open { 0 } else { ON_DOORS };
    }

    /// Neither Daniel nor the colleagues need a key.
    pub fn open_by_itself(&mut self, i: usize) {
        if self.doors[i].is_held() {
            return;
        }
        self.doors[i].close_left = 3.0;
        if !self.doors[i].is_open {
            self.swing_door(i, true)
        }
    }

    /// Closes as soon as nobody is in the way. `inside` is any point of the locked room.
    pub fn lock_door(&mut self, i: usize, inside: Vec3) {
        self.doors[i].locked = true;
        self.doors[i].inside = self.doors[i].side_of(inside);
        if self.doors[i].is_open {
            self.doors[i].close_left = 0.1;
        }
    }

    /// Slams it and keeps it shut. Changes nothing with somebody in the doorway.
    pub fn hold_door(&mut self, i: usize, seconds: f32) -> bool {
        if !self.is_doorway_clear(i) {
            return false;
        }
        self.doors[i].held_left = seconds;
        self.doors[i].close_left = 0.0;
        self.doors[i].is_slammed = false;
        self.doors[i].is_open = false;
        self.doors[i].speed = 96.0 / 0.12;
        // Solid at once: he must not slip through while the leaf still moves.
        self.solids[self.doors[i].solid].layer = ON_DOORS;
        self.sound(S_HELD, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 3.0);
        true
    }

    pub fn tick_doors(&mut self, delta: f32) {
        for i in 0..self.doors.len() {
            let wanted: f32 = if self.doors[i].is_open { self.doors[i].spot.open_degrees } else { 0.0 };
            self.doors[i].angle = move_toward(self.doors[i].angle, wanted, delta * self.doors[i].speed);
            self.doors[i].held_left = (self.doors[i].held_left - delta).max(0.0);
            self.doors[i].latch_left = (self.doors[i].latch_left - delta).max(0.0);
            self.watch_doorway(i);
            // Only the closed leaf collides, so that nobody gets stuck on a moving one.
            let solid = self.doors[i].solid;
            let shut = !self.doors[i].is_open && self.doors[i].angle == 0.0;
            if !shut {
                if !self.doors[i].is_held() {
                    self.solids[solid].layer = 0;
                }
            } else if self.solids[solid].layer == 0 && self.is_doorway_clear(i) {
                self.solids[solid].layer = ON_DOORS;
            }
            if self.doors[i].is_open && self.doors[i].close_left > 0.0 {
                self.doors[i].close_left -= delta;
                if self.doors[i].close_left <= 0.0 {
                    if self.is_doorway_clear(i) {
                        self.swing_door(i, false)
                    } else {
                        self.doors[i].close_left = 0.5;
                    }
                }
            }
        }
    }

    /// Notices when the player goes through.
    pub fn watch_doorway(&mut self, i: usize) {
        let side = self.doors[i].side_of(self.player.at);
        let within = self.player.spot.is_none() && self.doors[i].has_in_doorway(self.player.at);
        match self.doors[i].entered {
            None => {
                if within {
                    self.doors[i].entered = Some(side);
                }
            }
            Some(first) => {
                if within {
                    return;
                }
                self.doors[i].entered = None;
                if side != first {
                    self.on_door_crossed(i)
                }
            }
        }
    }

    pub fn refuse_door(&mut self, i: usize, why: &str) {
        self.sound(S_DOOR_LOCKED, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 0.0);
        self.notice(why)
    }

    pub fn use_door(&mut self, i: usize) {
        let side = self.doors[i].side_of(self.player.at);
        let is_open = self.doors[i].is_open;
        if self.doors[i].is_held() && !self.doors[i].is_slammed {
            self.refuse_door(i, &format!("{} ainda está segurando a porta.", names().coworkers[2]));
            return;
        }
        if self.doors[i].locked && !is_open && side != self.doors[i].inside {
            self.refuse_door(i, &format!("{}: sala trancada. Contrato de {} vencido.", names().access, names().coworkers[2]));
            return;
        }
        if self.doors[i].spot.needs_badge && !is_open && !self.player.has_badge && side < 0.0 {
            self.refuse_door(i, &format!("{}: só com crachá.", names().access));
            return;
        }
        // Leaving the locked room, it closes behind whoever left.
        self.doors[i].close_left = if self.doors[i].locked && !is_open { 3.0 } else { 0.0 };
        if is_open && !self.is_doorway_clear(i) {
            return;
        }
        self.doors[i].held_left = 0.0;
        self.swing_door(i, !is_open);
        self.make_noise(self.doors[i].spot.at, 4.5)
    }

    pub fn tick_hideouts(&mut self, delta: f32) {
        for h in &mut self.hideouts {
            h.open_left = (h.open_left - delta).max(0.0);
            h.front = move_toward(h.front, if h.open_left > 0.0 { -112.0 } else { 0.0 }, delta * 224.0);
        }
    }

    // --- Elevator and exit
    pub fn place_elevator(&mut self) {
        let x = 0.35 + 0.62 * self.elevator.ratio;
        let size = v3(0.7, DOOR_HEIGHT, 0.05);
        self.solids[self.elevator.solid] = Solid::centered(ELEVATOR_AT.add(v3(-x, DOOR_HEIGHT * 0.5, 0.0)), size, ON_DOORS);
        self.solids[self.elevator.solid + 1] = Solid::centered(ELEVATOR_AT.add(v3(x, DOOR_HEIGHT * 0.5, 0.0)), size, ON_DOORS);
    }

    /// Stays open while the player is in the cabin or in the doorway: there is no button inside.
    pub fn tick_elevator(&mut self, delta: f32) {
        self.elevator.hold_left -= delta;
        let inside = (self.player.at.x - ELEVATOR_AT.x).abs() < 1.0 && self.player.at.z > -0.3;
        let wanted: f32 = if self.elevator.hold_left > 0.0 || (inside && self.elevator.ratio > 0.0) { 1.0 } else { 0.0 };
        if self.elevator.ratio == wanted {
            return;
        }
        self.elevator.ratio = move_toward(self.elevator.ratio, wanted, delta / 1.1);
        self.place_elevator()
    }

    pub fn use_reader(&mut self) {
        let at = v3(EXIT_AT.x + 0.9, 1.2, EXIT_AT.z + 0.2);
        if !self.player.has_badge {
            self.sound(S_DENIED, at, -2.0);
            self.notice(&format!("{}: crachá não reconhecido.", names().access))
        } else if !self.exit.reader_online {
            self.sound(S_DENIED, at, -2.0);
            self.notice(&format!("{} fora do ar. Reiniciando após o deploy do {}...", names().access, names().deploy_system))
        } else if !self.is_companion_at_exit() {
            self.sound(S_DENIED, at, -2.0);
            self.notice(&format!(
                "{}: {} ainda consta no prédio. Só libera com os dois aqui.",
                names().access,
                names().coworkers[3]
            ))
        } else {
            self.exit.lock = Lock::Unlocking;
            self.exit.unlock_left = self.tuning.exit_unlock_seconds;
            self.sound(S_ALARM, at, 0.0);
            self.notice(&format!("{}: fora do horário. {} foi chamado para aprovar.", names().access, names().manager))
        }
    }

    pub fn is_companion_at_exit(&self) -> bool {
        self.companion.is_near(EXIT_AT, self.tuning.exit_companion_distance)
    }

    /// Somebody else is back in the system: whatever was approved, or on the way to be, no longer
    /// counts. The reader works from the first moment, so there is always a way out. False if it was
    /// locked.
    pub fn relock_exit(&mut self) -> bool {
        // Nor with the gun already in the hand: the exit is the way out of that fight.
        if self.exit.lock == Lock::Locked || self.showdown.stage != Stage::Peace {
            return false;
        }
        self.exit.lock = Lock::Locked;
        self.exit.approved = false;
        self.exit.unlock_left = 0.0;
        self.exit.noise_left = 0.0;
        self.solids[self.exit.solid].layer = ON_DOORS;
        self.cues.push(Cue::Stop(S_ALARM));
        self.call_back();
        true
    }

    /// The badge is not enough after hours: the reader calls Daniel, loudly, and only opens after he
    /// has been there.
    pub fn tick_exit(&mut self, delta: f32) {
        if self.exit.lock == Lock::Open {
            self.exit.angle = move_toward(self.exit.angle, 100.0, delta * 166.0);
            let out = (self.player.at.x - EXIT_AT.x).abs() < 0.9 && self.player.at.z < EXIT_AT.z - 0.4;
            if out && !self.showdown.has_fallen() && self.is_companion_at_exit() && self.mission.escape() {
                self.running = false;
                self.cues.push(Cue::Escaped)
            }
            return;
        }
        self.exit.angle = move_toward(self.exit.angle, 0.0, delta * 166.0);
        if self.exit.lock != Lock::Unlocking {
            return;
        }
        if self.exit.needs_approval && !self.exit.approved {
            let d = self.daniel.at;
            if self.daniel.active && (d.x - EXIT_ZONE.x).abs() < 1.5 && (d.z - EXIT_ZONE.z).abs() < 1.1 {
                self.exit.approved = true;
                self.exit.unlock_left = self.exit.unlock_left.max(self.tuning.exit_open_delay);
                self.cues.push(Cue::Stop(S_ALARM));
                self.notice(&format!("{}: {} aprovou. Abrindo...", names().access, names().manager))
            } else {
                self.exit.noise_left -= delta;
                if self.exit.noise_left <= 0.0 {
                    self.exit.noise_left = self.tuning.exit_noise_interval;
                    self.make_noise(EXIT_ZONE, self.tuning.exit_noise_radius)
                }
            }
        }
        self.exit.unlock_left -= delta;
        if self.exit.unlock_left <= 0.0 && (self.exit.approved || !self.exit.needs_approval) {
            self.cues.push(Cue::Stop(S_ALARM));
            self.exit.lock = Lock::Open;
            self.solids[self.exit.solid].layer = 0;
            self.evacuate();
            self.sound(S_EXIT_OPEN, EXIT_AT.add(v3(0.0, 1.2, 0.2)), 2.0);
            self.notice(&format!("{}: acesso liberado. Fugir... ou lutar?", names().access))
        }
    }

    // --- Atmosphere
    pub fn tick_tension(&mut self, delta: f32) {
        let mut distance: f32 = 1000.0;
        let mut chasing = false;
        let mut nearness: f32 = 0.0;
        if self.daniel.active {
            distance = self.daniel.at.distance(self.player.at);
            chasing = self.daniel.brain.mood == Mood::Chase;
            nearness = (1.0 - distance / self.tuning.tension_distance).clamp(0.0, 1.0);
            if self.daniel.is_occluded {
                nearness *= self.tuning.occluded_tension_factor;
            }
            if self.is_in_server_room() {
                nearness *= self.tuning.server_tension_factor;
            }
            self.consult_director(delta, nearness)
        }
        let wanted = if chasing { nearness.max(self.tuning.chase_tension) } else { nearness };
        let rate = if wanted > self.tension { self.tuning.tension_rise_per_second } else { self.tuning.tension_fall_per_second };
        self.tension = move_toward(self.tension, wanted, delta * rate);
        self.player.interference =
            (self.tuning.flashlight_interference - distance / self.tuning.flicker_distance).clamp(0.0, 1.0);
        self.heartbeat_left -= delta;
        if self.tension > 0.08 && self.heartbeat_left <= 0.0 {
            self.heartbeat_left = self.tuning.heartbeat_slow.lerp(self.tuning.heartbeat_fast, self.tension);
            self.sting(S_HEARTBEAT, -24.0 + 24.0 * self.tension)
        }
    }

    /// Daniel only learns a region and a direction from here, never a position.
    pub fn consult_director(&mut self, delta: f32, nearness: f32) {
        let phase = self.director.phase;
        self.director.tick(delta, nearness, self.daniel.brain.is_hunting());
        if self.director.phase != phase {
            self.director_changed()
        }
        self.daniel.region_center = self.director.region_of(self.player.at);
        let pull = self.director.pull();
        if pull != self.daniel.pull {
            self.daniel.pull = pull;
            if pull != Pull::Free {
                self.daniel.replan()
            }
        }
    }

    /// Another phase counts at once.
    pub fn director_changed(&mut self) {
        self.daniel.pull = self.director.pull();
        if self.daniel.active {
            self.daniel.replan()
        }
    }

    /// The racks drown his steps and his voice, except for whoever hides in the locker: from there one
    /// has to hear him leave.
    pub fn is_in_server_room(&self) -> bool {
        self.player.spot.is_none() && SERVERS.holds(self.player.at)
    }

    /// Of his steps and his voice, by what is between him and the player.
    pub fn daniel_volume_db(&self) -> f32 {
        let wall = if self.daniel.is_occluded { self.daniel.tuning.occluded_volume_db } else { 0.0 };
        if self.is_in_server_room() { wall + self.tuning.server_mask_db } else { wall }
    }

    /// Only once the systems are back: before that, its lamp is failing like all the others.
    pub fn tick_bright_room(&mut self) {
        self.player.lit =
            self.colleagues.roster.is_online() && self.player.spot.is_none() && PANTRY.holds(self.player.at) && !self.player.dark;
        if self.player.lit && !self.bright_noticed {
            self.bright_noticed = true;
            self.notice("Claro demais aqui. Dá para ver você de longe.")
        }
    }

    /// A sign for the player, if it reaches them.
    pub fn give_sign(&mut self, reach: f32) {
        let factor = if self.daniel.is_occluded || self.is_in_server_room() { self.director.tuning.muffled_factor } else { 1.0 };
        if self.daniel.at.distance(self.player.at) <= reach * factor {
            self.director.notice_sign()
        }
    }

    /// Lamps answer to each step he takes, before he is in sight.
    pub fn on_daniel_step(&mut self) {
        self.give_sign(self.director.tuning.step_sign_distance);
        let at = self.daniel.at;
        self.warn_player(at);
        for lamp in &mut self.lamps {
            lamp.interference =
                (self.tuning.lamp_interference - lamp.spot.at.distance(at) / self.tuning.flicker_distance).clamp(0.0, 1.0);
        }
        for b in &mut self.balloons {
            let gap = flat_distance(b.at, at);
            if gap < self.tuning.balloon_distance {
                b.disturb(1.2 - gap / self.tuning.balloon_distance)
            }
        }
    }

    pub fn crackle(&mut self, at: Vec3) {
        let pitch = self.rng.range_f32(0.85, 1.2);
        self.cues.push(Cue::Sound { id: S_CRACKLE, at: Some(at), db: -8.0, pitch })
    }

    /// Flickers when faulty and, whatever its condition, when Daniel is near.
    pub fn tick_lamps(&mut self, delta: f32) {
        self.lamp_clock += delta;
        if self.lamp_clock < LAMP_STEP {
            return;
        }
        self.lamp_clock -= LAMP_STEP;
        for i in 0..self.lamps.len() {
            let near = self.lamps[i].interference;
            let at = self.lamps[i].spot.at;
            if self.is_dark_at(at) {
                self.lamps[i].level = 0.0;
                continue;
            }
            if self.lamps[i].spot.condition == Condition::Dead {
                // Even dead tubes spark when he walks under them.
                let spark = near > 0.55 && self.rng.unit_f32() < near * 0.22;
                self.lamps[i].level = if spark { self.rng.range_f32(0.15, 0.5) } else { 0.0 };
                if spark {
                    self.crackle(at)
                }
                continue;
            }
            let mut chance = near * 0.45;
            if self.lamps[i].spot.condition == Condition::Faulty {
                chance = chance.max(0.05);
            }
            if self.lamps[i].burst == 0 && self.rng.unit_f32() < chance {
                self.lamps[i].burst = self.rng.range(2, 8);
                self.crackle(at)
            }
            if self.lamps[i].burst > 0 {
                self.lamps[i].burst -= 1;
                self.lamps[i].level = if self.rng.unit_f32() < 0.6 { self.rng.range_f32(0.0, 0.9) } else { 0.0 };
            } else {
                self.lamps[i].level = 1.0;
            }
        }
    }
}
