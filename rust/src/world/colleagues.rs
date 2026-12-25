//! The rollback and the three missions of the colleagues: what each one asks and the help it leaves.

use crate::prelude::*;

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
    // --- The first one
    /// Nobody in that chair any more, nor in the way.
    pub fn free_coworker(&mut self, who: Who) {
        self.coworkers[who.index()].is_here = false;
        self.solids[self.coworkers[who.index()].solid].layer = 0;
    }

    /// The key on somebody: talks, goes to the next line, or tells the partner to wait or to come.
    pub fn examine(&mut self, who: Who) {
        if who == Who::Deploy {
            self.find_partner()
        }
        if self.speech.meeting.is_some_and(|(with, _)| with == who) {
            self.skip_line()
        } else if !self.speech.met[who.index()] {
            self.start_meeting(who)
        } else if who == Who::Deploy && self.is_partner_along() {
            self.order_partner()
        } else if who != Who::Deploy && self.speech.is_quiet() {
            self.chat_any(Speaker::Crew(who), who.pool(STUCK));
            self.notice(&self.status(who))
        }
    }

    /// From then on, Daniel does not take long.
    pub fn find_partner(&mut self) {
        if self.mission.find_coworker() && !self.announced {
            self.arrival_time = self.arrival_time.min(self.tuning.arrival_after_finding.max(self.elapsed + 1.0));
        }
    }

    pub fn hold_terminal(&mut self, delta: f32) {
        if self.colleagues.rollback >= 1.0 || !self.login.unlocked {
            return;
        }
        let at = TERMINAL.point(Vec3::Y);
        if self.colleagues.rollback == 0.0 && !self.is_hunted() {
            self.chat(Speaker::Leo, LEO_AT_THE_PC, 2)
        }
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
        self.chat(Speaker::Leo, LEO_AT_THE_PC, 3);
        self.send(name_of(FROM_THE_SYSTEM), line_of(FROM_THE_SYSTEM, 2));
        if self.colleagues.roster.save(Who::Deploy) {
            self.release_evacuee(Who::Deploy);
            self.go_online();
            self.on_colleague_saved()
        }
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

    // --- The other systems
    pub fn go_online(&mut self) {
        for lamp in &mut self.lamps {
            if KITCHEN.holds(lamp.spot.at) {
                lamp.spot.condition = Condition::Steady;
                lamp.spot.energy = self.colleagues.tuning.pantry_energy;
            }
        }
    }

    /// Locked since the contract expired, before the night begins.
    pub fn close_glass_rooms(&mut self) {
        for i in GLASS_DOORS {
            self.lock_door(i, coworker_stand(Who::Contract).at);
            let d = &mut self.doors[i];
            (d.is_open, d.angle, d.close_left) = (false, 0.0, 0.0);
            self.solids[d.solid].layer = ON_DOORS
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
        self.notice(help);
        // After what he says on getting up: the phone would cover the subtitle.
        self.after(self.colleagues.tuning.message_delay, Later::Send(Mail::new(who.name(), told, About::Help(who))));
        self.on_colleague_saved()
    }

    /// At once and from anywhere, for the pictures and the tests.
    pub fn save_the_four(&mut self) {
        self.mission.find_coworker();
        self.finish_rollback();
        for who in OTHERS {
            self.save_colleague(who, "", "");
        }
    }

    pub fn on_colleague_saved(&mut self) {
        self.escalate();
        if self.colleagues.roster.escalation() > 0 {
            self.after(EscalationTuning::default().vent_delay, Later::Vent)
        }
        if self.colleagues.roster.missing().is_empty() {
            self.mission.save_others();
        }
        if self.colleagues.roster.is_complete() && self.mission.save_everybody() {
            self.notice("A caixa vermelha do corredor principal abriu.");
            // One message at a time: first the colleague's.
            self.begin_last_stretch(self.colleagues.tuning.message_delay + self.tuning.message_seconds + 1.0);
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
        if !self.colleagues.report.can_attach() {
            return;
        }
        self.colleagues.attachment = (self.colleagues.attachment + delta / self.colleagues.tuning.attach_seconds).min(1.0);
        if self.colleagues.attachment < 1.0 || !self.colleagues.report.attach() {
            return;
        }
        self.player.battery.recharge(1.0);
        self.player.spare_light = self.colleagues.tuning.spare_light_seconds;
        self.player.spare_announced = false;
        self.save_colleague(
            Who::Expenses,
            &format!("{} deixou pilhas e uma lanterna forte: F.", names().coworkers[0]),
            "Aprovou! Fui embora. A lanterna que deixei dura 60 s.",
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
        if !self.colleagues.meeting.switch_off(i) {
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
        self.cues.push(Cue::Shout(at.add(v3(0.0, 1.6, 0.0))));
        // Its subtitle comes after the one being read, and nobody speaks over it.
        self.speech.busy += SHOUT_SECONDS;
        self.notice(&format!("{} chamou {} para longe daqui.", names().coworkers[1], names().manager))
    }

    /// The expired contract, signed in three noisy steps.
    pub fn hold_totem(&mut self, delta: f32) {
        if self.colleagues.renewal.is_done() {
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
            &format!("Renovado. {} vai travar uma porta por você.", names().coworkers[2]),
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
        self.sting(S_HOLD, -4.0);
        self.notice(&format!("{} travou a porta pelo sistema: 8 segundos. Corre!", names().coworkers[2]))
    }

    // --- The last stretch
    pub fn begin_last_stretch(&mut self, warn_after: f32) {
        self.last_stretch = true;
        self.after(
            warn_after,
            Later::Send(
                Mail::new(
                    &names().meetings,
                    &format!("{} marcou \"Saída\". Local: a porta. O crachá está com ele.", names().manager),
                    About::Exit,
                )
                .urgent(),
            ),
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
        let him = &names().manager;
        let line = |i| line_of(OBJECTIVES, i).to_string();
        match self.mission.step() {
            Goal::Find => line(0),
            Goal::Rescue => line(1),
            Goal::Rollback if !self.login.unlocked && self.known_pieces().contains(&None) => line(3),
            Goal::Rollback => line(2),
            Goal::Fight if self.showdown.is_on() => format!("Derrube {him}. Caixas amarelas têm grampos."),
            Goal::Fight => line(4),
            Goal::Badge => line(5),
            Goal::Exit | Goal::Done => line(6),
        }
    }

    /// One line for each colleague: what is missing, or the help he left.
    pub fn status(&self, who: Who) -> String {
        let c = self.colleagues;
        let name = who.name();
        if !c.roster.is_saved(who) {
            return match who {
                Who::Expenses => {
                    if c.report.has_receipt {
                        format!("{name}: anexe a nota no monitor dele, nas mesas a oeste.")
                    } else {
                        format!("{name}: falta a nota fiscal, no mercadinho da copa, ao norte.")
                    }
                }
                Who::Meeting => format!("{name}: desligue o telão na reunião grande ({} de 3).", 3 - c.meeting.remaining()),
                Who::Contract => format!("{name}: renove no totem do corredor principal, na sala 6."),
                Who::Deploy if !self.mission.found => format!("{name}: na mesa dele, duas fileiras ao norte do começo."),
                Who::Deploy => format!("{name}: vai embora quando o {} voltar.", names().deploy_system),
            };
        }
        if who == Who::Deploy {
            return format!("{name}: a salvo.");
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
