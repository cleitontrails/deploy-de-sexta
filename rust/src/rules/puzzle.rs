//! Os puzzles das sabotagens: as soluções sorteadas, o que cada toque faz no painel e os papéis já
//! lidos. Só regras: nada de andar, barulho nem desenho.
//!
//! Tudo o que um salvamento precisa está em `Puzzles` e são números e sim-ou-não; as soluções saem de
//! novo da mesma semente.

use crate::prelude::*;

pub const CODE: usize = 4;
pub const CABLES: usize = 4;
pub const LEVERS: usize = 6;
/// Das salas de vidro, quantas podem guardar um pedaço da ordem.
pub const ROOMS_FOR_PIECES: usize = 11;
/// O teclado: 1 a 9, apagar, 0 e um vazio, em três colunas.
pub const KEYPAD: [Option<u8>; 12] =
    [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(ERASE), Some(0), None];
pub const ERASE: u8 = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Solutions {
    pub terminal: [u8; CODE],
    pub keypad: [u8; CODE],
    /// A porta de cada cabo.
    pub cables: [u8; CABLES],
    /// As alavancas, na ordem de subir.
    pub breakers: [u8; LEVERS],
    /// Em quais salas ficaram os três pedaços.
    pub rooms: [u8; 3],
    /// E a chave da despensa numa quarta.
    pub pantry: u8,
}

impl Solutions {
    pub fn draw(seed: usize) -> Solutions {
        // Um sorteio à parte: o resto da noite continua igual para a mesma semente.
        let mut rng = Rng::seeded(seed as u64 * 131 + 7103);
        let mut digits = || [0; CODE].map(|_: u8| rng.below(10) as u8);
        let (terminal, keypad) = (digits(), digits());
        let mut cables = [0, 1, 2, 3];
        rng.shuffle(&mut cables);
        let mut breakers = [0, 1, 2, 3, 4, 5];
        rng.shuffle(&mut breakers);
        let mut rooms: [u8; ROOMS_FOR_PIECES] = std::array::from_fn(|i| i as u8);
        rng.shuffle(&mut rooms);
        Solutions { terminal, keypad, cables, breakers, rooms: [rooms[0], rooms[1], rooms[2]], pantry: rooms[3] }
    }
}

/// Um papel com pista.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clue {
    /// Os dois primeiros dígitos do terminal.
    MailStart,
    MailEnd,
    Diagram,
    /// As duas primeiras alavancas.
    Order1,
    Order2,
    Order3,
    PostIt,
}

pub const CLUES: [Clue; 7] =
    [Clue::MailStart, Clue::MailEnd, Clue::Diagram, Clue::Order1, Clue::Order2, Clue::Order3, Clue::PostIt];

impl Clue {
    pub fn job(self) -> Job {
        match self {
            Clue::MailStart | Clue::MailEnd => Job::Mail,
            Clue::Diagram => Job::Network,
            Clue::Order1 | Clue::Order2 | Clue::Order3 => Job::Power,
            Clue::PostIt => Job::Screen,
        }
    }

    /// Como a lista do que foi lido o chama.
    pub fn name(self) -> &'static str {
        match self {
            Clue::MailStart => "senha do ponto, 1ª metade",
            Clue::MailEnd => "senha do ponto, 2ª metade",
            Clue::Diagram => "desenho dos cabos",
            Clue::Order1 => "ordem 1/3",
            Clue::Order2 => "ordem 2/3",
            Clue::Order3 => "ordem 3/3",
            Clue::PostIt => "papel amarelo",
        }
    }

    /// Qual dos três pedaços, de 0 a 2.
    pub fn piece(self) -> Option<usize> {
        match self {
            Clue::Order1 => Some(0),
            Clue::Order2 => Some(1),
            Clue::Order3 => Some(2),
            _ => None,
        }
    }
}

