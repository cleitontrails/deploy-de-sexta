//! What everybody says. The words are the ones approved in `docs/roteiro.json`, read as they are: here is
//! only where each group of lines is, and the order of the conversations.

use crate::prelude::*;
use std::sync::OnceLock;

const FILE: &str = include_str!("../../docs/roteiro.json");

/// Lines for one moment of one character: the place of the character in the file, and how the name of the
/// moment begins.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pool(pub usize, pub &'static str);

pub const LEO_START: Pool = Pool(0, "Começo");
pub const LEO_EXPLORES: Pool = Pool(0, "Explorando");
pub const LEO_IN_THE_DARK: Pool = Pool(0, "Sem luz");
pub const LEO_AFRAID: Pool = Pool(0, "Vendo");
pub const LEO_HIDDEN: Pool = Pool(0, "Escondido");
pub const LEO_ESCAPED: Pool = Pool(0, "Depois de escapar");
pub const LEO_AT_THE_PC: Pool = Pool(0, "No PC");
pub const LEO_FIGHT: Pool = Pool(0, "Arma");

pub const PARTNER_FOLLOWS: Pool = Pool(1, "Te seguindo");
pub const PARTNER_WAITS: Pool = Pool(1, "Mandado");
pub const PARTNER_DANGER: Pool = Pool(1, "Perigo");
pub const PARTNER_LEAVES: Pool = Pool(1, "Indo embora");

pub const HE_ARRIVES: Pool = Pool(5, "Chegando");
pub const HE_ROAMS: Pool = Pool(5, "Rondando");
pub const HE_SPOTS: Pool = Pool(5, "Te viu");
pub const HE_CHASES: Pool = Pool(5, "Perseguindo");
pub const HE_SEARCHES: Pool = Pool(5, "Procurando");
pub const HE_KNOCKS: Pool = Pool(5, "Batendo");
pub const HE_MEETS: Pool = Pool(5, "Reunião");
pub const HE_CATCHES: Pool = Pool(5, "Ao te pegar");
pub const HE_FIGHTS: Pool = Pool(5, "No confronto");
pub const HE_FALLS: Pool = Pool(5, "Caindo");

pub const FROM_THE_BOARD: Pool = Pool(6, "Diretoria");
pub const FROM_THE_TEAM: Pool = Pool(6, "Grupo");
pub const FROM_THE_SYSTEM: Pool = Pool(6, "Alertas");

pub const OBJECTIVES: Pool = Pool(7, "Objetivos");
pub const ENDINGS: Pool = Pool(7, "Finais");

impl Who {
    /// What this colleague says at a moment.
    pub fn pool(self, moment: &'static str) -> Pool {
        Pool([2, 3, 4, 1][self.index()], moment)
    }
}

pub const FIRST_MEETING: &str = "Primeiro encontro";
pub const STUCK: &str = "Enquanto espera";
pub const FREED: &str = "Solto";
pub const HE_LEFT: &str = "Depois que ele";
pub const LEO_ANSWERS: &str = "Resposta do Leo";

/// One moment of the file.
struct Moment {
    character: usize,
    name: String,
    lines: Vec<String>,
}

/// The file only has texts inside of lists, inside of moments, inside of characters.
fn read(file: &str) -> Vec<Moment> {
    let mut all: Vec<Moment> = Vec::new();
    let (mut characters, mut depth, mut in_list) = (0, 0, false);
    let mut letters = file.chars();
    while let Some(c) = letters.next() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '[' => in_list = true,
            ']' => in_list = false,
            '"' => {
                let mut text = String::new();
                while let Some(c) = letters.next() {
                    match c {
                        '"' => break,
                        '\\' => text.extend(letters.next()),
                        _ => text.push(c),
                    }
                }
                if in_list {
                    if let Some(moment) = all.last_mut() {
                        moment.lines.push(text)
                    }
                } else if depth == 1 {
                    characters += 1
                } else {
                    all.push(Moment { character: characters - 1, name: text, lines: Vec::new() })
                }
            }
            _ => {}
        }
    }
    all
}

/// With the names that whoever has the game chose.
fn script() -> &'static [Moment] {
    static SCRIPT: OnceLock<Vec<Moment>> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let (written, chosen) = (Names::parse(""), names());
        let pairs: Vec<(&String, &String)> = written
            .coworkers
            .iter()
            .zip(&chosen.coworkers)
            .chain([(&written.manager, &chosen.manager), (&written.deploy_system, &chosen.deploy_system)])
            .filter(|(from, to)| from != to)
            .collect();
        let rename = |text: &mut String| {
            // In two passes: a new name may be the old one of somebody else.
            for (i, (from, _)) in pairs.iter().enumerate() {
                *text = text.replace(from.as_str(), &format!("\u{1}{i}\u{2}"));
                *text = text.replace(&from.to_lowercase(), &format!("\u{1}{i}\u{3}"))
            }
            for (i, (_, to)) in pairs.iter().enumerate() {
                *text = text.replace(&format!("\u{1}{i}\u{2}"), to);
                *text = text.replace(&format!("\u{1}{i}\u{3}"), &to.to_lowercase())
            }
        };
        let mut all = read(FILE);
        for moment in &mut all {
            rename(&mut moment.name);
            moment.lines.iter_mut().for_each(rename)
        }
        all
    })
}

/// The lines of a moment; none if the file does not have it, which the tests look for.
pub fn lines_of(pool: Pool) -> &'static [String] {
    let found = script().iter().find(|m| m.character == pool.0 && m.name.starts_with(pool.1));
    found.map_or(&[], |m| &m.lines)
}

