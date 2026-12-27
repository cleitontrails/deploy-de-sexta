//! Os puzzles no andar: os papéis ao alcance, os painéis resolvidos a pé e o que acontece em volta.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Lê os papéis desta, a pé e com as teclas.
pub fn read_for(o: &mut Office, job: Job) {
    for clue in CLUES.into_iter().filter(|clue| clue.job() == job) {
        assert!(do_it(o, Errand::Read(clue), 240.0), "não deu para ler {clue:?} {:?}", o.clue_place(clue));
        // E fecha.
        o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
        assert!(o.panel.is_none());
    }
}

/// Diante do painel aberto, sem andar até lá.
fn at_panel(seed: usize, job: Job) -> Office {
    let mut o = new_office(seed);
    let front = Errand::Task(job).stand(&o);
    put(&mut o, front);
    o.open_panel(job);
    o
}

fn read_all(o: &mut Office) {
    for clue in CLUES {
        o.puzzles.read_clue(clue)
    }
}

/// Um toque que erra: o `E` do terminal com os zeros, ou a alavanca fora de hora.
fn err_once(o: &mut Office) {
    o.briefing = false;
    let first = o.puzzles.solutions.breakers[0] as usize;
    o.puzzles.cursor = (first + 1) % LEVERS;
    o.tick(STEP, controls_of(Press::Use));
}

#[test]
fn puzzle_every_clue_can_be_reached_and_read_before_any_panel() {
    // Sementes até cada sala de vidro ter guardado um pedaço.
    let mut rooms = [false; ROOMS_FOR_PIECES];
    let mut seed = 0;
    while rooms.contains(&false) {
        seed += 1;
        let mut o = quiet_office(seed);
        let fresh = o.puzzles.solutions.rooms.iter().any(|r| !rooms[*r as usize]);
        if !fresh {
            continue;
        }
        for r in o.puzzles.solutions.rooms {
            rooms[r as usize] = true;
        }
        for job in JOBS {
            assert!(!o.sabotage.is_done(job));
            read_for(&mut o, job);
            assert!(o.puzzles.knows(job));
        }
    }
}

#[test]
fn puzzle_no_piece_is_left_in_a_locked_room() {
    for room in 0..ROOMS_FOR_PIECES as u8 {
        assert!(KEY_DOORS.iter().all(|(_, locked)| *locked != piece_zone(room)));
    }
}

#[test]
fn puzzle_each_panel_is_solved_on_foot_with_what_was_read() {
    for seed in [3, 8] {
        let mut o = quiet_office(seed);
        for job in JOBS {
            read_for(&mut o, job);
            assert!(do_it(&mut o, Errand::Task(job), 240.0), "{seed} {job:?}");
            assert!(o.panel.is_none());
        }
        assert_eq!(o.sabotage.count(), 4);
    }
}

#[test]
fn puzzle_without_the_papers_the_panel_is_not_solved_by_those_who_play_alone() {
    let mut o = quiet_office(3);
    assert!(!do_it(&mut o, Errand::Task(Job::Mail), 60.0));
    assert!(o.panel == Some(Panel::Job(Job::Mail)) && o.known_press().is_none());
}

#[test]
fn puzzle_while_it_is_open_time_runs_and_the_player_stays() {
    let mut o = at_panel(3, Job::Mail);
    let (at, clock) = (o.player.at, o.elapsed);
    for _ in 0..60 {
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() })
    }
    assert!(o.player.at.distance(at) < 0.01 && o.elapsed > clock + 0.9 && o.prompt().is_empty());
}

#[test]
fn puzzle_a_mistake_is_heard_and_calls_him() {
    let mut o = at_panel(6, Job::Power);
    o.summon(v3(7.4, 0.0, -72.0), 0.0);
    o.daniel.noise = None;
    err_once(&mut o);
    let stand = Job::Power.stand().at;
    assert!(o.puzzle_noise == Some(stand) && o.panel_alarm > 0.0 && o.panel.is_some());
    assert!(!o.sabotage.is_done(Job::Power) && o.sabotage.count() == 0);
}

