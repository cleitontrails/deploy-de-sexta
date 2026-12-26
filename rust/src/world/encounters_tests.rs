//! Daniel and the colleagues on the floor: the meetings, who goes quiet and who tells where he went.

use crate::prelude::*;

/// Daniel beside a colleague, in the middle of his patrol, with the player far away and out of the draw.
fn passing_by(who: Who, seed: usize) -> Office {
    let mut o = new_office(seed);
    o.without_daniel();
    o.player.at = if who == Who::Deploy { v3(7.5, 0.0, -90.0) } else { START_AT };
    // Beside him, and nothing in the way.
    let at = o.place_of(who).unwrap();
    let place = o.meeting_place_for_tests(at);
    o.summon(place, 0.0);
    o
}

impl Office {
    fn meeting_place_for_tests(&mut self, at: Vec3) -> Vec3 {
        self.daniel.at = self.grid.nearest_point(at.add(v3(0.0, 0.0, 1.4)));
        self.meeting_place(at, 9.0).unwrap()
    }
}

/// Whatever the draw says, he stops now.
fn hold_meeting(o: &mut Office, who: Who) {
    let place = o.meeting_place(o.place_of(who).unwrap(), 9.0).unwrap();
    assert!(o.daniel.brain.meet(place, 8.0));
    o.encounters.minutes.begin(who)
}

fn murmurs(o: &Office) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Line { who: Speaker::Daniel, .. })).count()
}

#[test]
fn encounters_there_is_a_place_for_him_beside_each_colleague() {
    for who in EVERYBODY {
        let o = passing_by(who, 3);
        let gap = flat_distance(o.daniel.at, o.place_of(who).unwrap());
        assert!((0.5..1.9).contains(&gap), "{who:?} {gap}");
    }
}

#[test]
fn encounters_the_meeting_holds_him_for_its_time_facing_the_colleague_and_he_talks_all_along() {
    for who in EVERYBODY {
        let mut o = passing_by(who, 3);
        hold_meeting(&mut o, who);
        assert!(wait_for(&mut o, 5.0, |o| o.is_meeting_with().is_some()), "{who:?}");
        o.cues.clear();
        let from = o.elapsed;
        stay(&mut o, 2.0);
        let him = o.daniel.at;
        let to = o.place_of(who).unwrap().sub(him).normalize_or_zero();
        assert!(forward_of(o.daniel.yaw).dot(to) > 0.95 && o.encounters.nerve(who).state == Nerve::Cornered, "{who:?}");
        assert!(wait_for(&mut o, 12.0, |o| o.daniel.brain.mood != Mood::Meet));
        assert!((7.0..9.0).contains(&(o.elapsed - from)) && o.daniel.at.distance(him) < 0.2, "{}", o.elapsed - from);
        assert!(murmurs(&o) >= 2);
        // Then he leaves, and does not come back to the same one.
        assert!(wait_for(&mut o, 30.0, |o| flat_distance(o.daniel.at, him) > 4.0), "{who:?}");
        assert!(!o.encounters.minutes.is_ready(who, Approach::Lured));
    }
}

#[test]
fn encounters_a_noise_beside_a_colleague_gives_the_player_a_meeting() {
    for who in [Who::Expenses, Who::Meeting, Who::Deploy] {
        let mut o = passing_by(who, 3);
        let at = o.place_of(who).unwrap();
        o.daniel.at = o.grid.nearest_point(at.add(v3(7.0, 0.0, 6.0)));
        o.daniel.brain.target = o.daniel.at;
        // The draw would have refused him: called, he does not draw.
        o.daniel.noise = Some(o.grid.nearest_point(at.add(v3(0.0, 0.0, 1.6))));
        assert!(wait_for(&mut o, 25.0, |o| o.is_meeting_with().is_some()), "{who:?}");
        // A second noise takes him from there, and does not give another meeting.
        let noise = o.grid.nearest_point(at.add(v3(0.0, 0.0, 1.6)));
        o.daniel.noise = Some(noise);
        stay(&mut o, 0.1);
        assert!(o.daniel.brain.mood == Mood::Investigate && o.encounters.minutes.with.is_none());
        for _ in 0..1200 {
            o.tick(STEP, Controls::default());
            assert!(o.daniel.brain.mood != Mood::Meet);
        }
    }
}

