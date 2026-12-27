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

#[test]
fn phone_clues_show_the_cable_drawing_first_once_it_is_read() {
    let mut o = night();
    o.puzzles.read_clue(Clue::PostIt);
    assert!(clue_page(&o).iter().all(|e| e.extra != Extra::Diagram));
    o.puzzles.read_clue(Clue::Diagram);
    let first = &clue_page(&o)[0];
    assert!(first.extra == Extra::Diagram && first.job == Some(Job::Network), "{}", first.heading);
}

#[test]
fn phone_clues_show_what_each_paper_says_never_only_its_name() {
    let mut o = night();
    read_everything(&mut o);
    let s = o.puzzles.solutions;
    let spaced = |digits: &[u8]| digits.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" ");
    let page = clue_page(&o);
    let of = |job| page.iter().find(|e| e.job == Some(job)).expect("há a pista").text.clone();
    assert_eq!(of(Job::Mail), spaced(&s.terminal));
    assert_eq!(of(Job::Screen), spaced(&s.keypad));
    assert_eq!(of(Job::Power), spaced(&s.breakers.map(|b| b + 1)));
    assert!(page.iter().all(|e| e.heading != "Lidos"));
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
    assert!(clue_page(&o)[o.player.handset.scroll].extra == Extra::Diagram);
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
    assert!(o.clue_card(Job::Network).is_some_and(|e| e.extra == Extra::Diagram));
}
