//! The fire at the end: there is always time for whoever goes straight to the stairs, from anywhere,
//! and never for whoever stays.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Daniel down at this place, the badge just taken there and the fire beginning.
fn on_fire(seed: usize, at: Vec3) -> Office {
    let mut o = quiet_office(seed);
    o.save_the_four();
    o.later.clear();
    fell_him(&mut o);
    put(&mut o, at);
    o.cues.clear();
    o.take_badge();
    assert!(o.fire.is_some() && o.mission.has_badge);
    o
}

/// Goes to the stairs by the shortest way that does not burn, and uses the badge. Tells how much time
/// was left, or nothing when it did not get out.
fn run_for_it(o: &mut Office, run: bool, wait: f32) -> Option<f32> {
    stay(o, wait);
    let mut r = Robot::default();
    r.keys.run = run;
    while o.running {
        r.keys.run = run;
        r.leave(o)
    }
    has_won(o).then(|| o.fire.as_ref().unwrap().seconds_left())
}

/// One place of each zone, and the elevator.
fn places() -> Vec<Vec3> {
    let o = quiet_office(3);
    let middles = floor_pieces().into_iter().map(|(_, a)| v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5));
    let far = o.grid.distances(EXIT.point(v3(0.0, 0.0, 0.7)), |_| false);
    let reached = |at: &Vec3| far[o.grid.cell_of(*at)].is_finite();
    middles.map(|at| o.grid.nearest_point(at)).filter(reached).chain([MANAGER_ENTRY]).collect()
}

#[test]
fn fire_begins_with_the_badge_and_says_where_to_go() {
    let o = on_fire(3, v3(7.4, 0.0, -20.0));
    assert!(messages(&o).contains("INCÊNDIO") && notices(&o).contains("FOGO!"));
    assert!(o.objective().contains("escada"));
    let mut before = quiet_office(3);
    before.save_the_four();
    fell_him(&mut before);
    stay(&mut before, 5.0);
    assert!(before.fire.is_none());
}

/// Walking, without ever running, from every part of the floor.
#[test]
fn fire_the_stairs_can_be_reached_walking_from_everywhere() {
    let mut detours = 0;
    let mut tightest = f32::INFINITY;
    let all = places();
    assert!(all.len() > 80);
    for (n, at) in all.iter().enumerate() {
        let mut o = on_fire(n, *at);
        let blocked = o.fire.as_ref().unwrap().blocked;
        detours += usize::from(blocked.is_some());
        let left = run_for_it(&mut o, false, 0.0);
        assert!(left.is_some(), "de {}, {} com {blocked:?}: ficou em {:?}", at.x, at.z, o.player.at);
        tightest = tightest.min(left.unwrap());
    }
    eprintln!("{} lugares, {detours} com desvio; na saída mais apertada sobraram {tightest:.1} s", all.len());
    assert!(detours * 3 > all.len());
}

/// Going up to the flames that close the way, and only then around them.
#[test]
fn fire_whoever_runs_into_the_closed_way_still_has_time_to_go_around() {
    let mut met = 0;
    for (n, at) in places().iter().enumerate() {
        let mut o = on_fire(n, *at);
        let Some(blocked) = o.fire.as_ref().unwrap().blocked else { continue };
        let area = o.fire.as_ref().unwrap().pieces[blocked].area;
        let edge = |p: Vec3| v3(p.x.clamp(area.x, area.x + area.width), 0.0, p.z.clamp(area.z, area.z + area.depth));
        // Takes the way that was the shortest before the fire.
        o.fire.as_mut().unwrap().blocked = None;
        let mut bot = Bot::default();
        let door = EXIT.point(v3(0.0, 0.0, 0.7));
        while o.running && flat_distance(o.player.at, edge(o.player.at)) > 2.0 {
            let c = bot.walk_to(&o, door, true, STEP);
            o.tick(STEP, c)
        }
        met += 1;
        o.fire.as_mut().unwrap().blocked = Some(blocked);
        assert!(run_for_it(&mut o, true, 0.5).is_some(), "de {}, {}: ficou em {:?}", at.x, at.z, o.player.at);
    }
    assert!(met > 25, "{met}");
}