#[test]
fn encounters_in_front_of_him_the_player_is_seen_and_behind_him_is_not() {
    let who = Who::Expenses;
    for (ahead, is_seen) in [(1.0, true), (-1.0, false)] {
        let mut o = passing_by(who, 3);
        hold_meeting(&mut o, who);
        assert!(wait_for(&mut o, 5.0, |o| o.is_meeting_with().is_some()));
        stay(&mut o, 1.0);
        let way = forward_of(o.daniel.yaw).scale(ahead);
        // As far as there is nothing in the way.
        let place = (18..40).rev().map(|i| o.daniel.at.add(way.scale(i as f32 * 0.1)));
        let clear = |p: &Vec3| line_clear(&o.solids, o.daniel.eye(), p.add(v3(0.0, 1.55, 0.0)), BLOCKS_BODY);
        o.player.at = place.into_iter().find(clear).unwrap();
        stay(&mut o, 2.0);
        assert!((o.daniel.brain.mood == Mood::Chase) == is_seen, "{ahead} {:?}", o.daniel.brain.mood);
    }
}

#[test]
fn encounters_a_chase_goes_past_the_colleagues() {
    let mut o = passing_by(Who::Expenses, 3);
    o.daniel.brain.start_chase(Reason::Sight);
    for _ in 0..60 {
        o.tick(STEP, Controls::default());
        assert!(o.daniel.brain.mood != Mood::Meet && o.encounters.minutes.with.is_none());
    }
}

#[test]
fn encounters_whoever_is_freed_in_the_middle_of_it_leaves() {
    let mut o = passing_by(Who::Meeting, 3);
    hold_meeting(&mut o, Who::Meeting);
    assert!(wait_for(&mut o, 5.0, |o| o.is_meeting_with().is_some()));
    o.release_evacuee(Who::Meeting);
    stay(&mut o, 0.1);
    assert!(o.daniel.brain.mood != Mood::Meet && !o.encounters.is_silent(Who::Meeting));
}

/// Told to wait, the partner is as good as any other.
#[test]
fn encounters_the_partner_hides_when_he_comes_and_comes_along_after_he_leaves() {
    let mut o = quiet_office(5);
    o.speech.met[Who::Deploy.index()] = true;
    let i = Who::Deploy.index();
    o.partner_gets_up();
    put(&mut o, v3(7.5, 0.0, -30.0));
    o.evacuees[i].body.at = v3(7.5, 0.0, -33.0);
    // Behind the glass of nothing: the main corridor is straight.
    o.summon(v3(7.5, 0.0, -39.0), PI);
    o.player.at = v3(7.5, 0.0, -10.0);
    stay(&mut o, 0.3);
    let at = o.evacuees[i].body.at;
    assert!(o.encounters.is_silent(Who::Deploy));
    o.daniel.brain.wait = 60.0;
    o.daniel.brain.target = o.daniel.at;
    stay(&mut o, 3.0);
    assert!(o.evacuees[i].body.at.distance(at) < 0.3 && o.encounters.nerve(Who::Deploy).hush == 1.0);
    o.daniel.active = false;
    assert!(wait_for(&mut o, 20.0, |o| flat_distance(o.evacuees[i].body.at, o.player.at) < 2.5));
}

#[test]
fn encounters_nobody_starts_nor_goes_on_with_a_conversation_beside_him() {
    let mut o = passing_by(Who::Expenses, 3);
    o.daniel.brain.wait = 60.0;
    stay(&mut o, 0.3);
    assert!(o.encounters.is_silent(Who::Expenses));
    o.cues.clear();
    o.examine(Who::Expenses);
    assert!(o.speech.meeting.is_some());
    // The player is far: whoever leaves gets the piece by the phone, as before.
    stay(&mut o, 0.5);
    assert!(!subtitles(&o).contains(names().coworkers[0].as_str()));
    assert!(o.speech.meeting.is_none() && o.speech.told[0]);
}

