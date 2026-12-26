//! As quatro sabotagens contra o gerente: o que já foi feito, o que cada uma tira dele, a abertura do
//! estojo e o ponto de controle. Só regras, sem desenho.

use crate::prelude::*;

/// Na ordem em que aparecem em toda parte.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    /// Quadro geral.
    Power,
    /// Sala de servidores.
    Network,
    /// Ponto e e-mail, no RH.
    Mail,
    /// Os três botões do painel do telão.
    Screen,
}

pub const JOBS: [Job; 4] = [Job::Power, Job::Network, Job::Mail, Job::Screen];
/// Quantas destravam o estojo.
pub const JOBS_TO_ARM: usize = 3;

pub const POWER_BOARD: Stand = Stand { at: Vec3 { x: 8.89, y: 0.0, z: -102.0 }, yaw: -90.0 };
pub const NETWORK_RACK: Stand = Stand { at: Vec3 { x: -14.89, y: 0.0, z: -61.5 }, yaw: 90.0 };
/// A mesa do RH; a frente é o lado da cadeira.
pub const MAIL_DESK: Stand = Stand { at: Vec3 { x: 12.2, y: 0.0, z: -26.4 }, yaw: 180.0 };
/// Para onde vai a atenção dele quando a rede cai: o meio do andar, esteja quem estiver onde estiver.
const MIDDLE: Vec3 = Vec3 { x: -7.5, y: 0.0, z: -52.5 };

pub struct SabotageTuning {
    pub power_seconds: f32,
    pub network_seconds: f32,
    pub mail_seconds: f32,
    /// Sem o telão ele anda a esta fração.
    pub slow: f32,
    /// Sem o ponto ele descansa tantas vezes mais.
    pub rest: f32,
    /// A cada sabotagem, a chance e o raio de revistar um esconderijo.
    pub inspect_chance: f32,
    pub inspect_radius: f32,
}

pub const SABOTAGE: SabotageTuning = SabotageTuning {
    power_seconds: 6.0,
    network_seconds: 10.0,
    mail_seconds: 8.0,
    slow: 0.85,
    rest: 2.0,
    inspect_chance: 0.1,
    inspect_radius: 1.0,
};

impl SabotageTuning {
    /// De uma tarefa; o telão são botões.
    pub fn seconds(&self, job: Job) -> f32 {
        match job {
            Job::Power => self.power_seconds,
            Job::Network => self.network_seconds,
            Job::Mail => self.mail_seconds,
            Job::Screen => 0.0,
        }
    }
}

impl Job {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn stand(self) -> Stand {
        match self {
            Job::Power => POWER_BOARD,
            Job::Network => NETWORK_RACK,
            Job::Mail => MAIL_DESK,
            Job::Screen => PANEL,
        }
    }

    /// O que se faz, no texto do `E`.
    pub fn verb(self) -> &'static str {
        match self {
            Job::Power => "desligar o quadro geral",
            Job::Network => "derrubar a rede",
            Job::Mail => "apagar ponto e e-mail",
            Job::Screen => "desligar o telão",
        }
    }

    /// O nome e o lugar, nos objetivos.
    pub fn place(self) -> &'static str {
        match self {
            Job::Power => "quadro geral (cozinha)",
            Job::Network => "rede (servidores)",
            Job::Mail => "ponto (RH)",
            Job::Screen => "telão (reunião grande)",
        }
    }
}

/// A partida no momento da última sabotagem, ou da abertura do estojo.
#[derive(Clone, Copy)]
pub struct Checkpoint {
    done: [bool; 4],
    progress: [f32; 4],
    switches: EndlessMeeting,
    at: Vec3,
    yaw: f32,
    elapsed: f32,
    battery: Battery,
}

#[derive(Clone, Copy, Default)]
pub struct Sabotage {
    done: [bool; 4],
    progress: [f32; 4],
    /// Os botões do painel do telão.
    pub switches: EndlessMeeting,
    pub checkpoint: Option<Checkpoint>,
}

impl Sabotage {
    pub fn is_done(&self, job: Job) -> bool {
        self.done[job.index()]
    }

    /// De 0 a 1, guardado quando se larga.
    pub fn progress(&self, job: Job) -> f32 {
        self.progress[job.index()]
    }

    pub fn count(&self) -> usize {
        self.done.iter().filter(|done| **done).count()
    }
}

impl Office {
    pub fn hold_job(&mut self, job: Job, delta: f32) {
        if job == Job::Screen || self.sabotage.is_done(job) {
            return;
        }
        let at = job.stand().point(Vec3::Y);
        self.cues.push(Cue::Keep { id: S_TYPING, at, db: -6.0 });
        let progress = &mut self.sabotage.progress[job.index()];
        *progress = (*progress + delta / SABOTAGE.seconds(job)).min(1.0);
        if *progress >= 1.0 {
            self.cues.push(Cue::Stop(S_TYPING));
            self.finish_job(job)
        }
    }

    pub fn use_switch(&mut self, i: usize) {
        let at = PANEL.point(v3(0.0, 1.4, 0.0));
        if !self.sabotage.switches.switch_off(i) {
            return;
        }
        if self.sabotage.switches.is_over() {
            self.finish_job(Job::Screen)
        } else {
            self.sound(S_SWITCH, at, 0.0);
            self.make_noise(PANEL.at, self.colleagues.tuning.switch_noise)
        }
    }

