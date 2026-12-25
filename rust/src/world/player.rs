//! The player's body: walks, runs, crouches, hides and carries a weak flashlight.

use crate::prelude::*;

/// What the player asked for in one step. The turns are in radians.
#[derive(Clone, Copy)]
pub struct Controls {
    /// 1 to the right and 1 forward.
    pub right: f32,
    pub ahead: f32,
    pub run: bool,
    pub crouch: bool,
    pub use_pressed: bool,
    pub use_held: bool,
    pub light_pressed: bool,
    pub throw_pressed: bool,
    /// Shoots with the gun; without it, throws.
    pub fire_pressed: bool,
    pub slam_pressed: bool,
    pub turn: f32,
    pub tilt: f32,
}

impl Default for Controls {
    fn default() -> Controls {
        Controls {
            right: 0.0,
            ahead: 0.0,
            run: false,
            crouch: false,
            use_pressed: false,
            use_held: false,
            light_pressed: false,
            throw_pressed: false,
            fire_pressed: false,
            slam_pressed: false,
            turn: 0.0,
            tilt: 0.0,
        }
    }
}

pub struct Player {
    pub tuning: PlayerTuning,
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub velocity: Vec3,
    pub height: f32,
    pub crouching: bool,
    pub running: bool,
    pub stamina: Stamina,
    pub battery: Battery,
    pub has_badge: bool,
    /// Seconds left of Gabriel's strong light, whether it is the one lit, and whether it has
    /// already been lit once.
    pub spare_light: f32,
    pub spare_on: bool,
    pub spare_announced: bool,
    /// Standing in the one bright room.
    pub lit: bool,
    /// Where a breaker put the lights out.
    pub dark: bool,
    /// Already told how far the flashlight is seen from.
    pub light_announced: bool,
    /// The hiding place the player is in.
    pub spot: Option<usize>,
    /// 0..1: the flashlight fails when Daniel is near.
    pub interference: f32,
    pub flicker: f32,
    pub flicker_left: f32,
    pub step_left: f32,
    pub bob: f32,
    pub breath_left: f32,
}

impl Player {
    pub fn new(at: Vec3) -> Player {
        let tuning = PlayerTuning::default();
        Player {
            at,
            stamina: Stamina::new(tuning),
            battery: Battery::new(tuning),
            tuning: PlayerTuning::default(),
            yaw: 0.0,
            pitch: 0.0,
            velocity: Vec3::ZERO,
            height: 1.7,
            crouching: false,
            running: false,
            has_badge: false,
            spare_light: 0.0,
            spare_on: false,
            spare_announced: false,
            lit: false,
            dark: false,
            light_announced: false,
            spot: None,
            interference: 0.0,
            flicker: 1.0,
            flicker_left: 0.0,
            step_left: 1.35,
            bob: 0.0,
            breath_left: 0.0,
        }
    }

    /// The direction of the view.
    pub fn gaze(&self) -> Vec3 {
        let flat = forward_of(self.yaw).scale(self.pitch.cos());
        v3(flat.x, self.pitch.sin(), flat.z)
    }

    /// Flicker included: 1 with a healthy battery, more with Gabriel's light, which never fails.
    pub fn light_level(&self) -> f32 {
        if self.is_spare_light_on() {
            return ColleagueTuning::default().spare_light_energy;
        }
        self.battery.brightness() * self.flicker
    }