#[test]
fn encounters_after_he_leaves_the_colleague_points_there_and_says_it_once() {
    let mut o = passing_by(Who::Expenses, 3);
    o.speech.met = [true; 4];
    o.speech.told = [true; 4];
    o.intro_sent = 2;
    // Only the nerves here.
    o.encounters.minutes.rest_between = 1000.0;
    stay(&mut o, 0.5);
    assert!(o.cues.iter().any(|c| matches!(c, Cue::Sound { id: S_PSST, .. })));
    assert!(o.cues.iter().any(|c| matches!(c, Cue::Keep { id: S_TYPING_CREW, .. })));
    let words = line_of(Who::Expenses.pool(HE_LEFT), 0);
    for time in 0..2 {
        o.encounters.nerves[0] = Nerves::default();
        stay(&mut o, 0.3);
        let seat = o.place_of(Who::Expenses).unwrap();
        o.player.at = o.grid.nearest_point(seat.add(v3(0.4, 0.0, 1.6)));
        o.daniel.at = v3(-13.5, 0.0, -3.0);
        o.daniel.brain.target = o.daniel.at;
        o.daniel.brain.wait = 60.0;
        o.cues.clear();
        assert!(wait_for(&mut o, 4.0, |o| o.encounters.nerve(Who::Expenses).state == Nerve::Telling));
        stay(&mut o, 2.0);
        assert!(subtitles(&o).contains(words) == (time == 0), "{}", subtitles(&o));
        assert!(o.cues.iter().any(|c| matches!(c, Cue::Line { who: Speaker::Crew(Who::Expenses), .. })));
        o.player.at = START_AT;
        o.daniel.at = o.meeting_place(seat, 9.0).unwrap_or(seat.add(v3(0.0, 0.0, 1.2)));
    }
}

/// Whoever is made small stays on the floor, and nobody goes through it.
#[test]
fn encounters_every_manner_stands_on_the_floor() {
    let pieces = build_people(PLAIN);
    for who in EVERYBODY {
        for (hush, fright, tell) in [(1.0, 0.0, 0.0), (0.4, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (0.0, 0.0, 0.0)] {
            for toward in [-170.0, -60.0, 0.0, 90.0] {
                let manner = Manner { hush, fright, tell, toward };
                let mut parts = Vec::new();
                stuck_body(who, 3.0, manner, &mut parts);
                standing_body(who, BodyPose::default(), manner, 3.0, &mut parts);
                let points = parts.iter().flat_map(|p| pieces[p.mesh].vertices.iter().map(|c| p.at.transform_point3(c.at).y));
                let (low, high) = points.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
                assert!((-0.06..0.12).contains(&low) && high < 2.2, "{who:?} {hush} {fright} {tell}: {low} {high}");
            }
        }
    }
}

/// The four still there, and the player hidden near one after the other, which is where the missions are:
/// enough to be seen in any match, and not all the time.
#[test]
fn encounters_along_the_patrol_there_is_a_meeting_now_and_then() {
    let patrol = |seed: usize| {
        let mut o = quiet_office(seed);
        o.summon(MANAGER_ENTRY, 0.0);
        let mut busy = 0.0;
        for i in 0..(600.0 / STEP) as usize {
            if i % (150.0 / STEP) as usize == 0 {
                let who = EVERYBODY[(i / (150.0 / STEP) as usize + seed) % 4];
                let spot = nearest_hideout(&o, o.place_of(who).unwrap());
                o.leave_hiding(true);
                o.player.at = o.hideouts[spot].place.entrance;
                o.enter_hiding(spot)
            }
            o.tick(STEP, Controls::default());
            busy += if o.is_meeting_with().is_some() { STEP } else { 0.0 };
            o.cues.clear()
        }
        (o.encounters.minutes.held, busy)
    };
    let all: Vec<(Vec<Who>, f32)> = std::thread::scope(|s| {
        let games: Vec<_> = (1..=8).map(|seed| s.spawn(move || patrol(seed))).collect();
        games.into_iter().map(|g| g.join().unwrap()).collect()
    });
    for (held, busy) in &all {
        eprintln!("em 10 minutos, {} reuniões e {busy:.0} s nelas: {held:?}", held.len());
        assert!((2..=12).contains(&held.len()) && *busy < 600.0 * 0.2);
    }
    for who in EVERYBODY {
        assert!(all.iter().any(|(held, _)| held.contains(&who)), "{who:?}");
    }
}
