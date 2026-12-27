//! O texto das páginas do celular: mensagens, pistas e objetivos.

use crate::prelude::*;

/// O que vai além do texto numa entrada.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Extra {
    #[default]
    Nothing,
    /// O desenho dos cabos.
    Diagram,
    /// A chave dos símbolos do mapa.
    Legend,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tone {
    #[default]
    Plain,
    /// O que ainda se procura ou falta ler.
    Gold,
    Done,
}

#[derive(Clone, Default)]
pub struct Entry {
    pub heading: String,
    pub text: String,
    pub tone: Tone,
    pub extra: Extra,
}

fn entry(heading: &str, text: &str, tone: Tone) -> Entry {
    Entry { heading: heading.to_string(), text: text.to_string(), tone, extra: Extra::Nothing }
}

/// As entradas de pistas, sem o desenho dos cabos: o que se procura, o que já se sabe e o que foi lido.
pub fn clue_notes(o: &Office) -> Vec<(String, String)> {
    let p = &o.puzzles;
    let mut all: Vec<(String, String)> =
        o.marks().iter().map(|(clue, _)| ("A procurar".to_string(), o.clue_place(*clue).hint.to_string())).collect();
    let digit = |clue, d: u8| if p.has_read(clue) { d.to_string() } else { "_".to_string() };
    if p.has_read(Clue::MailStart) || p.has_read(Clue::MailEnd) {
        let word = |i: usize| digit(if i < 2 { Clue::MailStart } else { Clue::MailEnd }, p.solutions.terminal[i]);
        all.push(("Senha do ponto".to_string(), [0, 1, 2, 3].map(word).join(" ")))
    }
    if p.has_read(Clue::PostIt) {
        all.push(("Senha do telão".to_string(), p.solutions.keypad.map(|d| d.to_string()).join(" ")))
    }
    let pieces = [Clue::Order1, Clue::Order2, Clue::Order3];
    if pieces.iter().any(|clue| p.has_read(*clue)) {
        let lever = |i: usize| digit(pieces[i / 2], p.solutions.breakers[i] + 1);
        all.push(("Ordem das alavancas".to_string(), [0, 1, 2, 3, 4, 5].map(lever).join(" ")))
    }
    let read: Vec<&str> = CLUES.into_iter().filter(|clue| p.has_read(*clue)).map(Clue::name).collect();
    if !read.is_empty() {
        all.push(("Lidos".to_string(), read.join("; ")))
    }
    all
}

impl Office {
    /// O que fazer agora, em poucas palavras: a lista do que há vai ao lado.
    pub fn short_objective(&self) -> String {
        if self.mission.step() != Goal::Sabotage {
            return self.objective();
        }
        let power = if self.sabotage.is_done(Job::Power) { "" } else { " O quadro geral é obrigatório." };
        format!("Sabote o {}: faltam {}.{power}", names().manager, self.sabotage.still_needed())
    }

    /// As mensagens que ainda não foram vistas na página delas, as que esperam na fila inclusive.
    pub fn unread_messages(&self) -> usize {
        self.speech.unread()
    }

    /// As entradas de uma página de texto; o mapa não tem nenhuma.
    pub fn page_entries(&self, page: PhonePage) -> Vec<Entry> {
        match page {
            PhonePage::Map => Vec::new(),
            PhonePage::Messages => self.message_entries(),
            PhonePage::Clues => self.clue_entries(),
            PhonePage::Objectives => self.objective_entries(),
        }
    }

    fn message_entries(&self) -> Vec<Entry> {
        let read = &self.speech.read;
        let new = read.len().saturating_sub(self.player.handset.new_from);
        let all: Vec<Entry> = read
            .iter()
            .rev()
            .enumerate()
            .map(|(i, (sender, text))| {
                let fresh = i < new;
                entry(&format!("{}{sender}", if fresh { "* " } else { "" }), text, if fresh { Tone::Gold } else { Tone::Plain })
            })
            .collect();
        if all.is_empty() { vec![entry("Sem mensagens", "O que chegar fica guardado aqui.", Tone::Plain)] } else { all }
    }

    fn clue_entries(&self) -> Vec<Entry> {
        let mut all: Vec<Entry> = clue_notes(self)
            .iter()
            .map(|(heading, text)| entry(heading, text, if heading == "A procurar" { Tone::Gold } else { Tone::Plain }))
            .collect();
        if self.puzzles.has_read(Clue::Diagram) {
            all.push(Entry { heading: "Cabos".to_string(), extra: Extra::Diagram, ..Entry::default() })
        }
        if all.is_empty() {
            all.push(entry("Nada ainda", "Um painel aberto diz que papel procurar.", Tone::Plain))
        }
        all
    }

    fn objective_entries(&self) -> Vec<Entry> {
        let mut all = Vec::new();
        if self.mission.step() == Goal::Sabotage {
            all.push(entry("Agora", &self.short_objective(), Tone::Gold));
            for job in JOBS {
                let done = self.sabotage.is_done(job);
                let status = self.job_status(job);
                let (name, state) = status.split_once(": ").unwrap_or((status.as_str(), ""));
                all.push(entry(name, state, if done { Tone::Done } else { Tone::Plain }))
            }
            all.push(entry("Para sair", "Sabotar, resolver com ele, pegar o crachá e ir à escada.", Tone::Plain))
        } else {
            all.push(entry("Agora", &self.objective(), Tone::Gold))
        }
        all.push(Entry { heading: "Símbolos".to_string(), extra: Extra::Legend, ..Entry::default() });
        all
    }
}