    pub fn is_spare_light_on(&self) -> bool {
        self.spare_on && self.battery.is_on
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Danger {
    Low,
    Usual,
    High,
    /// He is coming to get the player.
    Found,
}

impl Office {
    pub fn eye(&self) -> Vec3 {
        if let Some(i) = self.player.spot {
            return self.hideouts[i].place.view;
        }
        self.player.at.add(v3(0.0, self.player.height - self.player.tuning.eye_offset, 0.0))
    }

    /// How far Daniel would see the player from right now, in metres.
    pub fn seen_from(&self) -> f32 {
        if let Some(i) = self.player.spot {
            return if self.hideouts[i].place.open { self.tuning.open_desk_sight } else { 0.0 };
        }
        let how = Exposure {
            chasing: self.daniel.active && self.daniel.brain.mood == Mood::Chase,
            flashlight_on: self.player.battery.is_on,
            crouching: self.player.crouching,
            lit: self.player.lit,
            dark: self.player.dark,
        };
        sight_range(self.daniel.tuning, how)
    }

    /// What the screen says about being seen, and how bad it is.
    pub fn exposure(&self) -> (String, Danger) {
        // He saw the player get in, and is coming to pull them out.
        if self.player.spot.is_some() && self.daniel.brain.hiding_place_known {
            return ("Ele sabe que você está aí: saia!".to_string(), Danger::Found);
        }
        let reach = self.seen_from();
        if reach <= 0.0 {
            return ("Escondido".to_string(), Danger::Low);
        }
        let danger = if reach > 9.0 {
            Danger::High
        } else if reach > 5.0 {
            Danger::Usual
        } else {
            Danger::Low
        };
        (format!("Visto a {reach:.0} m"), danger)
    }

    /// Daniel hears it if it reaches him.
    pub fn make_noise(&mut self, at: Vec3, radius: f32) {
        if !self.daniel.active || radius <= 0.0 {
            return;
        }
        let muffled = !line_clear(&self.solids, self.daniel.eye(), at.add(Vec3::Y), BLOCKS_BODY);
        if can_hear(self.daniel.tuning, self.daniel.at, at, radius, muffled) {
            self.daniel.noise = Some(at);
        }
    }

    pub fn tick_player(&mut self, delta: f32, c: Controls) {
        if self.player.is_spare_light_on() {
            self.tick_spare_light(delta)
        } else {
            let _ = self.player.battery.tick(delta);
        }
        self.turn_player(c.turn, c.tilt);
        if c.use_pressed {
            self.use_target(c.crouch)
        } else if c.use_held && self.player.spot.is_none() {
            self.hold_target(delta)
        }
        if self.player.spot.is_some() {
            let _ = self.player.stamina.tick(delta, false);
            if c.fire_pressed && self.showdown.is_on() {
                self.notice("Saia do esconderijo para atirar.")
            }
        } else {
            if c.light_pressed {
                self.press_flashlight()
            }
            if c.fire_pressed && self.showdown.is_on() {
                self.shoot()
            }
            if c.throw_pressed || (c.fire_pressed && !self.showdown.is_on()) {
                self.throw_carried()
            }
            if c.slam_pressed {
                self.slam_door()
            }
            self.move_player(delta, c)
        }
        self.player.breath_left -= delta;
        if (self.player.stamina.exhausted || self.player.stamina.ratio() < 0.3) && self.player.breath_left <= 0.0 {
            self.player.breath_left = 2.4;
            self.sting(S_BREATH, -6.0)
        }
        self.player.flicker_left -= delta;
        if self.player.flicker_left <= 0.0 {
            self.player.flicker_left = self.rng.range_f32(0.04, 0.14);
            let unstable = (self.player.interference * 0.5).max(if self.player.battery.is_low() { 0.25 } else { 0.0 });
            self.player.flicker = if self.rng.unit_f32() < unstable { self.rng.range_f32(0.1, 0.7) } else { 1.0 };
        }
    }

    /// Gabriel's light comes on even with the player's own already lit or out of battery.
    pub fn press_flashlight(&mut self) {
        let has_spare = self.player.spare_light > 0.0;
        if !self.player.battery.is_on || self.player.spare_on || !has_spare {
            self.player.battery.toggle(has_spare)
        }
        self.choose_light();
        self.sting(S_FLASHLIGHT, 0.0);
        if self.player.battery.is_on && !self.player.spare_on && !self.player.light_announced {
            self.player.light_announced = true;
            // Said only once, so it does not depend on how the player is right now.
            let reach =
                |crouching| sight_range(self.daniel.tuning, Exposure { flashlight_on: true, crouching, ..Default::default() });
            let (standing, low) = (reach(false), reach(true));
            let him = &names().manager;
            self.notice(&format!("Lanterna acesa: {him} vê você a {standing:.0} m; agachado, a {low:.0} m."))
        }
    }

    pub fn choose_light(&mut self) {
        self.player.spare_on = self.player.battery.is_on && self.player.spare_light > 0.0;
        if self.player.spare_on && !self.player.spare_announced {
            self.player.spare_announced = true;
            self.on_spare_light_started()
        }
    }

    pub fn tick_spare_light(&mut self, delta: f32) {
        self.player.spare_light = (self.player.spare_light - delta).max(0.0);
        if self.player.spare_light > 0.0 {
            return;
        }
        self.choose_light();
        self.sting(S_FLASHLIGHT, 0.0);
        self.on_spare_light_ended()
    }

    /// While hidden, the view only turns within the limits of the hiding place.
    pub fn turn_player(&mut self, turn: f32, tilt: f32) {
        let limit = radians(self.player.tuning.pitch_limit_degrees);
        self.player.yaw += turn;
        self.player.pitch = (self.player.pitch + tilt).clamp(-limit, limit);
        if let Some(i) = self.player.spot {
            let ahead = radians(self.hideouts[i].place.yaw + 180.0);
            let slack = radians(self.player.tuning.hidden_look_degrees);
            self.player.yaw = ahead + angle_difference(ahead, self.player.yaw).clamp(-slack, slack);
            self.player.pitch = self.player.pitch.clamp(-slack * 0.5, slack * 0.5);
        }
    }

    pub fn move_player(&mut self, delta: f32, c: Controls) {
        let tuning = self.player.tuning;
        self.player.crouching = c.crouch;
        self.player.running = self.player.stamina.tick(delta, c.run && !c.crouch && c.ahead > 0.0);
        let speed = if c.crouch {
            tuning.crouch_speed
        } else if self.player.running {
            tuning.run_speed
        } else {
            tuning.walk_speed
        };
        let ahead = forward_of(self.player.yaw);
        let mut wish = ahead.scale(c.ahead).add(v3(-ahead.z, 0.0, ahead.x).scale(c.right));
        if wish.length() > 1.0 {
            wish = wish.normalize_or_zero();
        }
        self.player.velocity = move_toward_flat(self.player.velocity, wish.scale(speed), tuning.acceleration * delta);
        let before = self.player.at;
        self.player.at =
            slide(&self.solids, before, self.player.velocity.scale(delta), tuning.radius, self.player.height, BLOCKS_BODY);
        let height = if c.crouch { tuning.crouch_height } else { tuning.stand_height };
        self.player.height = self.player.height.lerp(height, 1.0 - (-tuning.crouch_blend_speed * delta).exp());
        self.player_steps(flat_distance(before, self.player.at))
    }

    pub fn player_steps(&mut self, distance: f32) {
        let tuning = self.player.tuning;
        let stride = if self.player.running { tuning.run_step_distance } else { tuning.step_distance };
        self.player.bob += distance / stride * PI;
        self.player.step_left -= distance;
        if self.player.step_left > 0.0 {
            return;
        }
        self.player.step_left = stride;
        let radius = if self.player.crouching {
            tuning.crouch_noise
        } else if self.player.running {
            tuning.run_noise
        } else {
            tuning.walk_noise
        };
        let db: f32 = if self.player.crouching {
            -28.0
        } else if self.player.running {
            -4.0
        } else {
            -14.0
        };
        let pitch = self.rng.range_f32(0.92, 1.08);
        let at = self.player.at;
        self.cues.push(Cue::Sound { id: S_STEP_PLAYER + self.rng.below(3), at: None, db, pitch });
        self.make_noise(at, radius)
    }
}

// --- Using things
pub fn item_name(item: Item) -> String {
    match item {
        Item::Badge => "Pegar crachá".to_string(),
        Item::Batteries => "Pegar pilhas".to_string(),
        Item::Receipt => "Pegar nota fiscal".to_string(),
    }
}

impl Office {
    /// What is told about whoever is in a trance.
    pub fn coworker_line(&self, who: Who) -> String {
        let online = self.colleagues.roster.is_online();
        match who {
            Who::Expenses => format!("{} não responde.\nMas o cursor dele voltou a piscar.", names().coworkers[0]),
            Who::Meeting => {
                if online {
                    format!("{}: \"Só mais um ponto...\"\nO painel do telão fica no canto da sala.", names().coworkers[1])
                } else {
                    format!("{} não responde. O café esfriou.\nOs olhos dele seguem você. Ele ouve.", names().coworkers[1])
                }
            }
            Who::Contract => {
                if online {
                    format!("{}: \"Meu contrato venceu...\"\nO totem fica do outro lado do vidro.", names().coworkers[2])
                } else {
                    format!("{} travou de braços cruzados.\nUm dedo bate no braço: S.O.S.", names().coworkers[2])
                }
            }
            Who::Deploy => format!("[E] Sacudir {}", names().coworkers[3]),
        }
    }
}

pub fn hold_prompt(what: &str, progress: f32) -> String {
    if progress <= 0.0 { format!("[E] Segure: {what}") } else { format!("[E] Segure: {what} {}%", ((progress * 100.0) as usize)) }
}

impl Office {
    /// What E does right now, or nothing.
    pub fn prompt(&self) -> String {
        if self.player.spot.is_some() {
            return "[E] Sair (agachado, sem barulho)".to_string();
        }
        let Some(target) = self.target() else {
            return "".to_string();
        };
        match target {
            Target::Door(i) => {
                if self.doors[i].is_held() && !self.doors[i].is_slammed {
                    "[E] Porta segura".to_string()
                } else if self.doors[i].is_open {
                    "[E] Fechar porta".to_string()
                } else {
                    "[E] Abrir porta".to_string()
                }
            }
            Target::Place(i) => {
                if self.hideouts[i].place.open {
                    "[E] Entrar embaixo da mesa".to_string()
                } else if self.hideouts[i].place.low {
                    "[E] Esconder embaixo da mesa".to_string()
                } else {
                    "[E] Esconder no armário".to_string()
                }
            }
            Target::Item(i) => {
                let what = item_name(self.pickups[i].spot.item);
                format!("[E] {what}")
            }
            Target::Reader => "[E] Usar leitor".to_string(),
            Target::Terminal => hold_prompt(&format!("rollback do {}", names().deploy_system), self.colleagues.rollback),
            Target::Monitor => hold_prompt("anexar nota fiscal", self.colleagues.attachment),
            Target::Totem => hold_prompt(&format!("renovar {}", names().coworkers[2]), self.colleagues.renewal.progress),
            Target::Switch(i) => match i {
                0 => "[E] Desligar projetor 1".to_string(),
                1 => "[E] Desligar projetor 2".to_string(),
                _ => "[E] Desligar telão".to_string(),
            },
            Target::Phone(_) => {
                if self.colleagues.roster.help(Who::Meeting) == Help::Ready {
                    format!("[E] Chamar {} pelo ramal", names().coworkers[1])
                } else {
                    "Ramal mudo".to_string()
                }
            }
            Target::Coworker(who) => self.coworker_line(who),
            Target::Gun => format!("[E] Pegar a arma e enfrentar {}", names().manager),
            Target::Loose(i) => match self.carried {
                Some(thing) => format!("Mão ocupada: {}", thing.name()),
                None => format!("[E] Pegar {}", self.loose[i].thing.name()),
            },
            Target::Breaker(i) => {
                let b = self.breakers[i];
                if b.dark_left + b.rest_left > 0.0 {
                    "Disjuntor quente".to_string()
                } else {
                    format!("[E] Apagar as luzes: {}", SECTORS[i].name)
                }
            }
        }
    }

    /// What E takes for a locker or a closed desk: sticks out of its front.
    pub fn closed_hideout_box(&self, i: usize) -> Solid {
        let h = self.hideouts[i].place;
        let (center, size) = if h.low {
            (v3(0.0, 0.34, 0.14), v3(DESK_WIDTH - 0.1, 0.62, 0.8))
        } else {
            (v3(0.0, LOCKER_HEIGHT * 0.5, 0.08), v3(LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH))
        };
        Solid::turned(h.at, radians(h.yaw), center, size, 0)
    }

    /// The nearest thing within reach along the view, unless something solid comes first.
    pub fn target(&self) -> Option<Target> {
        let from = self.eye();
        let to = from.add(self.player.gaze().scale(self.player.tuning.use_reach));
        let mut best: Option<Target> = None;
        let mut nearest: f32 = 1.0;
        for s in &self.solids {
            if s.layer & BLOCKS_BODY != 0
                && let Some(t) = s.hit(from, to)
            {
                nearest = nearest.min(t);
            }
        }
        // The boxes to use stick out of the solid ones.
        nearest += 0.02;
        for i in 0..self.doors.len() {
            let d = self.doors[i].spot;
            let hinge = d.at.add(turn_y(v3(DOOR_WIDTH * -0.5, 0.0, 0.0), radians(d.yaw)));
            let leaf = Solid::turned(
                hinge,
                radians(d.yaw + self.doors[i].angle),
                v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0),
                v3(DOOR_WIDTH, DOOR_HEIGHT, 0.22),
                0,
            );
            if let Some(t) = leaf.hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Door(i));
            }
        }
        for i in 0..self.closed_hideouts {
            if let Some(t) = self.closed_hideout_box(i).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Place(i));
            }
        }
        for i in 0..self.pickups.len() {
            if self.pickups[i].taken {
                continue;
            }
            if let Some(t) =
                Solid::centered(self.pickups[i].spot.at.add(v3(0.0, 0.12, 0.0)), v3(0.55, 0.4, 0.55), 0).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Item(i));
            }
        }
        let reader = Solid::centered(EXIT_AT.add(v3(0.2, 1.0, 0.12)), v3(1.8, 2.0, 0.3), 0);
        if self.exit.lock == Lock::Locked
            && let Some(t) = reader.hit(from, to)
            && t < nearest
        {
            nearest = t;
            best = Some(Target::Reader);
        }
        for f in self.fixtures_to_use() {
            if let Some(t) = f.1.hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(f.0);
            }
        }
        for (i, l) in self.loose.iter().enumerate() {
            if l.at.distance(from) < self.player.tuning.use_reach + 0.5
                && let Some(t) = Solid::centered(l.at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Loose(i));
            }
        }
        for (i, s) in SECTORS.iter().enumerate() {
            if let Some(t) = s.breaker.case(v3(0.5, 0.75, 0.25), v3(0.0, 1.45, 0.1)).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Breaker(i));
            }
        }
        // Any desk will do, but only for whoever is already low; the chair is part of it.
        if best.is_none() && self.player.crouching {
            for i in self.closed_hideouts..self.hideouts.len() {
                let h = self.hideouts[i].place;
                if h.at.distance(self.player.at) < 3.0
                    && Solid::turned(h.at, radians(h.yaw), v3(0.0, 0.42, 0.35), v3(DESK_WIDTH - 0.1, 0.84, 1.36), 0)
                        .hit(from, to)
                        .is_some_and(|t| t < nearest)
                {
                    return Some(Target::Place(i));
                }
            }
        }
        best
    }

    /// The boxes of the rescue that answer right now.
    pub fn fixtures_to_use(&self) -> Vec<(Target, Solid)> {
        let mut boxes: Vec<(Target, Solid)> = Vec::new();
        if self.player.at.distance(TERMINAL.at) < 5.0 && self.colleagues.rollback < 1.0 {
            boxes.push((Target::Terminal, TERMINAL.case(v3(1.0, 1.0, 0.7), v3(0.0, 1.2, 0.05))))
        }
        if self.player.at.distance(TOTEM.at) < 5.0 && !self.colleagues.renewal.is_done() {
            boxes.push((Target::Totem, totem_box()))
        }
        if self.player.at.distance(PANEL.at) < 5.0 {
            for i in 0..3 {
                if self.colleagues.meeting.off[i] {
                    continue;
                }
                boxes.push((Target::Switch(i), PANEL.case(v3(0.26, 0.6, 0.2), v3(-0.27 + 0.27 * (i as f32), 1.45, 0.1))))
            }
        }
        for i in 0..PHONES.len() {
            if self.player.at.distance(PHONES[i].at) < 5.0 {
                boxes.push((Target::Phone(i), PHONES[i].case(v3(0.45, 0.6, 0.3), v3(0.0, 1.4, 0.1))))
            }
        }
        if self.is_gun_offered() {
            boxes.push((Target::Gun, GUN_CASE.case(v3(0.6, 0.8, 0.3), v3(0.0, 1.35, 0.12))))
        }
        // With the systems back, Gabriel's monitor covers him too.
        let offered = self.colleagues.roster.is_online() && !self.colleagues.report.attached;
        if offered {
            boxes.push((Target::Monitor, monitor_box()))
        }
        for c in &self.coworkers {
            if c.is_here && !(offered && c.who == Who::Expenses) {
                boxes.push((Target::Coworker(c.who), c.who.body_box(0.75, 0.75, 0)))
            }
        }
        boxes
    }
}