/// Um toque no painel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Left,
    Right,
    Up,
    Down,
    Use,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    /// Só andou pelo painel.
    Nothing,
    /// Mexeu em algo.
    Step,
    Solved,
    Wrong,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Puzzles {
    pub solutions: Solutions,
    pub read: [bool; CLUES.len()],
    /// Os que um painel já pediu: estão a procurar.
    pub wanted: [bool; CLUES.len()],
    pub terminal: [u8; CODE],
    pub typed: [u8; CODE],
    pub typed_len: usize,
    /// A porta em que cada cabo está.
    pub cables: [Option<u8>; CABLES],
    /// Quantas alavancas estão em cima; são as primeiras da ordem.
    pub flipped: usize,
    /// Onde a mão está no painel aberto, e o cabo que ela segura. Não se salvam.
    pub cursor: usize,
    pub holding: Option<usize>,
}

fn around(at: usize, step: isize, count: usize) -> usize {
    (at as isize + step).rem_euclid(count as isize) as usize
}

impl Puzzles {
    pub fn new(seed: usize) -> Puzzles {
        Puzzles {
            solutions: Solutions::draw(seed),
            read: [false; CLUES.len()],
            wanted: [false; CLUES.len()],
            terminal: [0; CODE],
            typed: [0; CODE],
            typed_len: 0,
            cables: [None; CABLES],
            flipped: 0,
            cursor: 0,
            holding: None,
        }
    }

    /// A mão volta ao começo: ao abrir um painel.
    pub fn rest_hand(&mut self) {
        self.cursor = 0;
        self.holding = None;
    }

    pub fn has_read(&self, clue: Clue) -> bool {
        self.read[clue as usize]
    }

    pub fn is_wanted(&self, clue: Clue) -> bool {
        self.wanted[clue as usize]
    }

    /// Um painel pediu o que falta para esta.
    pub fn want(&mut self, job: Job) {
        for clue in CLUES {
            self.wanted[clue as usize] |= clue.job() == job && !self.has_read(clue);
        }
    }

    pub fn read_clue(&mut self, clue: Clue) {
        self.read[clue as usize] = true;
    }

    /// O primeiro papel que ainda falta para esta.
    pub fn missing(&self, job: Job) -> Option<Clue> {
        CLUES.into_iter().find(|clue| clue.job() == job && !self.has_read(*clue))
    }

    pub fn knows(&self, job: Job) -> bool {
        self.missing(job).is_none()
    }

    pub fn is_up(&self, lever: usize) -> bool {
        self.solutions.breakers[..self.flipped].contains(&(lever as u8))
    }

    pub fn press(&mut self, job: Job, press: Press) -> Outcome {
        match job {
            Job::Mail => self.press_terminal(press),
            Job::Screen => self.press_keypad(press),
            Job::Network => self.press_cables(press),
            Job::Power => self.press_levers(press),
        }
    }

    /// Lados trocam de casa, cima e baixo giram o dígito, `E` envia.
    fn press_terminal(&mut self, press: Press) -> Outcome {
        let digit = &mut self.terminal[self.cursor % CODE];
        match press {
            Press::Up => *digit = (*digit + 1) % 10,
            Press::Down => *digit = (*digit + 9) % 10,
            Press::Left => self.cursor = around(self.cursor, -1, CODE),
            Press::Right => self.cursor = around(self.cursor, 1, CODE),
            Press::Use if self.terminal == self.solutions.terminal => return Outcome::Solved,
            Press::Use => return Outcome::Wrong,
        }
        Outcome::Nothing
    }

