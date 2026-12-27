//! As páginas do celular: a ordem delas e o que cada uma diz.

use crate::prelude::*;

fn night() -> Office {
    let mut o = new_office(1);
    o.without_daniel();
    o
}

fn with_phone() -> Office {
    let mut o = night();
    o.player.handset = Handset::held(1.0);
    o
}

fn press(o: &mut Office, c: Controls) {
    o.tick(STEP, c)
}

fn space(o: &mut Office) {
    press(o, Controls { fire_pressed: true, ..Controls::default() })
}

#[test]
fn phone_pages_go_round_with_space() {
    let mut o = with_phone();
    let mut pages = vec![o.player.handset.page];
    for _ in 0..PHONE_PAGES.len() {
        space(&mut o);
        pages.push(o.player.handset.page)
    }
    use PhonePage::*;
    assert!(pages == [Objectives, Messages, Clues, Objectives], "{pages:?}");
}

#[test]
fn phone_counts_the_unread_messages_until_their_page_is_seen() {
    let mut o = with_phone();
    // O que a noite já mandou chega e é visto antes.
    stay(&mut o, 40.0);
    o.speech.see();
    o.player.handset.new_from = o.speech.read.len();
    o.send("Portaria", "Primeira");
    o.send("Diretoria", "Segunda");
    stay(&mut o, 20.0);
    assert!(o.unread_messages() == 2, "{}", o.unread_messages());
    space(&mut o);
    assert!(o.player.handset.page == PhonePage::Messages && o.unread_messages() == 0);
    // A mais nova primeiro, as duas marcadas como novas desta vez.
    let entries = o.page_entries(PhonePage::Messages);
    assert!(entries[0].heading == "* Diretoria" && entries[1].heading == "* Portaria");
}

#[test]
fn phone_lists_scroll_one_entry_at_a_time_and_stop_at_the_ends() {
    let mut o = with_phone();
    o.player.handset.page = PhonePage::Objectives;
    let last = o.page_entries(PhonePage::Objectives).len() - 1;
    let step = |o: &mut Office, list_step| press(o, Controls { list_step, ..Controls::default() });
    step(&mut o, -1);
    assert!(o.player.handset.scroll == 0);
    for _ in 0..20 {
        step(&mut o, 1);
    }
    assert!(o.player.handset.scroll == last);
    space(&mut o);
    assert!(o.player.handset.scroll == 0);
}

#[test]
fn phone_objectives_say_what_is_left_in_plain_words() {
    let mut o = night();
    let entries = o.page_entries(PhonePage::Objectives);
    assert!(entries[0].heading == "Agora" && entries[0].text.contains("quadro geral é obrigatório"));
    assert!(entries.iter().filter(|e| e.tone != Tone::Done).count() > JOBS.len());
    o.finish_job(Job::Power);
    assert!(o.page_entries(PhonePage::Objectives).iter().any(|e| e.tone == Tone::Done));
}

fn clue_page(o: &Office) -> Vec<Entry> {
    o.page_entries(PhonePage::Clues)
}

fn read_everything(o: &mut Office) {
    for clue in CLUES {
        o.puzzles.read_clue(clue);
    }
}

/// Guarda o que se leu com as palavras do objeto, e só o que se leu.
#[test]
fn phone_clues_keep_only_what_was_read_in_the_words_of_the_object() {
    let mut o = night();
    assert_eq!(clue_page(&o)[0].heading, "Nada ainda");
    o.open_panel(Job::Mail);
    o.close_panel();
    assert_eq!(clue_page(&o)[0].heading, "Nada ainda", "o painel não põe pista no celular");
    o.puzzles.read_clue(Clue::PostIt);
    o.puzzles.read_clue(Clue::Menu);
    let page = clue_page(&o);
    assert_eq!(page.len(), 2);
    for (entry, clue) in page.iter().zip([Clue::PostIt, Clue::Menu]) {
        let (name, lines) = clue_text(clue, &o.puzzles.solutions);
        assert!(entry.heading == name && entry.text == lines.join("\n"));
    }
}

