//! Os puzzles no andar: onde estão os papéis, o painel que se abre em close e o que cada toque nele
//! provoca. As regras de cada painel estão em `rules/puzzle.rs`.

use crate::prelude::*;

/// Quanto o painel fica vermelho depois de um erro.
pub const ALARM_SECONDS: f32 = 0.9;

/// O que está em close: um painel de sabotagem ou um papel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    Job(Job),
    Clue(Clue),
}

/// Onde um papel está.
#[derive(Clone, Copy, Debug)]
pub struct CluePlace {
    pub at: Vec3,
    /// Em graus: para onde ele olha, na parede, ou como caiu sobre a mesa.
    pub turn: f32,
    pub flat: bool,
    /// Onde ficar, no chão, para ler.
    pub front: Vec3,
    /// Como achá-lo, pelo que se vê no andar. Muda junto com o lugar.
    pub hint: &'static str,
}

fn on_table(x: f32, top: f32, z: f32, turn: f32, front: (f32, f32), hint: &'static str) -> CluePlace {
    CluePlace { at: v3(x, top + 0.006, z), turn, flat: true, front: v3(front.0, 0.0, front.1), hint }
}

fn on_wall(x: f32, y: f32, z: f32, turn: f32, front: (f32, f32), hint: &'static str) -> CluePlace {
    CluePlace { at: v3(x, y, z), turn, flat: false, front: v3(front.0, 0.0, front.1), hint }
}

/// Cada sala de vidro pelo número pintado junto à porta, o mesmo da planta de papel.
const ROOM_HINTS: [&str; ROOMS_FOR_PIECES] = [
    "Sala de vidro com o 3 na porta: mesa comprida.",
    "Sala de vidro com o 4 na porta: mesa comprida.",
    "Sala de vidro com o 5 na porta: mesa comprida.",
    "Sala de vidro com o 6 na porta: mesa comprida.",
    "Sala de vidro com o 7 na porta: mesa comprida.",
    "Sala de vidro com o 8 na porta: mesa comprida.",
    "Sala de vidro com o 9 na porta: mesa comprida.",
    "Sala de vidro com o 10 na porta: mesa comprida.",
    "Sala grande com o 11 na porta: mesa comprida.",
    "Sala grande com o 12 na porta: mesa comprida.",
    "Sala grande com o 13 na porta: mesa comprida.",
];

/// As salas atrás das fechaduras eletrônicas: as pequenas da terceira em diante e as três grandes.
pub fn piece_zone(room: u8) -> usize {
    match room as usize {
        i @ 0..8 => Z_ROOM_3 + i,
        i => Z_HALL_1 + i - 8,
    }
}

/// A ponta sul de uma mesa comprida da sala, longe das cadeiras, e quanto se fica ao sul dela.
pub fn table_of(room: u8) -> (Vec3, f32) {
    let zone = piece_zone(room);
    let a = ZONES[zone].area;
    if (Z_HALL_1..=Z_HALL_3).contains(&zone) {
        (v3(a.x + 5.6, 0.76, a.z + 6.5 + 2.45), 1.1)
    } else {
        (v3(a.x + if a.width > 10.0 { 5.0 } else { 4.5 }, 0.76, a.z + 4.5 + 1.9), 1.1)
    }
}

/// Os lugares dos papéis, todos alcançáveis antes do puzzle que ajudam.
pub fn clue_place(clue: Clue, rooms: [u8; 3]) -> CluePlace {
    match clue {
        // Na divisória em frente de onde a noite começa: é o primeiro que se vê.
        Clue::MailStart => on_wall(-3.0, 1.45, -27.93, 0.0, (-3.0, -26.9), "Na divisória, bem onde a noite começou."),
        // Dentro do armário emperrado do RH.
        Clue::MailEnd => on_wall(15.33, 1.2, -16.6, -90.0, (14.6, -16.6), "Armário de aço emperrado, com papel na fresta, a leste."),
        // Presa na frente da estante da TI.
        Clue::Diagram => on_wall(-27.5, 1.3, -21.97, 0.0, (-27.5, -21.2), "Estante junto da mesa das quatro telas, a oeste."),
        // A parede do palco.
        Clue::PostIt => on_wall(12.55, 1.45, -84.88, 0.0, (12.55, -84.0), "Papel amarelo na parede do palco, ao norte."),
        Clue::Order1 | Clue::Order2 | Clue::Order3 => {
            let piece = clue.piece().expect("é um dos três");
            let (at, south) = table_of(rooms[piece]);
            on_table(at.x, at.y, at.z, 25.0 * piece as f32 - 20.0, (at.x, at.z + south), ROOM_HINTS[rooms[piece] as usize])
        }
    }
}

