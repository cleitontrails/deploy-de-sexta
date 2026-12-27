//! The whole rescue played by robots, with Daniel on the floor. Same checks and same limits as
//! `tests/verify_robot_*.gd`; one test for each group of seeds, so that they run side by side.

use crate::prelude::*;

pub struct Tally {
    pub wins: usize,
    pub caught: usize,
    pub times: String,
    pub quietest: f32,
}

impl Default for Tally {
    fn default() -> Tally {
        Tally { wins: 0, caught: 0, times: "".to_string(), quietest: 0.0 }
    }
}

pub fn play_seeds(first: usize, last: usize, careless: bool, seconds: f32) -> Tally {
    play_as(first, last, Robot { careless, ..Default::default() }, true, seconds)
}

/// Uma noite por semente, com um robô feito como `how`.
fn play_as(first: usize, last: usize, how: Robot, with_daniel: bool, seconds: f32) -> Tally {
    let (careless, lost) = (how.careless, how.lost);
    let mut t = Tally::default();
    let plan = empty_plan();
    for seed in first..=last {
        let mut o = Office::new(plan, seed);
        o.he_locks = std::env::var("SEM_TRANCA").is_err();
        if !with_daniel {
            o.without_daniel()
        }
        o.begin();
        let mut r = Robot { careless, lost, seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, seconds);
        let ending = if has_won(&o) {
            "venceu".to_string()
        } else if let Some(why) = caught_by(&o) {
            format!("pego({why:?})")
        } else {
            format!("tempo({:?})", o.mission.step())
        };
        t.times = format!("{} {seed}:{ending}/{}/{:.0}s/{:.0}", t.times, o.sabotage.count(), o.elapsed, r.quietest);
        t.wins += usize::from(has_won(&o));
        t.caught += usize::from(caught_by(&o).is_some());
        t.quietest = t.quietest.max(r.quietest);
        assert!(o.arrived || careless || !with_daniel);
    }
    let who = if careless { "descuidado" } else { "cauteloso" };
    let knows = if lost { "perdido" } else { "sabe" };
    eprintln!("{who} {knows}{} venceu {}, pego {}:{}", if with_daniel { "" } else { " sem ele" }, t.wins, t.caught, t.times);
    t
}

/// The whole night: three sabotages, the gun, his fall, the badge and the stairs.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_cautious_plays_the_whole_night_and_leaves_in_16_of_48() {
    let parts: Vec<Tally> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..6).map(|i| all.spawn(move || play_seeds(1 + i * 8, 8 + i * 8, false, 1200.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let wins: usize = parts.iter().map(|t| t.wins).sum();
    assert!(wins >= 16, "{wins}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_running_with_the_light_on_caught_in_half_or_more() {
    // Over 48 nights: with 8 of them, one point more on his round turned 5 captures into 3.
    let parts: Vec<Tally> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..6).map(|i| all.spawn(move || play_seeds(1 + i * 8, 8 + i * 8, true, 400.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let caught: usize = parts.iter().map(|t| t.caught).sum();
    assert!(caught >= 24, "{caught}");
}

/// Quantas das 48 noites um robô vence.
fn wins_of_48(lost: bool, with_daniel: bool) -> usize {
    let how = move || Robot { lost, ..Default::default() };
    std::thread::scope(|all| {
        let parts: Vec<_> =
            (0..6).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, how(), with_daniel, 1800.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap().wins).sum()
    })
}

/// Sem saber onde os papéis estão, só com o que o jogo mostra: o lampejo, a marca no mapa.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_lost_with_nobody_around_ends_the_night_in_nearly_all_of_48() {
    let wins = wins_of_48(true, false);
    assert!(wins >= 45, "{wins}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_lost_ends_the_whole_night_in_most_of_the_nights_of_who_knows() {
    let (lost, knows) = (wins_of_48(true, true), wins_of_48(false, true));
    assert!(lost * 4 >= knows * 3, "perdido {lost}, sabendo {knows}");
}

/// Uma noite só, para a corrida rápida.
#[test]
fn a_lost_player_finds_every_paper_of_a_night() {
    let t = play_as(2, 2, Robot { lost: true, ..Default::default() }, false, 1800.0);
    assert_eq!(t.wins, 1, "{}", t.times);
}

/// By the key and the eyes, not by calling what the key does.
#[test]
fn hiding_every_hiding_place_is_entered_with_the_key_standing_or_crouched() {
    let mut o = new_office(3);
    o.without_daniel();
    for i in 0..o.closed_hideouts {
        for crouch in [false, true] {
            let place = o.hideouts[i].place;
            put(&mut o, place.entrance);
            for _ in 0..40 {
                o.tick(STEP, Controls { crouch, ..Default::default() })
            }
            o.tick(STEP, Controls { crouch, ..Bot::look_at(&o, hideout_aim(place)) });
            o.tick(STEP, Controls { crouch, use_pressed: true, ..Default::default() });
            finish_passage(&mut o);
            assert!(o.player.spot == Some(i));
            o.leave_hiding(true)
        }
    }
}
