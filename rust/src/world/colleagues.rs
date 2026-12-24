//! The rollback and the three missions of the colleagues: what each one asks, the help it leaves
//! and what survives a capture.

use crate::prelude::*;

/// What survives a capture, from the moment the first coworker is freed. Taken again at each rescue.
#[derive(Clone, Copy)]
pub struct Checkpoint {
    pub elapsed: f32,
    pub battery: f32,
    pub roster: Roster,
    /// Starts over from there.
    pub last_saved: Who,
    pub has_receipt: bool,
    pub meeting: EndlessMeeting,
    pub renewal: f32,
    pub spare_light: f32,
    /// Bits of the items no longer on the floor and of the doors that were open, by index.
    pub taken: usize,
    pub open_doors: usize,
}

impl Default for Checkpoint {
    fn default() -> Checkpoint {
        Checkpoint {
            elapsed: 0.0,
            battery: 1.0,
            roster: Roster::default(),
            last_saved: Who::Deploy,
            has_receipt: false,
            meeting: EndlessMeeting::default(),
            renewal: 0.0,
            spare_light: 0.0,
            taken: 0,
            open_doors: 0,
        }
    }
}

/// The state of the four rescues.
#[derive(Clone, Copy)]
pub struct Colleagues {
    pub tuning: ColleagueTuning,
    pub roster: Roster,
    pub report: ExpenseReport,
    pub meeting: EndlessMeeting,
    pub renewal: ContractRenewal,
    /// 0..1, kept when the key is let go.
    pub rollback: f32,
    pub attachment: f32,
    /// Whether the totem was held in this step.
    pub renewing: bool,
    /// The door the player has just crossed, and for how long it can still be slammed.
    pub crossed: Option<usize>,
    pub crossed_left: f32,
}

impl Default for Colleagues {
    fn default() -> Colleagues {
        let tuning = ColleagueTuning::default();
        Colleagues {
            tuning,
            roster: Roster::default(),
            report: ExpenseReport::default(),
            meeting: EndlessMeeting::default(),
            renewal: ContractRenewal { seconds: tuning.renewal_seconds, expiry: tuning.renewal_expiry, progress: 0.0 },
            rollback: 0.0,
            attachment: 0.0,
            renewing: false,
            crossed: None,
            crossed_left: 0.0,
        }
    }
}

impl Office {
    pub fn make_checkpoint(&self, who: Who) -> Checkpoint {
        let mut c = Checkpoint {
            elapsed: self.elapsed,
            battery: self.player.battery.ratio(),
            roster: self.colleagues.roster,
            last_saved: who,
            has_receipt: self.colleagues.report.has_receipt,
            meeting: self.colleagues.meeting,
            renewal: self.colleagues.renewal.progress,
            spare_light: self.player.spare_light,
            ..Default::default()
        };
        for i in 0..self.pickups.len() {
            if self.pickups[i].taken {
                c.taken += bit(i);
            }
        }
        for i in 0..self.doors.len() {
            if self.doors[i].is_open {
                c.open_doors += bit(i);
            }
        }
        c
    }
}

pub fn bit(index: usize) -> usize {
    let mut value: usize = 1;
    for _ in 0..index {
        value *= 2;
    }
    value
}

