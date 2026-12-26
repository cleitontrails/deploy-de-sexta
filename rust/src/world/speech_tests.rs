//! The script, who speaks and when, the first meetings and the partner.

use crate::prelude::*;

/// Every moment the game takes lines from.
pub fn every_pool() -> Vec<Pool> {
    let mut all = vec![
        LEO_START,
        LEO_EXPLORES,
        LEO_IN_THE_DARK,
        LEO_AFRAID,
        LEO_HIDDEN,
        LEO_ESCAPED,
        LEO_AT_THE_PC,
        LEO_FIGHT,
        PARTNER_FOLLOWS,
        PARTNER_WAITS,
        PARTNER_DANGER,
        PARTNER_LEAVES,
        HE_ARRIVES,
        HE_ROAMS,
        HE_SPOTS,
        HE_CHASES,
        HE_SEARCHES,
        HE_KNOCKS,
        HE_MEETS,
        HE_CATCHES,
        HE_FIGHTS,
        HE_FALLS,
        FROM_THE_BOARD,
        FROM_THE_TEAM,
        FROM_THE_SYSTEM,
        OBJECTIVES,
        ENDINGS,
    ];
    all.extend(EVERYBODY.iter().flat_map(|who| [who.pool(FIRST_MEETING), who.pool(LEO_ANSWERS)]));
    all.extend(EVERYBODY.iter().map(|who| who.pool(HE_LEFT)));
    all.extend(OTHERS.iter().flat_map(|who| [who.pool(STUCK), who.pool(FREED)]));
    all
}

const COUNTS: [usize; 27] = [4, 5, 3, 5, 3, 2, 4, 6, 5, 3, 3, 2, 3, 6, 3, 4, 3, 2, 3, 3, 3, 2, 3, 4, 3, 7, 5];

#[test]
fn script_every_moment_is_in_the_file_with_all_its_lines() {
    let pools = every_pool();
    for (pool, count) in pools.iter().zip(COUNTS) {
        assert!(lines_of(*pool).len() == count, "{pool:?}: {}", lines_of(*pool).len());
    }
    assert!(pools.iter().all(|pool| !lines_of(*pool).is_empty() && !name_of(*pool).is_empty()));
    assert!(line_of(LEO_START, 0).starts_with("Sexta, seis da tarde."));
}

#[test]
fn script_every_line_fits_in_two_rows_and_has_every_letter() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let one = font.layout("A", 0.0, false).height;
    let password = draw_password(&mut Rng::seeded(1));
    let speakers = ["Leo", "Brian", "Gabriel", "Michel", "Ben Hur", "Daniel"];
    for pool in every_pool().into_iter().filter(|pool| pool.0 < speakers.len()) {
        for line in lines_of(pool) {
            let text = with_pieces(&format!("{}: {line}", speakers[pool.0]), &password);
            let height = font.layout(&text, SUBTITLE_WIDTH, true).height;
            assert!(height <= one * 2.0 + 0.1, "{text}");
            let known = font.layout(&text, 0.0, false).letters.len();
            assert!(known == text.chars().count(), "{text}");
            assert!((1.8..=5.0).contains(&reading_seconds(&text)));
        }
    }
}

/// What the colleague asks comes before what the player answers, and the answer before what follows it.
#[test]
fn meetings_are_short_and_say_each_line_once_with_the_questions_before_the_answers() {
    for who in EVERYBODY {
        let turns: Vec<_> = (0..).map_while(|i| meeting_turn(who, i)).collect();
        assert!((3..=5).contains(&turns.len()));
        for (i, (_, text, _)) in turns.iter().enumerate() {
            assert!(!text.is_empty() && turns[..i].iter().all(|(_, before, _)| before != text), "{text}");
        }
        assert!(turns.iter().filter(|(_, text, piece)| *piece && text.contains("{SENHA")).count() == 1);
        let place = |pool: Pool, i| turns.iter().position(|(_, text, _)| *text == line_of(pool, i)).unwrap();
        let (asks, answers) = (who.pool(FIRST_MEETING), who.pool(LEO_ANSWERS));
        let pairs: &[(usize, usize)] = match who {
            Who::Expenses => &[(1, 0)],
            Who::Meeting => &[(1, 2), (2, 0)],
            Who::Contract => &[(0, 0)],
            Who::Deploy => &[(1, 0)],
        };
        for (ask, answer) in pairs {
            assert!(place(asks, *ask) + 1 == place(answers, *answer), "{who:?} {ask}");
        }
    }
}