/// Largura e altura do papel.
pub fn clue_size(clue: Clue) -> (f32, f32) {
    if clue == Clue::PostIt { (0.16, 0.16) } else { (0.24, 0.33) }
}

/// O que está escrito no papel.
pub fn clue_text(clue: Clue, s: &Solutions) -> (&'static str, Vec<String>) {
    let t = s.terminal;
    let lines = |all: &[&str]| all.iter().map(|line| line.to_string()).collect::<Vec<_>>();
    match clue {
        Clue::MailStart => (
            "ACESSO DO PONTO",
            vec!["A senha nova começa com".to_string(), format!("{} {} _ _", t[0], t[1]), "O fim está num armário emperrado.".into()],
        ),
        Clue::MailEnd => ("...E O RESTO", vec!["A senha termina com".to_string(), format!("_ _ {} {}", t[2], t[3])]),
        Clue::Diagram => ("LIGAÇÃO DOS CABOS", lines(&["Não troquem de porta."])),
        Clue::Order1 | Clue::Order2 | Clue::Order3 => {
            let piece = clue.piece().expect("é um dos três");
            // Sem "1ª": a fonte dos painéis não tem o ordinal.
            let line = |i: usize| {
                let which = ["Primeira", "Segunda", "Terceira", "Quarta", "Quinta", "Sexta"][i];
                format!("{which}: alavanca {}", s.breakers[i] + 1)
            };
            let title = ["ORDEM DO QUADRO 1/3", "ORDEM DO QUADRO 2/3", "ORDEM DO QUADRO 3/3"][piece];
            (title, vec![line(piece * 2), line(piece * 2 + 1)])
        }
        Clue::PostIt => ("TELÃO", vec![s.keypad.map(|d| d.to_string()).join(" "), "NÃO APAGAR".into()]),
    }
}

/// Os controles de um toque.
pub fn controls_of(press: Press) -> Controls {
    let c = Controls::default();
    match press {
        Press::Left => Controls { step: -1, ..c },
        Press::Right => Controls { step: 1, ..c },
        Press::Up => Controls { lift: -1, ..c },
        Press::Down => Controls { lift: 1, ..c },
        Press::Use => Controls { use_pressed: true, ..c },
    }
}

impl CluePlace {
    /// Onde desenhar: o modelo é feito de pé, virado para +Z.
    pub fn place(&self) -> Transform {
        placed(self.at, v3(if self.flat { -90.0 } else { 0.0 }, self.turn, 0.0))
    }
}

impl Mesh {
    /// Um papel com pista: maior e mais claro que o lixo do chão, com as linhas escritas.
    pub fn clue_sheet(&mut self, at: Transform, post_it: bool) {
        let (width, height) = clue_size(if post_it { Clue::PostIt } else { Clue::Diagram });
        let tint = if post_it { v3(1.0, 0.82, 0.2) } else { v3(0.96, 0.94, 0.84) };
        self.panel(at.mul(placed_yaw(v3(0.0, 0.0, 0.004), 0.0)), width, height, Look { tint, ..SHEET });
        // A tarja vermelha separa a pista dos papéis de enfeite das mesas.
        if !post_it {
            let band = v3(0.0, height * 0.39, 0.007);
            self.panel(at.mul(placed_yaw(band, 0.0)), width * 0.9, height * 0.12, Look { tint: v3(0.85, 0.1, 0.08), ..SHEET });
        }
        for i in 0..4 {
            let y = height * (0.21 - 0.15 * i as f32);
            let line = width * if i == 3 { 0.4 } else { 0.68 };
            let start = v3((line - width * 0.68) * 0.5, y, 0.006);
            self.panel(at.mul(placed_yaw(start, 0.0)), line, height * 0.035, Look { tint: v3(0.08, 0.08, 0.14), ..SHEET });
        }
    }
}

impl Mesh {
    /// Uma estrela de três riscos, que se vê de qualquer lado.
    pub fn glint(&mut self, at: Transform, look: Look) {
        let (long, thin) = (0.16, 0.022);
        for size in [v3(long, thin, thin), v3(thin, long, thin), v3(thin, thin, long)] {
            self.box_of(at, size, Vec3::ZERO, look)
        }
        self.box_of(at, v3(0.05, 0.05, 0.05), Vec3::ZERO, look)
    }
}

impl Office {
    pub fn clue_place(&self, clue: Clue) -> CluePlace {
        let hung = self.papers.iter().find(|(other, _)| *other == clue).map(|(_, place)| *place);
        hung.unwrap_or_else(|| clue_place(clue, self.puzzles.solutions.rooms))
    }