impl Office {
    /// Starts over where the last colleague was saved, with the first coworker beside the player, the
    /// floor as it was then and Daniel far away.
    pub fn resume(plan: &Plan, from: Checkpoint, seed: usize, with_daniel: bool) -> Office {
        let mut o = Office::new(plan, false, seed);
        if !with_daniel {
            o.without_daniel()
        }
        o.running = true;
        o.intro_sent = 2;
        o.elapsed = from.elapsed;
        let place = restart_stand(from.last_saved);
        o.player.at = place.at;
        o.player.yaw = radians(place.yaw);
        o.player.has_badge = true;
        o.player.battery.restore(from.battery.max(o.player.tuning.battery_pickup_ratio));
        for i in 0..o.pickups.len() {
            o.pickups[i].taken = o.pickups[i].spot.item == Item::Badge || from.taken / bit(i) % 2 == 1;
        }
        for i in 0..o.doors.len() {
            o.set_door(i, from.open_doors / bit(i) % 2 == 1)
        }
        o.mission.restore_checkpoint();
        o.colleagues.rollback = 1.0;
        o.release_companion(place.point(v3(1.0, 0.0, 0.6)));
        o.colleagues.roster = from.roster;
        o.colleagues.report = ExpenseReport { has_receipt: from.has_receipt, attached: from.roster.is_saved(Who::Expenses) };
        o.colleagues.meeting = from.meeting;
        o.colleagues.renewal.progress = from.renewal;
        o.go_online();
        for who in OTHERS {
            if from.roster.is_saved(who) {
                o.free_coworker(who);
                o.put_evacuee(who)
            }
        }
        o.player.spare_light = from.spare_light;
        o.player.spare_announced = from.roster.help(Who::Expenses) == Help::Active;
        o.exit.reader_online = true;
        o.escalate();
        if from.roster.is_complete() {
            o.begin_last_stretch(o.tuning.intro_message_delay)
        }
        if with_daniel {
            let at = o.far_from_player();
            let yaw = o.rng.range_f32(0.0, TAU);
            o.summon(at, yaw);
            o.director.begin_relief();
            o.director_changed()
        }
        o
    }

    /// A patrol point far from the player, or the farthest one.
    pub fn far_from_player(&mut self) -> Vec3 {
        let mut options: Vec<Vec3> = Vec::new();
        let mut farthest = MANAGER_ENTRY;
        for p in patrol_points() {
            let gap = p.distance(self.player.at);
            if gap >= self.tuning.checkpoint_min_distance {
                options.push(p)
            }
            if gap > farthest.distance(self.player.at) {
                farthest = p;
            }
        }
        if options.is_empty() { farthest } else { options[self.rng.below(options.len())] }
    }

    // --- The first one
    /// Nobody in that chair any more, nor in the way.
    pub fn free_coworker(&mut self, who: Who) {
        self.coworkers[who.index()].is_here = false;
        self.solids[self.coworkers[who.index()].solid].layer = 0;
    }

    pub fn examine(&mut self, who: Who) {
        if who != Who::Deploy || !self.mission.find_coworker() {
            return;
        }
        self.notice(&format!("Preso num laço de {}. Só o rollback do {} solta.", names().meetings, names().deploy_system));
        self.send(
            "Infra",
            &format!("Rollback do {} só na sala de servidores, perto do elevador. Faz barulho.", names().deploy_system),
        )
    }

    pub fn hold_terminal(&mut self, delta: f32) {
        if !self.mission.has_badge || self.colleagues.rollback >= 1.0 {
            return;
        }
        let at = TERMINAL.point(Vec3::Y);
        self.cues.push(Cue::Keep { id: S_TYPING, at, db: -6.0 });
        self.colleagues.rollback = (self.colleagues.rollback + delta / self.tuning.rollback_seconds).min(1.0);
        if self.colleagues.rollback < 1.0 {
            return;
        }
        self.cues.push(Cue::Stop(S_TYPING));
        self.sound(S_ROLLBACK_DONE, at, 6.0);
        if !self.mission.roll_back() {
            return;
        }
        self.rollback_noise(TERMINAL.at);
        self.free_coworker(Who::Deploy);
        self.release_companion(restart_stand(Who::Deploy).at);
        self.send(&names().coworkers[3], "Voltei?! Tô na minha mesa. Vem me buscar. Não faz barulho.");
        // The rollback brought the systems back, and with them the other three missions.
        if self.colleagues.roster.save(Who::Deploy) {
            self.go_online()
        }
        self.reach_checkpoint(Who::Deploy)
    }

    /// If he is not here yet, the noise brings him.
    pub fn rollback_noise(&mut self, at: Vec3) {
        if self.daniel.active {
            self.make_noise(at, self.tuning.rollback_noise_radius)
        } else if self.with_daniel {
            self.pending_noise = Some(at);
            if !self.announced {
                self.arrival_time = self.arrival_time.min(self.elapsed + 1.0);
            }
        }
    }

    pub fn reach_checkpoint(&mut self, who: Who) {
        self.checkpoint = Some(self.make_checkpoint(who));
    }

