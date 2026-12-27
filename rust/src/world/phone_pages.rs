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
    /// O painel a que a pista serve.
    pub job: Option<Job>,
}

fn entry(heading: &str, text: &str, tone: Tone) -> Entry {
    Entry { heading: heading.to_string(), text: text.to_string(), tone, ..Entry::default() }
}

/// As entradas de pistas, sem o desenho dos cabos: o que se procura e o que os papéis lidos dizem.
pub fn clue_notes(o: &Office) -> Vec<Entry> {
    let p = &o.puzzles;
    let of = |job, e: Entry| Entry { job: Some(job), ..e };
    let mut all: Vec<Entry> = o
        .marks()
        .iter()
        .map(|(clue, _)| of(clue.job(), entry("A procurar", o.clue_place(*clue).hint, Tone::Gold)))
        .collect();
    let digit = |clue, d: u8| if p.has_read(clue) { d.to_string() } else { "_".to_string() };
    let mut known = |job, heading: &str, text: String| all.push(of(job, entry(heading, &text, Tone::Plain)));
    if p.has_read(Clue::MailStart) || p.has_read(Clue::MailEnd) {
        let word = |i: usize| digit(if i < 2 { Clue::MailStart } else { Clue::MailEnd }, p.solutions.terminal[i]);
        known(Job::Mail, "Senha do ponto", [0, 1, 2, 3].map(word).join(" "))
    }
    if p.has_read(Clue::PostIt) {
        known(Job::Screen, "Senha do telão", p.solutions.keypad.map(|d| d.to_string()).join(" "))
    }
    let pieces = [Clue::Order1, Clue::Order2, Clue::Order3];
    if pieces.iter().any(|clue| p.has_read(*clue)) {
        let lever = |i: usize| digit(pieces[i / 2], p.solutions.breakers[i] + 1);
        known(Job::Power, "Ordem das alavancas", [0, 1, 2, 3, 4, 5].map(lever).join(" "))
    }
    all
}

/// A que distância de um painel o celular já abre na pista dele.
const BEFORE_PANEL: f32 = 2.5;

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

    /// O desenho dos cabos vem primeiro: é o que não dá para decorar.
    fn clue_entries(&self) -> Vec<Entry> {
        let mut all = Vec::new();
        if self.puzzles.has_read(Clue::Diagram) {
            let heading = "Desenho dos cabos".to_string();
            all.push(Entry { heading, extra: Extra::Diagram, job: Some(Job::Network), ..Entry::default() })
        }
        all.extend(clue_notes(self));
        if all.is_empty() {
            all.push(entry("Nada ainda", "Um painel aberto diz que papel procurar.", Tone::Plain))
        }
        all
    }

    /// A resposta que se tem para um painel, se algum papel dele foi lido.
    pub fn clue_card(&self, job: Job) -> Option<Entry> {
        self.clue_entries().into_iter().find(|e| e.job == Some(job) && e.tone != Tone::Gold)
    }

    /// Diante de um painel por sabotar, o celular abre na pista dele: a resposta, ou onde procurar.
    pub(crate) fn turn_to_panel_clue(&mut self) {
        let near = |job: &Job| !self.sabotage.is_done(*job) && flat_distance(self.player.at, job.stand().at) <= BEFORE_PANEL;
        let Some(job) = JOBS.into_iter().find(near) else { return };
        let entries = self.clue_entries();
        let found = entries
            .iter()
            .position(|e| e.job == Some(job) && e.tone != Tone::Gold)
            .or_else(|| entries.iter().position(|e| e.job == Some(job)));
        if let Some(at) = found {
            self.player.handset.page = PhonePage::Clues;
            self.player.handset.scroll = at;
        }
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