/// Nem com tudo lido ele junta as partes, em nenhuma página nem no canto do painel.
#[test]
fn phone_never_puts_an_answer_together() {
    for seed in 0..40 {
        let mut o = new_office(seed);
        o.visited = [true; ZONES.len()];
        read_everything(&mut o);
        let s = o.puzzles.solutions;
        let digits = |all: &[u8], add: u8| all.iter().map(|d| (d + add).to_string()).collect::<String>();
        let cables: String = CABLE_NAMES.iter().zip(s.cables).map(|(name, port)| format!("{name}{}", port + 1)).collect();
        let answers = [digits(&s.terminal, 0), digits(&s.breakers, 1), cables];
        let mut entries: Vec<Entry> =
            [PhonePage::Objectives, PhonePage::Messages, PhonePage::Clues].into_iter().flat_map(|p| o.page_entries(p)).collect();
        entries.extend(JOBS.iter().filter_map(|job| o.clue_card(*job)));
        for e in entries {
            let bare: String = format!("{}{}", e.heading, e.text).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
            for answer in &answers {
                assert!(!bare.contains(answer), "semente {seed}: «{}» traz {answer}", e.text);
            }
        }
    }
}

/// Antes de ler qualquer coisa, nenhuma página diz onde está chave, senha ou objeto.
#[test]
fn phone_tells_no_place_before_anything_is_read() {
    let mut o = night();
    for door in [D_STORAGE, D_FIRE_SOUTH, D_PANTRY] {
        (o.doors[door].tried, o.doors[door].locked) = (true, true);
    }
    for job in JOBS {
        o.open_panel(job);
        o.close_panel();
    }
    let pages = [PhonePage::Objectives, PhonePage::Messages, PhonePage::Clues];
    let all: Vec<Entry> = pages.into_iter().flat_map(|p| o.page_entries(p)).collect();
    assert!(all.iter().any(|e| e.text == "Achar um jeito de abrir o depósito."));
    for e in &all {
        let said = format!("{} {}", e.heading, e.text).to_lowercase();
        for word in ["gaveta", "jurídico", "estante", "armário", "mesa comprida", "balcão", "mural", "a procurar"] {
            assert!(!said.contains(word), "{said}");
        }
    }
}

#[test]
fn phone_taken_out_before_a_panel_opens_on_its_clue() {
    let mut o = night();
    read_everything(&mut o);
    for job in JOBS {
        o.player.at = Errand::Task(job).stand(&o);
        o.player.handset = Handset::default();
        o.take_phone_out();
        let hand = o.player.handset;
        assert!(hand.page == PhonePage::Clues, "{job:?}");
        assert!(clue_page(&o)[hand.scroll].job == Some(job), "{job:?}");
    }
    // Longe de qualquer painel, fica na página em que estava.
    o.player.at = v3(-4.0, 0.0, -30.0);
    o.player.handset = Handset::default();
    o.take_phone_out();
    assert!(o.player.handset.page == PhonePage::Objectives);
}

#[test]
fn phone_tab_with_the_panel_open_goes_to_the_clue_of_that_panel() {
    let mut o = night();
    read_everything(&mut o);
    o.player.at = Errand::Task(Job::Network).stand(&o);
    o.open_panel(Job::Network);
    press(&mut o, Controls { phone_pressed: true, ..Controls::default() });
    assert!(o.panel.is_none() && o.player.handset.page == PhonePage::Clues);
    assert!(clue_page(&o)[o.player.handset.scroll].job == Some(Job::Network));
}

#[test]
fn phone_panel_has_its_clue_beside_it_once_read() {
    let mut o = night();
    assert!(JOBS.iter().all(|job| o.clue_card(*job).is_none()));
    // Saber o que procurar não é saber a resposta.
    o.open_panel(Job::Network);
    o.close_panel();
    assert!(o.clue_card(Job::Network).is_none());
    read_everything(&mut o);
    for job in JOBS {
        assert!(o.clue_card(job).is_some_and(|e| e.job == Some(job)), "{job:?}");
    }
}