#[test]
fn password_has_four_pieces_of_its_own_in_each_match() {
    let a = draw_password(&mut Rng::seeded(1));
    let b = draw_password(&mut Rng::seeded(2));
    assert!(a != b && a.iter().chain(&b).all(|piece| piece.len() == 2));
    for (i, who) in [Who::Deploy, Who::Expenses, Who::Meeting, Who::Contract].into_iter().enumerate() {
        let text = with_pieces(piece_line(who), &a);
        assert!(text.contains(&a[i]) && !text.contains('{'), "{text}");
    }
}

fn beside(o: &mut Office, who: Who) {
    let stand = coworker_stand(who);
    let at = o.grid.nearest_point(stand.point(v3(0.4, 0.0, if who.is_seated() { 1.4 } else { -1.5 })));
    put(o, at)
}

/// Lines that were read, in order, while nothing else happens for so long.
fn talk(o: &mut Office, seconds: f32) -> Vec<(String, f32)> {
    let mut all = Vec::new();
    for _ in 0..(seconds / STEP) as usize {
        o.cues.clear();
        o.tick(STEP, Controls::default());
        for cue in &o.cues {
            if let Cue::Line { who, text, subtitle: true, seconds } = cue {
                let (at, until) = (o.elapsed, all.last().map_or(0.0, |(_, until): &(String, f32)| *until));
                assert!(at >= until - 0.05, "{text} cobre a anterior");
                all.push((format!("{}: {text}", who.name()), at + seconds));
            }
        }
    }
    all
}

#[test]
fn meeting_begins_by_itself_one_line_at_a_time_and_gives_the_piece_in_any_order() {
    for first in EVERYBODY {
        let mut o = quiet_office(5);
        beside(&mut o, first);
        assert!(o.speech.meeting.is_some_and(|(who, _)| who == first), "{first:?}");
        let mut said = talk(&mut o, 40.0);
        let (who, text, _) = meeting_turn(first, 0).unwrap();
        said.insert(0, (format!("{}: {text}", who.name()), 0.0));
        let turns = (0..).map_while(|i| meeting_turn(first, i));
        let expected = turns.map(|(who, text, _)| format!("{}: {}", who.name(), with_pieces(text, &o.speech.password)));
        let expected: Vec<String> = expected.collect();
        let heard: Vec<&String> = said.iter().map(|(text, _)| text).take(expected.len()).collect();
        assert!(heard == expected.iter().collect::<Vec<_>>(), "{heard:?}");
        assert!(o.speech.told[first.index()] && o.speech.meeting.is_none());
        assert!(o.speech.told.iter().filter(|told| **told).count() == 1);
    }
}

#[test]
fn meeting_cut_short_or_skipped_the_piece_comes_by_the_phone() {
    let mut o = quiet_office(5);
    beside(&mut o, Who::Meeting);
    put(&mut o, START_AT);
    o.cues.clear();
    stay(&mut o, 30.0);
    assert!(o.speech.told[1] && messages(&o).contains(&with_pieces(piece_line(Who::Meeting), &o.speech.password)));
    // Freed from afar, without ever having been seen.
    let mut o = quiet_office(5);
    finish(&mut o, Who::Contract);
    stay(&mut o, 30.0);
    assert!(o.speech.told[2] && messages(&o).contains(&with_pieces(piece_line(Who::Contract), &o.speech.password)));
}

#[test]
fn meeting_the_key_goes_to_the_next_line() {
    let mut o = quiet_office(5);
    beside(&mut o, Who::Expenses);
    o.cues.clear();
    for _ in 0..12 {
        o.examine(Who::Expenses);
        o.tick(STEP, Controls::default())
    }
    assert!(o.speech.told[0] && o.speech.meeting.is_none() && o.elapsed < 5.0);
}

/// What was cut is still in the file, and what is said is there.
#[test]
fn lines_each_one_is_said_once_in_a_match() {
    for pool in every_pool().into_iter().filter(|pool| ![FIRST_MEETING, LEO_ANSWERS].contains(&pool.1)) {
        let lines = spoken(pool);
        assert!(!lines.is_empty() && lines.iter().all(|i| !line_of(pool, *i).is_empty()), "{pool:?}");
        let mut s = Speech::new(3);
        let mut said: Vec<usize> = (0..10).filter_map(|_| s.pick(pool, lines)).collect();
        said.sort_unstable();
        assert!(said == lines, "{pool:?}: {said:?}");
    }
}