/// The lines that are said outside of the first meetings, each one once in a match. The others of the file were
/// cut: people who talk all the time frighten nobody.
const SPOKEN: [(Pool, &[usize]); 37] = [
    (LEO_START, &[0, 3]),
    (LEO_EXPLORES, &[1, 3]),
    (LEO_IN_THE_DARK, &[1, 2]),
    (LEO_AFRAID, &[0, 2]),
    (LEO_HIDDEN, &[0]),
    (LEO_ESCAPED, &[1]),
    (LEO_AT_THE_PC, &[1, 3]),
    (LEO_FIGHT, &[1, 2, 4, 5]),
    (PARTNER_FOLLOWS, &[3, 4]),
    (PARTNER_WAITS, &[0]),
    (PARTNER_DANGER, &[0, 1]),
    (PARTNER_LEAVES, &[0]),
    (Pool(2, STUCK), &[2]),
    (Pool(2, FREED), &[2]),
    (Pool(3, STUCK), &[0]),
    (Pool(3, FREED), &[2]),
    (Pool(4, STUCK), &[0]),
    (Pool(4, FREED), &[1]),
    (HE_ARRIVES, &[0, 1, 2]),
    (HE_ROAMS, &[1, 3, 4, 5]),
    (HE_SPOTS, &[0, 1, 2]),
    (HE_CHASES, &[0, 1, 3]),
    (HE_SEARCHES, &[1, 2]),
    (HE_KNOCKS, &[0]),
    (HE_MEETS, &[0, 1, 2]),
    (Pool(1, HE_LEFT), &[0]),
    (Pool(2, HE_LEFT), &[0]),
    (Pool(3, HE_LEFT), &[0]),
    (Pool(4, HE_LEFT), &[0]),
    (HE_CATCHES, &[0, 1, 2]),
    (HE_FIGHTS, &[0, 1, 2]),
    (HE_FALLS, &[0, 1]),
    (FROM_THE_BOARD, &[0]),
    (FROM_THE_TEAM, &[1, 2, 3]),
    (FROM_THE_SYSTEM, &[0]),
    (OBJECTIVES, &[0, 1, 2, 3, 4, 5, 6]),
    (ENDINGS, &[0, 1, 2, 3, 4]),
];

/// Which lines of a moment are in the game.
pub fn spoken(pool: Pool) -> &'static [usize] {
    SPOKEN.iter().find(|(of, _)| *of == pool).map_or(&[], |(_, lines)| lines)
}

pub fn line_of(pool: Pool, i: usize) -> &'static str {
    lines_of(pool).get(i).map_or("", String::as_str)
}

/// The whole name of a moment: who sends the messages of the phone.
pub fn name_of(pool: Pool) -> &'static str {
    let found = script().iter().find(|m| m.character == pool.0 && m.name.starts_with(pool.1));
    found.map_or("", |m| &m.name)
}

/// How long somebody takes to read it.
pub fn reading_seconds(text: &str) -> f32 {
    (1.1 + text.chars().count() as f32 * 0.047).clamp(1.8, 5.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Speaker {
    /// The player.
    Leo,
    Daniel,
    Crew(Who),
}

impl Speaker {
    pub fn name(self) -> &'static str {
        match self {
            Speaker::Leo => "Leo",
            Speaker::Daniel => &names().manager,
            Speaker::Crew(who) => who.name(),
        }
    }
}

/// One line of a conversation: whether the player says it, the group and the place in it.
type Turn = (bool, &'static str, usize);

const fn them(i: usize) -> Turn {
    (false, FIRST_MEETING, i)
}

const fn leo(i: usize) -> Turn {
    (true, LEO_ANSWERS, i)
}

/// The first meeting with each one, by `Who::index`: the questions before their answers. Short on purpose:
/// what is not here is still in the file, and nobody says it.
const MEETINGS: [&[Turn]; 4] = [
    &[them(1), leo(0), them(3), them(4)],
    &[them(1), leo(2), them(2), leo(0), them(3)],
    &[them(0), leo(0), (false, LEO_ANSWERS, 1), them(3)],
    &[them(1), leo(0), them(4), them(3)],
];

/// Where in `FIRST_MEETING` each one tells a piece of the password.
const PIECE_LINES: [usize; 4] = [4, 3, 3, 4];

/// The turn `i` of the first meeting: who speaks, the text, and whether it has the piece of the password.
pub fn meeting_turn(who: Who, i: usize) -> Option<(Speaker, &'static str, bool)> {
    let (is_leo, moment, line) = *MEETINGS[who.index()].get(i)?;
    let speaker = if is_leo { Speaker::Leo } else { Speaker::Crew(who) };
    let has_piece = moment == FIRST_MEETING && line == PIECE_LINES[who.index()];
    Some((speaker, line_of(who.pool(moment), line), has_piece))
}

pub fn piece_line(who: Who) -> &'static str {
    line_of(who.pool(FIRST_MEETING), PIECE_LINES[who.index()])
}

/// A letter and a digit for each of the four, without the ones that look alike.
pub fn draw_password(rng: &mut Rng) -> [String; 4] {
    const LETTERS: &[u8] = b"ACDEFHJKLMNPRTUVWXY";
    const DIGITS: &[u8] = b"2345679";
    std::array::from_fn(|_| {
        let pick = |all: &[u8], i: usize| char::from(all[i]);
        let (letter, digit) = (rng.below(LETTERS.len()), rng.below(DIGITS.len()));
        [pick(LETTERS, letter), pick(DIGITS, digit)].iter().collect()
    })
}

/// Puts the pieces of this match where the script has their places.
pub fn with_pieces(text: &str, password: &[String; 4]) -> String {
    let mut text = text.to_string();
    for (i, piece) in password.iter().enumerate() {
        text = text.replace(&format!("{{SENHA{}}}", i + 1), piece)
    }
    text
}