    /// A caixa que `E` pega.
    pub fn clue_box(&self, clue: Clue) -> Solid {
        let p = self.clue_place(clue);
        if p.flat {
            Solid::centered(p.at.add(v3(0.0, 0.05, 0.0)), v3(0.45, 0.2, 0.45), 0)
        } else {
            Solid::turned(p.at, radians(p.turn), v3(0.0, 0.0, 0.05), v3(0.4, 0.45, 0.12), 0)
        }
    }

    pub fn open_panel(&mut self, job: Job) {
        if self.sabotage.is_done(job) {
            return;
        }
        self.puzzles.rest_hand();
        self.puzzles.want(job);
        self.briefing = !self.puzzles.knows(job);
        self.panel = Some(Panel::Job(job));
        self.panel_alarm = 0.0;
        self.working = None;
        self.sting(S_FLASHLIGHT, -12.0)
    }

    /// Ler é guardar: daí em diante está no celular.
    pub fn read_clue(&mut self, clue: Clue) {
        if !self.puzzles.has_read(clue) {
            self.puzzles.read_clue(clue);
            self.notice("Anotado no celular, em Pistas.")
        }
        self.panel = Some(Panel::Clue(clue));
        self.working = None;
        self.sting(S_PICKUP, -6.0)
    }

    pub fn close_panel(&mut self) {
        if self.panel.take().is_some() {
            self.puzzles.holding = None;
        }
    }

    pub fn press_panel(&mut self, job: Job, press: Press) {
        let at = job.stand().point(v3(0.0, 1.4, 0.1));
        if job == Job::Mail {
            self.typing_left = 0.35;
        }
        match self.puzzles.press(job, press) {
            Outcome::Nothing => self.sting(S_FLASHLIGHT, -22.0),
            Outcome::Step => self.sound(S_SWITCH, at, -6.0),
            Outcome::Solved => {
                self.close_panel();
                self.finish_job(job)
            }
            Outcome::Wrong => {
                self.panel_alarm = ALARM_SECONDS;
                self.puzzle_noise = Some(job.stand().at);
                self.sound(S_DENIED, at, 4.0);
                self.loud_noise(job.stand().at)
            }
        }
    }

    /// Com o painel aberto as teclas são dele: sobram o agachar e a lanterna. O andar não espera.
    pub fn tick_panel(&mut self, delta: f32, c: Controls) -> Controls {
        self.panel_alarm = (self.panel_alarm - delta).max(0.0);
        self.typing_left = (self.typing_left - delta).max(0.0);
        if self.typing_left > 0.0 {
            self.cues.push(Cue::Keep { id: S_TYPING, at: Job::Mail.stand().point(Vec3::Y), db: -8.0 })
        }
        let Some(panel) = self.panel else {
            return c;
        };
        // O celular, a planta e a mochila tomam o lugar dele.
        if c.phone_pressed || c.plan_pressed || c.pack_pressed || self.player.spot.is_some() {
            self.close_panel();
            return c;
        }
        match panel {
            Panel::Clue(_) if c.use_pressed => self.close_panel(),
            Panel::Clue(_) => {}
            // A lista do que falta: `E` fecha e vai procurar; uma seta mostra o painel.
            Panel::Job(_) if self.briefing => {
                if c.use_pressed {
                    self.close_panel()
                } else if c.step != 0 || c.lift != 0 {
                    self.briefing = false
                }
            }
            Panel::Job(job) => {
                let presses = [
                    (c.step < 0, Press::Left),
                    (c.step > 0, Press::Right),
                    (c.lift < 0, Press::Up),
                    (c.lift > 0, Press::Down),
                    (c.use_pressed, Press::Use),
                ];
                for (_, press) in presses.into_iter().filter(|(is_pressed, _)| *is_pressed) {
                    if self.panel.is_some() {
                        self.press_panel(job, press)
                    }
                }
            }
        }
        Controls {
            ahead: 0.0,
            right: 0.0,
            run: false,
            aim: false,
            use_pressed: false,
            use_held: false,
            throw_pressed: false,
            fire_pressed: false,
            fire_held: false,
            slam_pressed: false,
            slot_pressed: None,
            step: 0,
            lift: 0,
            turn: 0.0,
            tilt: 0.0,
            ..c
        }
    }

    /// O toque que daria quem leu os papéis, para quem joga sozinho.
    pub fn known_press(&self) -> Option<Press> {
        let Some(Panel::Job(job)) = self.panel else {
            return None;
        };
        if !self.puzzles.knows(job) {
            return None;
        }
        self.puzzles.next_press(job, &self.puzzles.solutions)
    }
}