/// A whole match: nobody repeats a line, and the colleagues and the player hardly talk.
#[test]
fn lines_in_a_whole_match_nobody_talks_too_much() {
    for seed in 1..=4 {
        let mut o = Office::new(empty_plan(), seed);
        o.begin();
        let mut r = Robot { seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, 600.0);
        let mut said: Vec<(&str, &String)> = Vec::new();
        for cue in &o.cues {
            if let Cue::Line { who, text, subtitle: true, .. } = cue {
                assert!(said.iter().all(|(_, before)| *before != text), "{seed}: {text}");
                said.push((who.name(), text));
                eprintln!("  {}: {text}", who.name())
            } else if let Cue::Notice(text) = cue {
                eprintln!("  * {text}")
            } else if let Cue::Message { sender, text, .. } = cue {
                eprintln!("  > {sender}: {text}")
            }
        }
        for who in EVERYBODY {
            let count = said.iter().filter(|(name, _)| *name == who.name()).count();
            assert!(count <= if who == Who::Deploy { 9 } else { 5 }, "{seed}: {} {count}", who.name());
        }
        eprintln!("{seed}: {} falas e {} avisos em {:.0} s", said.len(), notices(&o).matches('|').count(), o.elapsed);
    }
}

#[test]
fn phone_waits_for_whoever_is_speaking_and_goes_down_when_somebody_starts() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.chat(Speaker::Leo, LEO_EXPLORES, 1);
    o.send("Portaria", "Teste");
    stay(&mut o, 0.5);
    assert!(messages(&o).is_empty() && !subtitles(&o).is_empty());
    stay(&mut o, 5.0);
    assert!(messages(&o).contains("Portaria: Teste"));
    let mut h = Hud::default();
    h.take(&Cue::Message { sender: "a".to_string(), text: "b".to_string(), urgent: false }, 5.0);
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.phone == 1.0);
    h.take(&Cue::Line { who: Speaker::Leo, text: "x".to_string(), seconds: 2.0, subtitle: true }, 5.0);
    let left = h.message_left;
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.phone == 0.0 && h.message_left == left);
}

#[test]
fn daniel_seeing_the_player_cuts_the_conversation_and_the_player_stutters() {
    let mut o = quiet_office(5);
    beside(&mut o, Who::Deploy);
    let at = o.player.at.add(v3(0.0, 0.0, 9.0));
    let at = o.grid.nearest_point(at);
    o.summon(at, 0.0);
    o.cues.clear();
    o.daniel.tuning.chase_speed = 0.0;
    o.daniel.brain.start_chase(Reason::Sight);
    stay(&mut o, 0.05);
    let said = subtitles(&o);
    assert!(lines_of(HE_SPOTS).iter().any(|line| said.contains(line.as_str())), "{said}");
    assert!(o.speech.meeting.is_none() && o.speech.told[3]);
    for _ in 0..360 {
        o.daniel.brain.unseen_time = 0.0;
        o.tick(STEP, Controls::default())
    }
    let said = subtitles(&o);
    let answers = lines_of(LEO_AFRAID).iter().chain(lines_of(PARTNER_DANGER));
    assert!(answers.into_iter().any(|line| said.contains(line.as_str())), "{said}");
}

// --- The partner
/// Beside the first one, with everything already said.
fn with_partner() -> Office {
    let mut o = quiet_office(5);
    beside(&mut o, Who::Deploy);
    while o.speech.meeting.is_some() {
        o.examine(Who::Deploy);
        o.tick(STEP, Controls::default())
    }
    o
}