    // --- The other systems
    pub fn go_online(&mut self) {
        for lamp in &mut self.lamps {
            if PANTRY.holds(lamp.spot.at) {
                lamp.spot.condition = Condition::Steady;
                lamp.spot.energy = self.colleagues.tuning.pantry_energy;
            }
        }
        let saved = self.colleagues.roster.is_saved(Who::Contract);
        for i in GLASS_DOORS {
            if saved {
                self.doors[i].locked = false;
            } else {
                self.lock_door(i, coworker_stand(Who::Contract).at)
            }
        }
    }
}

impl Area {
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.x && p.x <= self.x + self.width && p.z >= self.z && p.z <= self.z + self.depth
    }
}

impl Office {
    pub fn save_colleague(&mut self, who: Who, help: &str, told: &str) {
        if !self.colleagues.roster.save(who) {
            return;
        }
        self.release_evacuee(who);
        self.free_coworker(who);
        self.notice(help);
        // After what he says on getting up: the phone would cover the subtitle.
        self.after(self.colleagues.tuning.message_delay, Later::Send { sender: who.name().to_string(), text: told.to_string() });
        self.on_colleague_saved();
        self.reach_checkpoint(who)
    }

    pub fn on_colleague_saved(&mut self) {
        self.escalate();
        self.after(EscalationTuning::default().vent_delay, Later::Vent);
        // One message at a time: first the colleague's, then the door's.
        let mut told = self.colleagues.tuning.message_delay + self.tuning.message_seconds + 1.0;
        if self.relock_exit() {
            self.after(
                told,
                Later::Send {
                    sender: names().access.clone(),
                    text: "Mais um voltou ao sistema. A saída trancou de novo: use o leitor.".to_string(),
                },
            );
            told += self.tuning.message_seconds + 1.0;
        }
        if self.colleagues.roster.is_complete() {
            self.begin_last_stretch(told);
            self.after(EscalationTuning::default().vent_delay, Later::ToExit)
        }
    }

    /// Each colleague after the first makes him worse. The numbers are in the escalation tuning.
    pub fn escalate(&mut self) {
        let level = self.colleagues.roster.escalation();
        let calm = EscalationTuning::default().director(DirectorTuning::default(), level);
        let furious = EscalationTuning::default().manager(ManagerTuning::default(), level);
        self.director.retune(calm);
        self.daniel.tuning = furious;
        self.daniel.anger = level;
        self.daniel.brain.retune(furious, calm)
    }

    /// The rejected expense: three seconds at his monitor.
    pub fn hold_monitor(&mut self, delta: f32) {
        if !self.colleagues.report.can_attach(self.colleagues.roster.is_online()) {
            return;
        }
        self.colleagues.attachment = (self.colleagues.attachment + delta / self.colleagues.tuning.attach_seconds).min(1.0);
        if self.colleagues.attachment < 1.0 || !self.colleagues.report.attach(true) {
            return;
        }
        self.player.battery.recharge(1.0);
        self.player.spare_light = self.colleagues.tuning.spare_light_seconds;
        self.player.spare_announced = false;
        self.save_colleague(
            Who::Expenses,
            &format!("{} deixou pilhas e uma lanterna forte: F.", names().coworkers[0]),
            "Aprovou! Te espero na saída. A lanterna dura 60 s.",
        )
    }

    pub fn on_spare_light_started(&mut self) {
        if self.colleagues.roster.start_help(Who::Expenses) {
            self.notice(&format!("Lanterna de {}: luz forte por 60 segundos.", names().coworkers[0]))
        }
    }

    pub fn on_spare_light_ended(&mut self) {
        if self.colleagues.roster.use_help(Who::Expenses) {
            self.notice(&format!("A lanterna de {} apagou. Você voltou para a sua.", names().coworkers[0]))
        }
    }

    /// The endless meeting: two projectors and the big screen.
    pub fn use_switch(&mut self, i: usize) {
        let at = PANEL.point(v3(0.0, 1.4, 0.0));
        if !self.colleagues.meeting.switch_off(i, self.colleagues.roster.is_online()) {
            self.sound(S_DENIED_NEAR, at, -4.0);
            self.notice(&format!("{} não deixa encerrar. Só depois do rollback do {}.", names().meetings, names().deploy_system));
            return;
        }
        if !self.colleagues.meeting.is_over() {
            self.sound(S_SWITCH, at, 0.0);
            self.make_noise(PANEL.at, self.colleagues.tuning.switch_noise);
            return;
        }
        self.sound(S_MEETING_OFF, at, 6.0);
        self.make_noise(PANEL.at, self.colleagues.tuning.meeting_end_noise);
        self.save_colleague(
            Who::Meeting,
            &format!("Reunião encerrada. {} vai distrair {} uma vez.", names().coworkers[1], names().manager),
            &format!("Livre! Me chama por um ramal com luz que eu seguro o {}.", names().manager),
        )
    }