    /// Feita: o efeito, o barulho que o traz e o ponto de controle.
    pub fn finish_job(&mut self, job: Job) {
        if self.sabotage.is_done(job) {
            return;
        }
        self.sabotage.done[job.index()] = true;
        self.sabotage.progress[job.index()] = 1.0;
        if job == Job::Screen {
            self.sabotage.switches.off = [true; 3];
        }
        let sound = if job == Job::Screen { S_MEETING_OFF } else { S_ROLLBACK_DONE };
        self.sound(sound, job.stand().point(v3(0.0, 1.4, 0.0)), 6.0);
        self.apply_sabotage();
        self.loud_noise(job.stand().at);
        self.after(EscalationTuning::default().vent_delay, Later::Vent);
        if self.sabotage.count() >= JOBS_TO_ARM && self.mission.open_case() {
            self.notice("A caixa vermelha do corredor principal abriu.")
        }
        self.keep_checkpoint()
    }

    /// Os números dele, pelo que já foi feito.
    fn apply_sabotage(&mut self) {
        let level = self.sabotage.count();
        let (mut him, mut director) = (ManagerTuning::default(), DirectorTuning::default());
        let most = EscalationTuning::default().max_inspect_chance;
        him.inspect_chance = (him.inspect_chance + SABOTAGE.inspect_chance * level as f32).min(most);
        him.inspect_radius += SABOTAGE.inspect_radius * level as f32;
        if self.sabotage.is_done(Job::Screen) {
            for speed in [
                &mut him.patrol_speed,
                &mut him.investigate_speed,
                &mut him.chase_speed,
                &mut him.search_speed,
                &mut him.inspect_speed,
            ] {
                *speed *= SABOTAGE.slow
            }
        }
        if self.sabotage.is_done(Job::Mail) {
            director.relief_seconds *= SABOTAGE.rest;
        }
        self.director.retune(director);
        self.daniel.tuning = him;
        self.daniel.anger = level;
        self.daniel.brain.retune(him, director)
    }

    /// O que o diretor pede da ronda. Sem a rede ele não sabe para onde chamar, mas o descanso continua.
    pub fn his_pull(&self) -> Pull {
        let pull = self.director.pull();
        if self.sabotage.is_done(Job::Network) && pull == Pull::Closer { Pull::Free } else { pull }
    }

    /// A região do andar de que a ronda se aproxima, ou se afasta no descanso.
    pub fn his_region(&self) -> Vec3 {
        if self.sabotage.is_done(Job::Network) && self.director.pull() != Pull::Away {
            MIDDLE
        } else {
            self.director.region_of(self.player.at)
        }
    }

    pub fn keep_checkpoint(&mut self) {
        let s = &self.sabotage;
        self.sabotage.checkpoint = Some(Checkpoint {
            done: s.done,
            progress: s.progress,
            switches: s.switches,
            at: self.player.at,
            yaw: self.player.yaw,
            elapsed: self.elapsed,
            battery: self.player.battery,
        })
    }

    /// A mesma partida, de volta ao ponto de controle, com o gerente longe.
    pub fn resume(plan: &Plan, seed: usize, point: Checkpoint, with_daniel: bool) -> Office {
        let mut o = Office::new(plan, seed);
        o.with_daniel = with_daniel;
        o.sabotage = Sabotage {
            done: point.done,
            progress: point.progress,
            switches: point.switches,
            checkpoint: Some(point),
        };
        o.apply_sabotage();
        if o.sabotage.count() >= JOBS_TO_ARM {
            o.mission.open_case();
        }
        (o.player.at, o.player.yaw, o.player.battery) = (point.at, point.yaw, point.battery);
        o.elapsed = point.elapsed;
        // As mensagens do começo já foram lidas.
        o.intro_sent = 2;
        o.skip_news();
        o.begin();
        if with_daniel {
            let gap = |p: &Vec3| flat_distance(*p, point.at);
            let far = patrol_points().into_iter().max_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(MANAGER_ENTRY);
            o.director.begin_relief();
            o.summon(far, 0.0)
        }
        o
    }

    // --- O que a tela conta
    pub fn objective(&self) -> String {
        let line = |i| line_of(OBJECTIVES, i).to_string();
        match self.mission.step() {
            Goal::Sabotage => {
                let left: Vec<&str> =
                    JOBS.into_iter().filter(|job| !self.sabotage.is_done(*job)).map(Job::place).collect();
                format!("Sabote o {} (faltam {}): {}.", names().manager, JOBS_TO_ARM - self.sabotage.count(), left.join(", "))
            }
            Goal::Fight if self.showdown.is_on() => format!("Derrube {}. Há munição pelo chão.", names().manager),
            Goal::Fight => line(4),
            Goal::Badge => line(5),
            Goal::Exit | Goal::Done => line(6),
        }
    }

    /// Uma linha por sabotagem, na pausa.
    pub fn job_status(&self, job: Job) -> String {
        let name = capital(job.place());
        match (self.sabotage.is_done(job), job) {
            (true, _) => format!("{name}: feito."),
            (false, Job::Screen) => format!("{name}: {} de 3 botões.", 3 - self.sabotage.switches.remaining()),
            (false, _) => format!("{name}: {}%.", (self.sabotage.progress(job) * 100.0) as usize),
        }
    }
}