    fn press_keypad(&mut self, press: Press) -> Outcome {
        match press {
            Press::Left => self.cursor = around(self.cursor, -1, KEYPAD.len()),
            Press::Right => self.cursor = around(self.cursor, 1, KEYPAD.len()),
            Press::Up => self.cursor = around(self.cursor, -3, KEYPAD.len()),
            Press::Down => self.cursor = around(self.cursor, 3, KEYPAD.len()),
            Press::Use => match KEYPAD[self.cursor % KEYPAD.len()] {
                None => {}
                Some(ERASE) => {
                    self.typed_len = self.typed_len.saturating_sub(1);
                    return Outcome::Step;
                }
                Some(digit) => {
                    self.typed[self.typed_len] = digit;
                    self.typed_len += 1;
                    if self.typed_len < CODE {
                        return Outcome::Step;
                    }
                    self.typed_len = 0;
                    return if self.typed == self.solutions.keypad { Outcome::Solved } else { Outcome::Wrong };
                }
            },
        }
        Outcome::Nothing
    }

    /// Sem cabo na mão, a mão percorre os cabos; com um, percorre as portas.
    fn press_cables(&mut self, press: Press) -> Outcome {
        match press {
            Press::Up | Press::Left => self.cursor = around(self.cursor, -1, CABLES),
            Press::Down | Press::Right => self.cursor = around(self.cursor, 1, CABLES),
            Press::Use => match self.holding {
                None => {
                    // Pegar o que já está ligado o solta.
                    let cable = self.cursor % CABLES;
                    self.cables[cable] = None;
                    self.holding = Some(cable);
                    self.cursor = 0;
                    return Outcome::Step;
                }
                Some(cable) => {
                    let port = (self.cursor % CABLES) as u8;
                    if self.cables.contains(&Some(port)) {
                        return Outcome::Nothing;
                    }
                    self.cables[cable] = Some(port);
                    self.holding = None;
                    self.cursor = cable;
                    if self.cables.iter().any(Option::is_none) {
                        return Outcome::Step;
                    }
                    if self.cables == self.solutions.cables.map(Some) {
                        return Outcome::Solved;
                    }
                    self.cables = [None; CABLES];
                    return Outcome::Wrong;
                }
            },
        }
        Outcome::Nothing
    }

    fn press_levers(&mut self, press: Press) -> Outcome {
        match press {
            Press::Left | Press::Up => self.cursor = around(self.cursor, -1, LEVERS),
            Press::Right | Press::Down => self.cursor = around(self.cursor, 1, LEVERS),
            Press::Use => {
                let lever = self.cursor % LEVERS;
                if self.is_up(lever) {
                    return Outcome::Nothing;
                }
                if self.solutions.breakers[self.flipped] as usize != lever {
                    self.flipped = 0;
                    return Outcome::Wrong;
                }
                self.flipped += 1;
                return if self.flipped == LEVERS { Outcome::Solved } else { Outcome::Step };
            }
        }
        Outcome::Nothing
    }

    /// O toque que daria agora quem tem esta resposta na cabeça. Os robôs passam a do que leram.
    pub fn next_press(&self, job: Job, answer: &Solutions) -> Option<Press> {
        // Para a direita até chegar: todos os painéis dão a volta.
        let go = |wanted: usize, then: Press| if self.cursor == wanted { then } else { Press::Right };
        Some(match job {
            Job::Mail => {
                let column = self.cursor % CODE;
                if self.terminal == answer.terminal {
                    Press::Use
                } else if self.terminal[column] == answer.terminal[column] {
                    Press::Right
                } else {
                    Press::Up
                }
            }
            Job::Screen => {
                let typed = &self.typed[..self.typed_len];
                let digit = if answer.keypad.starts_with(typed) { answer.keypad[self.typed_len] } else { ERASE };
                go(KEYPAD.iter().position(|key| *key == Some(digit))?, Press::Use)
            }
            Job::Network => match self.holding {
                Some(cable) => go(answer.cables[cable] as usize, Press::Use),
                None => {
                    let cable = (0..CABLES).find(|i| self.cables[*i] != Some(answer.cables[*i]))?;
                    go(cable, Press::Use)
                }
            },
            Job::Power => go(*answer.breakers.get(self.flipped)? as usize, Press::Use),
        })
    }
}