    /// Michel answers from the loudspeaker farthest from the player. On the last stretch, also far
    /// from the exit, or the call would be of no use.
    pub fn distraction_point(&self) -> Vec3 {
        let mut best = SPEAKERS[0];
        let mut best_gap: f32 = -1.0;
        for at in SPEAKERS {
            let mut gap = at.distance(self.player.at);
            if self.colleagues.roster.is_complete() {
                gap = gap.min(at.distance(EXIT_AT));
            }
            if gap > best_gap {
                best_gap = gap;
                best = at;
            }
        }
        best
    }

    pub fn use_phone(&mut self, i: usize) {
        if self.colleagues.roster.help(Who::Meeting) != Help::Ready {
            return;
        }
        if !self.daniel.active {
            self.notice(&format!("{} ainda não chegou. Guarde a ligação.", names().manager));
            return;
        }
        let at = self.distraction_point();
        if !self.daniel.brain.distract(at, self.colleagues.tuning.distraction_seconds) {
            self.notice(&format!("Agora não adianta: {} está atrás de você.", names().manager));
            return;
        }
        self.colleagues.roster.use_help(Who::Meeting);
        self.sound(S_PHONE_CALL, PHONES[i].point(v3(0.0, 1.4, 0.0)), -2.0);
        self.cues.push(Cue::Shout { line: V_SHOUT, at: at.add(v3(0.0, 1.6, 0.0)) });
        self.notice(&format!("{} chamou {} para longe daqui.", names().coworkers[1], names().manager))
    }

    /// The expired contract, signed in three noisy steps.
    pub fn hold_totem(&mut self, delta: f32) {
        if !self.colleagues.roster.is_online() || self.colleagues.renewal.is_done() {
            return;
        }
        let at = TOTEM.point(v3(0.0, 1.2, 0.0));
        self.colleagues.renewing = true;
        self.cues.push(Cue::Keep { id: S_TOTEM_BUSY, at, db: -8.0 });
        if !self.colleagues.renewal.hold(delta) {
            return;
        }
        self.sound(S_TOTEM_STEP, at, 2.0);
        self.make_noise(TOTEM.at, self.colleagues.tuning.renewal_step_noise);
        if !self.colleagues.renewal.is_done() {
            return;
        }
        for i in GLASS_DOORS {
            self.doors[i].locked = false;
        }
        self.save_colleague(
            Who::Contract,
            &format!("Renovado. {} vai segurar uma porta.", names().coworkers[2]),
            "Se ele correr atrás de você, passe por uma porta com luz verde.",
        )
    }

    pub fn on_door_crossed(&mut self, i: usize) {
        if !self.can_hold_door(i) {
            return;
        }
        self.colleagues.crossed = Some(i);
        self.colleagues.crossed_left = self.colleagues.tuning.door_hold_window;
    }

    /// Only when it is worth it: he is running after the player, and still on the other side.
    pub fn can_hold_door(&self, i: usize) -> bool {
        i < HOLDABLE_DOORS
            && self.colleagues.roster.help(Who::Contract) == Help::Ready
            && self.daniel.active
            && self.daniel.brain.mood == Mood::Chase
            && self.doors[i].side_of(self.daniel.at) != self.doors[i].side_of(self.player.at)
    }

    pub fn tick_colleagues(&mut self, delta: f32) {
        if !self.colleagues.renewing {
            self.colleagues.renewal.rest(delta);
        }
        self.colleagues.renewing = false;
        if self.colleagues.crossed_left <= 0.0 {
            return;
        }
        self.colleagues.crossed_left -= delta;
        let Some(i) = self.colleagues.crossed else {
            return;
        };
        if !self.can_hold_door(i) || !self.hold_door(i, self.colleagues.tuning.door_hold_seconds) {
            return;
        }
        self.colleagues.crossed_left = 0.0;
        self.colleagues.roster.use_help(Who::Contract);
        self.evacuee_says(Who::Contract, V_HOLD, true);
        self.notice(&format!("{} segurou a porta por 8 segundos. Corre!", names().coworkers[2]))
    }