pub fn totem_box() -> Solid {
    TOTEM.case(v3(0.8, 1.1, 0.5), v3(0.0, 1.2, 0.05))
}

pub fn monitor_box() -> Solid {
    let place = slot_place(EXPENSE_SLOT);
    Solid::turned(place.translation, PI, v3(0.0, 0.9, 0.45), v3(1.2, 1.4, 1.7), 0)
}

impl Office {
    /// With the key kept down.
    pub fn hold_target(&mut self, delta: f32) {
        let Some(target) = self.target() else {
            return;
        };
        match target {
            Target::Terminal => self.hold_terminal(delta),
            Target::Monitor => self.hold_monitor(delta),
            Target::Totem => self.hold_totem(delta),
            _ => {}
        }
    }

    pub fn use_target(&mut self, quietly: bool) {
        if self.player.spot.is_some() {
            self.leave_hiding(quietly);
            return;
        }
        let Some(target) = self.target() else {
            return;
        };
        match target {
            Target::Door(i) => self.use_door(i),
            Target::Place(i) => self.enter_hiding(i),
            Target::Item(i) => self.take(i),
            Target::Loose(i) => self.pick_up(i),
            Target::Breaker(i) => self.use_breaker(i),
            Target::Reader => self.use_reader(),
            Target::Gun => self.take_gun(),
            Target::Switch(i) => self.use_switch(i),
            Target::Phone(i) => self.use_phone(i),
            Target::Coworker(who) => self.examine(who),
            // The work itself is in `hold_target`; the first press only tells what is missing.
            Target::Terminal => {
                if self.mission.has_badge {
                    return;
                }
                self.sound(S_DENIED_NEAR, TERMINAL.point(Vec3::Y), -4.0);
                self.notice(&format!("{}: rollback só com crachá.", names().access))
            }
            Target::Totem => {
                if self.colleagues.roster.is_online() {
                    return;
                }
                self.sound(S_DENIED_NEAR, TOTEM.point(v3(0.0, 1.2, 0.0)), -4.0);
                self.notice(&format!("{} fora do ar. Só depois do rollback do {}.", names().access, names().deploy_system))
            }
            Target::Monitor => {
                if !self.colleagues.report.has_receipt {
                    self.notice(&format!("{}: \"Rejeitado... falta a nota do café da copa...\"", names().coworkers[0]))
                }
            }
        }
    }