#[test]
fn puzzle_a_mistake_before_he_arrives_hurries_him() {
    let mut o = at_panel(6, Job::Power);
    err_once(&mut o);
    assert!(o.pending_noise == Some(Job::Power.stand().at) && o.arrival_time < o.elapsed + o.tuning.elevator_hurry + 0.1);
}

#[test]
fn puzzle_escape_leaves_the_panel_and_keeps_what_was_done() {
    let mut s = playing_session();
    let order = s.office.puzzles.solutions.breakers;
    s.office.player.at = Errand::Task(Job::Power).stand(&s.office);
    s.office.open_panel(Job::Power);
    s.office.puzzles.cursor = order[0] as usize;
    s.office.press_panel(Job::Power, Press::Use);
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    assert!(s.screen == Screen::Playing && s.office.panel.is_none() && s.office.puzzles.flipped == 1);
    s.office.open_panel(Job::Power);
    assert_eq!(s.office.puzzles.flipped, 1);
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    assert!(s.screen == Screen::Paused);
}

#[test]
fn puzzle_the_phone_takes_the_place_of_the_panel() {
    let mut o = at_panel(3, Job::Network);
    o.tick(STEP, Controls { phone_pressed: true, ..Default::default() });
    assert!(o.panel.is_none() && o.player.handset.is_out);
}

#[test]
fn puzzle_a_grab_closes_the_panel() {
    let mut o = at_panel(3, Job::Network);
    o.summon(o.player.at.add(v3(1.0, 0.0, 0.0)), 0.0);
    o.grab();
    assert!(o.panel.is_none());
}

#[test]
fn puzzle_coming_back_to_the_last_point_keeps_the_papers_read() {
    let mut s = playing_session();
    s.office.finish_job(Job::Screen);
    s.office.read_clue(Clue::Diagram);
    s.office.close_panel();
    let answers = s.office.puzzles.solutions;
    s.try_again();
    assert!(s.office.puzzles.has_read(Clue::Diagram) && s.office.panel.is_none());
    assert!(s.office.puzzles.solutions == answers && s.office.sabotage.is_done(Job::Screen));
}

#[test]
fn puzzle_a_new_match_forgets_the_papers_and_draws_again() {
    let mut s = playing_session();
    read_all(&mut s.office);
    let answers = s.office.puzzles.solutions;
    s.start_attempt();
    assert!(!s.office.puzzles.knows(Job::Screen) && s.office.puzzles.solutions != answers);
}

#[test]
fn puzzle_the_papers_say_the_answers() {
    let o = quiet_office(5);
    let s = o.puzzles.solutions;
    let digits = |clue| -> Vec<u8> {
        clue_text(clue, &s).1.iter().find(|l| l.contains(|c: char| c.is_ascii_digit())).unwrap()
            .bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect()
    };
    assert_eq!([digits(Clue::MailStart), digits(Clue::MailEnd)].concat(), s.terminal);
    assert_eq!(digits(Clue::PostIt), s.keypad);
    for (i, clue) in [Clue::Order1, Clue::Order2, Clue::Order3].into_iter().enumerate() {
        let lines = clue_text(clue, &s).1;
        assert!(lines[0].ends_with(&(s.breakers[2 * i] + 1).to_string()));
        assert!(lines[1].ends_with(&(s.breakers[2 * i + 1] + 1).to_string()));
    }
    // Nenhum nome de setor nas pistas de onde procurar.
    let o = new_office(1);
    for clue in CLUES {
        let said = o.clue_place(clue).hint.to_uppercase();
        for zone in ZONES {
            assert!(!said.contains(zone.name), "{clue:?}: {}", zone.name);
        }
        for word in ["RH ", " TI ", "JURÍDICO", "AUDITÓRIO"] {
            assert!(!said.contains(word), "{clue:?}: {word}");
        }
    }
}