    // --- The last stretch
    pub fn begin_last_stretch(&mut self, warn_after: f32) {
        self.last_stretch = true;
        self.after(
            warn_after,
            Later::Send {
                sender: names().meetings.clone(),
                text: format!("{} marcou \"Saída\". Local: a porta. Presença obrigatória.", names().manager),
            },
        )
    }

    /// The noise of the last rescue is no opening: he understands and goes straight to the door.
    pub fn send_to_exit(&mut self) {
        if !self.daniel.active || !self.daniel.brain.distract(EXIT_AT, self.colleagues.tuning.exit_check_seconds) {
            return;
        }
        self.opening_left = 0.0;
        if self.director.phase == Phase::Relief {
            self.director.end_relief();
            self.director_changed()
        }
    }

    /// Daniel knows where everybody is going and keeps to the exit. Whatever calls him away from it (a
    /// noise far off, a colleague, a chase that ends) opens a gap that lasts a while.
    pub fn tick_last_stretch(&mut self, delta: f32) {
        if !self.last_stretch || !self.daniel.active {
            return;
        }
        let t = self.colleagues.tuning;
        if self.daniel.brain.mood == Mood::Investigate && self.daniel.brain.target.distance(EXIT_AT) > t.lure_distance {
            self.opening_left = t.opening_seconds;
        } else if self.daniel.brain.mood == Mood::Patrol {
            self.opening_left = (self.opening_left - delta).max(0.0);
        }
        let guarding = self.is_exit_guarded();
        if guarding == self.was_guarding {
            return;
        }
        self.was_guarding = guarding;
        self.daniel.brain.guard(if guarding { guard_points() } else { Vec::new() });
        self.daniel.replan()
    }

    pub fn is_exit_guarded(&self) -> bool {
        self.last_stretch && self.opening_left <= 0.0 && self.director.phase != Phase::Relief
    }
}

/// The patrol points around the exit.
pub fn guard_points() -> Vec<usize> {
    let mut near: Vec<usize> = Vec::new();
    let points = patrol_points();
    let radius = ColleagueTuning::default().guard_radius;
    for i in 0..points.len() {
        if points[i].distance(EXIT_AT) <= radius {
            near.push(i)
        }
    }
    near
}

impl Office {
    // --- What the screen tells
    /// What to do now.
    pub fn objective(&self) -> String {
        if self.mission.step() != Goal::Exit {
            return self.mission.objective();
        }
        let missing = self.colleagues.roster.missing();
        if missing.is_empty() {
            return format!("Leve {} até a saída. {} está esperando lá.", names().coworkers[3], names().manager);
        }
        let mut list = missing[0].name().to_string();
        for i in 1..missing.len() {
            let next = missing[i].name();
            list = if i + 1 == missing.len() { format!("{list} e {next}") } else { format!("{list}, {next}") };
        }
        format!("Saia com {} ou salve {list}.", names().coworkers[3])
    }

    /// One line for each colleague: what is missing, or the help he left.
    pub fn status(&self, who: Who) -> String {
        let c = self.colleagues;
        let name = who.name();
        if !c.roster.is_saved(who) {
            return match who {
                Who::Expenses => {
                    if c.report.has_receipt {
                        format!("{name}: anexe a nota no monitor dele.")
                    } else {
                        format!("{name}: falta a nota fiscal, na copa.")
                    }
                }
                Who::Meeting => format!("{name}: desligue o painel do telão ({} de 3).", 3 - c.meeting.remaining()),
                Who::Contract => format!("{name}: renove no totem, junto ao vidro."),
                Who::Deploy => "".to_string(),
            };
        }
        let help = match c.roster.help(who) {
            Help::Ready => match who {
                Who::Expenses => " Lanterna forte: tecla F.",
                Who::Meeting => " Chame por um ramal.",
                Who::Contract => " Segura uma porta de luz verde.",
                Who::Deploy => "",
            },
            Help::Active => &format!(" Lanterna forte: {} s.", (self.player.spare_light.ceil() as usize)),
            Help::None | Help::Used => " Ajuda usada.",
        };
        format!("{name}: salvo.{help}")
    }
}