    pub fn take(&mut self, i: usize) {
        self.pickups[i].taken = true;
        self.sting(S_PICKUP, 0.0);
        match self.pickups[i].spot.item {
            Item::Badge => {
                self.player.has_badge = true;
                if self.mission.take_badge() {
                    self.notice("Crachá recuperado. Ele abre a sala de servidores e a saída.")
                }
                if !self.announced {
                    self.arrival_time = self.arrival_time.min(self.tuning.arrival_after_badge.max(self.elapsed + 1.0));
                }
            }
            Item::Batteries => self.player.battery.recharge(self.player.tuning.battery_pickup_ratio),
            Item::Receipt => {
                self.colleagues.report.take_receipt();
                self.notice(&format!("Nota fiscal: 1 café, 4 reais e 50. Anexe no monitor de {}.", names().coworkers[0]))
            }
        }
    }

    pub fn enter_hiding(&mut self, i: usize) {
        let place = self.hideouts[i].place;
        if place.open {
            let taken = self.companion.active && flat_distance(self.companion.body.at, place.at) < 1.0;
            if taken {
                self.notice(&format!("{} já está aí embaixo.", names().coworkers[3]));
                return;
            }
            self.notice(&format!("Mesa aberta: se {} passar bem na frente, ele vê você.", names().manager))
        }
        self.player.spot = Some(i);
        self.player.at = v3(place.view.x, 0.0, place.view.z);
        self.player.yaw = radians(place.yaw + 180.0);
        self.player.pitch = 0.0;
        self.player.velocity = Vec3::ZERO;
        self.player.running = false;
        self.player.crouching = false;
        self.player.battery.turn_off();
        self.sound(if place.low { S_STEP_PLAYER } else { S_LOCKER }, place.view, -3.0);
        self.make_noise(place.entrance, self.player.tuning.hide_noise);
        if self.daniel.active {
            self.daniel.brain.player_hid(place.entrance)
        }
        self.pick_cover()
    }

    /// In a hurry it makes noise; crouching, it does not.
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
}