#[test]
fn partner_gets_up_follows_through_doors_waits_and_comes_again() {
    let mut o = with_partner();
    assert!(o.evacuees[3].state == Leaving::Following && !o.coworkers[3].is_here && o.mission.found);
    let mut bot = Bot::default();
    let mut farthest: f32 = 0.0;
    for goal in [v3(7.4, 0.0, -30.0), v3(12.0, 0.0, -28.0), v3(7.4, 0.0, -13.0)] {
        for _ in 0..3600 {
            if Bot::is_at(&o, goal) {
                break;
            }
            let c = bot.walk_to(&o, goal, false, STEP);
            o.tick(STEP, c);
            farthest = farthest.max(flat_distance(o.player.at, o.evacuees[3].body.at));
        }
        assert!(Bot::is_at(&o, goal));
        stay(&mut o, 3.0);
        assert!(flat_distance(o.player.at, o.evacuees[3].body.at) < 3.0, "{goal:?}");
    }
    assert!(farthest < 9.0, "{farthest}");
    o.order_partner();
    let at = o.evacuees[3].body.at;
    put(&mut o, v3(7.4, 0.0, -30.0));
    stay(&mut o, 4.0);
    assert!(o.evacuees[3].state == Leaving::Waiting && flat_distance(at, o.evacuees[3].body.at) < 0.3);
    o.order_partner();
    assert!(wait_for(&mut o, 20.0, |o| flat_distance(o.player.at, o.evacuees[3].body.at) < 2.5));
}

#[test]
fn partner_leaves_by_the_stairs_with_the_rollback() {
    let mut o = with_partner();
    o.cues.clear();
    o.finish_rollback();
    stay(&mut o, 8.0);
    assert!(o.evacuees[3].state == Leaving::Walking && subtitles(&o).contains(line_of(PARTNER_LEAVES, 0)));
    assert!(wait_for(&mut o, 90.0, |o| o.evacuees[3].state == Leaving::Gone));
}

#[test]
fn partner_answers_to_the_key_but_never_covers_what_is_behind() {
    let mut o = with_partner();
    put(&mut o, v3(7.4, 0.0, -30.0));
    o.evacuees[3].body.at = v3(7.4, 0.0, -31.4);
    let look = Bot::look_at(&o, v3(7.4, 1.2, -31.4));
    o.tick(STEP, look);
    assert!(o.target() == Some(Target::Coworker(Who::Deploy)) && o.prompt().contains("esperar"));
    o.use_target(false);
    assert!(o.evacuees[3].state == Leaving::Waiting && o.prompt().contains("vir junto"));
}

/// Out of the window there is no place for both a long line and what the bottom of the screen tells.
#[test]
fn subtitles_stay_clear_of_the_prompt_and_of_the_corner() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let two = font.layout("A\nA", 0.0, false).height;
    let one = font.layout("A", 0.0, false).height;
    assert!(subtitle_bottom(false) - two >= slam_hint_top(&font, "A", 280.0) + one);
    assert!(subtitle_bottom(false) <= 195.0 && subtitle_bottom(true) <= AMMO_TOP);
}

// --- What does not wait, and what does
/// In the middle of a conversation, the call comes when it should: before him, and in sight.
#[test]
fn phone_what_is_urgent_comes_at_once_even_over_a_conversation() {
    let mut o = new_office(5);
    beside(&mut o, Who::Expenses);
    assert!(o.speech.meeting.is_some());
    assert!(wait_for(&mut o, 15.0, |o| messages(o).contains("Portaria: ")), "{}", messages(&o));
    assert!(o.speech.meeting.is_some());
    // Another long one when he is about to come.
    o.arrival_time = o.elapsed + 9.0;
    stay(&mut o, 8.5);
    o.speech.busy = 30.0;
    o.speech.meeting = Some((Who::Expenses, 1));
    assert!(wait_for(&mut o, 1.0, |o| o.announced));
    assert!(messages(&o).contains("convocou você. Agora."), "{}", messages(&o));
    let told = o.elapsed;
    assert!(!o.daniel.active && wait_for(&mut o, 10.0, |o| o.daniel.active));
    assert!(o.elapsed - told > 3.9);
    // It stays up with a subtitle, which goes aside.
    let mut h = Hud::default();
    h.take(&Cue::Message { sender: "a".to_string(), text: "b".to_string(), urgent: true }, 5.0);
    h.take(&Cue::Line { who: Speaker::Leo, text: "x".to_string(), seconds: 3.0, subtitle: true }, 5.0);
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.phone == 1.0 && h.message_left < 4.1);
}

/// The robots talk to everybody on the way: he never arrives before his own call.
#[test]
fn phone_the_call_always_comes_before_him() {
    for seed in 1..=8 {
        let mut o = Office::new(empty_plan(), seed);
        o.begin();
        let mut r = Robot { seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, 85.0);
        let is_call = |cue: &Cue| matches!(cue, Cue::Message { text, .. } if text.contains("convocou você"));
        let is_him = |cue: &Cue| matches!(cue, Cue::Line { who: Speaker::Daniel, .. });
        let (call, him) = (o.cues.iter().position(is_call), o.cues.iter().position(is_him));
        assert!(call.is_some() && him.is_none_or(|him| call.unwrap() < him), "{seed}: {call:?} {him:?}");
    }
}