#[test]
fn fire_whoever_stays_dies_wherever_they_are_and_starts_again_from_nothing() {
    for (n, at) in places().iter().enumerate().step_by(4) {
        let mut o = on_fire(n, *at);
        let deadline = o.fire.as_ref().unwrap().deadline;
        assert!(wait_for(&mut o, deadline + 6.0, |x| !x.running), "vivo em {}, {}", at.x, at.z);
        assert!(caught_by(&o) == Some(Reason::Fire) && !has_won(&o));
    }
    let mut s = playing_session();
    s.office = on_fire(3, v3(7.4, 0.0, -20.0));
    for _ in 0..9000 {
        s.play(TICK, Controls::default());
        if s.screen != Screen::Playing {
            break;
        }
    }
    assert!(s.screen == Screen::Caught && s.reason == Reason::Fire && reason_text(s.reason).contains("fogo"));
    s.locked_left = 0.0;
    s.choose(Action::Retry);
    assert!(s.office.fire.is_none() && s.office.mission.step() == Goal::Find && s.play_time == 0.0);
}

/// Neither a locker nor half of a minute lost with something else.
#[test]
fn fire_hiding_or_wasting_time_is_no_way_out() {
    let mut o = on_fire(5, v3(7.4, 0.0, -20.0));
    o.enter_hiding(9);
    let deadline = o.fire.as_ref().unwrap().deadline;
    assert!(wait_for(&mut o, deadline + 6.0, |x| !x.running) && caught_by(&o) == Some(Reason::Fire));
    let mut late = on_fire(5, v3(7.4, 0.0, -20.0));
    assert!(run_for_it(&mut late, false, 40.0).is_none() && caught_by(&late) == Some(Reason::Fire));
}

#[test]
fn fire_a_step_through_it_hurts_and_staying_a_moment_kills() {
    let mut o = on_fire(3, v3(7.4, 0.0, -20.0));
    let here = o.fire.as_ref().unwrap().piece_at(o.player.at).unwrap();
    let away = o.fire.as_ref().unwrap().piece_at(v3(-10.0, 0.0, -20.0)).unwrap();
    let fire = o.fire.as_mut().unwrap();
    fire.pieces[here].starts = 0.0;
    fire.pieces[away].starts = 90.0;
    stay(&mut o, 0.6);
    assert!(o.running && o.fire.as_ref().unwrap().heat > 0.3 && notices(&o).contains("queimando"));
    put(&mut o, v3(-10.0, 0.0, -20.0));
    stay(&mut o, 2.0);
    assert!(o.running && o.fire.as_ref().unwrap().heat == 0.0);
    put(&mut o, v3(7.4, 0.0, -20.0));
    stay(&mut o, 1.6);
    assert!(!o.running);
}

/// It moves: the pieces catch fire one after the other, the door of the stairs the last.
#[test]
fn fire_takes_the_floor_piece_by_piece_and_the_stairs_last() {
    let o = on_fire(3, v3(7.4, 0.0, -5.0));
    let fire = o.fire.as_ref().unwrap();
    let door = fire.piece_at(EXIT.point(v3(0.0, 0.0, 0.5))).unwrap();
    assert!(fire.pieces.iter().all(|p| p.starts <= fire.pieces[door].starts));
    let burning = |age: f32| fire.pieces.iter().filter(|p| p.starts <= age).count();
    let counts: Vec<usize> = (0..=8).map(|k| burning(fire.deadline * k as f32 / 8.0)).collect();
    assert!(counts.windows(2).filter(|w| w[1] > w[0]).count() >= 6, "{counts:?}");
    assert!(counts[8] == fire.pieces.len());
}

#[test]
fn fire_shows_few_lights_and_only_the_flames_that_are_near() {
    let mut o = on_fire(3, v3(7.4, 0.0, -5.0));
    for _ in 0..8 {
        stay(&mut o, 3.0);
        if !o.running {
            break;
        }
        let mut lights = Vec::new();
        o.fire_lights(&mut lights);
        assert!(lights.len() <= 3);
        let mut scene = Scene::default();
        scene.view = Some(View::of_player(o.eye(), forward_of(0.0)));
        o.set_flames(&mut scene);
        assert!(scene.clusters().count() < 90, "{}", scene.clusters().count());
    }
}