#[test]
fn phone_a_message_about_what_is_over_never_comes() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.post(Mail::new("a", "sala", About::MeetingRoom));
    o.post(Mail::new("a", "queda", About::Outage));
    o.post(Mail::new("a", "ajuda", About::Help(Who::Meeting)));
    o.post(Mail::new("a", "resto", About::Anything));
    o.speech.busy = 1.0;
    o.speech.told = [true; 4];
    o.speech.met = [true; 4];
    o.colleagues.roster.save(Who::Meeting);
    o.colleagues.roster.use_help(Who::Meeting);
    o.mission.rolled_back = true;
    stay(&mut o, 12.0);
    let all = messages(&o);
    assert!(all.contains("resto") && !all.contains("sala") && !all.contains("queda") && !all.contains("ajuda"), "{all}");
}

/// Hardly begun, it comes again after the urgent one.
#[test]
fn phone_what_an_urgent_message_covers_comes_back() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.send("a", "primeira");
    stay(&mut o, 1.0);
    o.post(Mail::new("b", "urgente", About::Anything).urgent());
    stay(&mut o, 12.0);
    let all = messages(&o);
    assert!(all.starts_with("a: primeira|b: urgente|a: primeira|"), "{all}");
}

/// Freed right as the conversation begins: first all of it, and then the goodbye.
#[test]
fn meeting_the_goodbye_only_comes_after_the_whole_conversation() {
    for who in OTHERS {
        let mut o = quiet_office(5);
        o.intro_sent = 2;
        beside(&mut o, who);
        assert!(o.speech.meeting.is_some());
        stay(&mut o, 2.0);
        finish(&mut o, who);
        let said: Vec<String> = talk(&mut o, 45.0).into_iter().map(|(text, _)| text).collect();
        let is_bye = |text: &String| lines_of(who.pool(FREED)).iter().any(|line| text.ends_with(line.as_str()));
        let bye = said.iter().position(is_bye);
        let turns = (0..).map_while(|i| meeting_turn(who, i)).map(|(_, text, _)| with_pieces(text, &o.speech.password));
        let last = turns.last().unwrap();
        let end = said.iter().position(|text| text.ends_with(&last));
        assert!(end.is_some() && bye == end.map(|end| end + 1), "{who:?}: {said:?}");
    }
}

/// Daniel only breaks in where nobody waits for an answer.
#[test]
fn meeting_nobody_comes_between_a_question_and_its_answer() {
    for who in EVERYBODY {
        for wait in 0..12 {
            let mut o = quiet_office(5);
            o.intro_sent = 2;
            beside(&mut o, who);
            stay(&mut o, wait as f32 * 2.0);
            o.chat(Speaker::Daniel, HE_ROAMS, 4);
            o.speech.keep_last();
            o.chat(Speaker::Crew(Who::Deploy), PARTNER_LEAVES, 0);
            let said: Vec<String> = talk(&mut o, 40.0).into_iter().map(|(text, _)| text).collect();
            let his = said.iter().position(|text| text.ends_with(line_of(HE_ROAMS, 4))).unwrap();
            let asked = |i: usize| said.get(i).and_then(|text| text.split(": ").next());
            let turns: Vec<String> =
                (0..).map_while(|i| meeting_turn(who, i)).map(|(_, text, _)| with_pieces(text, &o.speech.password)).collect();
            let is_turn = |i: usize| said.get(i).is_some_and(|text| turns.iter().any(|turn| text.ends_with(turn.as_str())));
            if his > 0 && is_turn(his - 1) && is_turn(his + 1) {
                assert!(asked(his - 1) == asked(his + 1), "{who:?} {wait}: {said:?}");
            }
        }
    }
}

#[test]
fn daniel_asks_for_his_agent_only_once() {
    let mut o = quiet_office(5);
    o.daniel.active = true;
    o.daniel.anger = 2;
    for _ in 0..4 {
        o.vent();
        stay(&mut o, 6.0)
    }
    let said = subtitles(&o);
    assert!((4..=5).all(|i| said.matches(line_of(HE_ROAMS, i)).count() == 1), "{said}");
}
