//! Menus, options, pause, objective, capture and end, without a window. Same checks as
//! `tests/verify_options.gd`, `verify_flow.gd` and the capture in `verify_level.gd`.

use crate::prelude::*;

pub fn fresh_session() -> Session {
    Session::new(empty_plan(), 40)
}

/// Playing, with nobody coming.
pub fn playing_session() -> Session {
    let mut s = fresh_session();
    s.with_daniel = false;
    s.start_attempt();
    s
}

pub fn run_for(s: &mut Session, seconds: f32) {
    for _ in 0..((seconds * 60.0) as usize) {
        s.advance(TICK, Input::default())
    }
}

pub fn chosen(s: &Session) -> Action {
    s.rows()[s.cursor].action
}

#[test]
fn session_opens_on_the_title_and_the_keys_walk_around_its_menu() {
    let mut s = fresh_session();
    assert!(s.screen == Screen::Title && chosen(&s) == Action::Start);
    s.advance(TICK, Input { down: true, ..Default::default() });
    assert!(chosen(&s) == Action::Options);
    s.advance(TICK, Input { up: true, ..Default::default() });
    s.advance(TICK, Input { up: true, ..Default::default() });
    assert!(chosen(&s) == Action::Quit && !s.wants_to_quit);
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.wants_to_quit && s.must_save);
}

#[test]
fn session_a_click_counts_where_it_lands_and_only_there() {
    let mut s = fresh_session();
    let row = s.rows()[0].y + 4.0;
    s.advance(TICK, Input { click: true, drag: true, pointer_x: 160.0, pointer_y: 20.0, ..Default::default() });
    assert!(s.screen == Screen::Title);
    s.advance(TICK, Input { click: true, drag: true, pointer_x: 160.0, pointer_y: row, ..Default::default() });
    assert!(s.screen == Screen::Playing);
}

#[test]
fn options_open_in_place_of_the_menu_change_at_once_and_esc_closes_only_them() {
    let mut s = fresh_session();
    s.choose(Action::Options);
    assert!(s.in_options && chosen(&s) == Action::Volume);
    for _ in 0..10 {
        s.advance(TICK, Input { left: true, ..Default::default() })
    }
    assert!((s.settings.volume - 0.5).abs() < 0.001 && s.rows()[0].label == "Volume: 50%");
    // With the mouse: the whole way to the left is silence.
    let bar = s.rows()[0].y + 18.0;
    s.advance(TICK, Input { click: true, drag: true, pointer_x: SLIDER_LEFT - 5.0, pointer_y: bar, ..Default::default() });
    assert!(s.settings.volume == 0.0);
    s.advance(TICK, Input { drag: true, pointer_x: SLIDER_LEFT + SLIDER_WIDTH * 0.25, pointer_y: bar, ..Default::default() });
    assert!((s.settings.volume - 0.25).abs() < 0.001);
    s.advance(TICK, Input { down: true, ..Default::default() });
    for _ in 0..7 {
        s.advance(TICK, Input { right: true, ..Default::default() })
    }
    assert!((s.settings.mouse_sensitivity - 1.7).abs() < 0.001 && s.rows()[1].label == "Sensibilidade do mouse: 1.7");
    s.advance(TICK, Input { down: true, ..Default::default() });
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(!s.settings.fullscreen, "the whole screen is where it begins");
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.settings.fullscreen && !s.must_save);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(!s.in_options && s.screen == Screen::Title && s.must_save && chosen(&s) == Action::Options);
}

#[test]
fn options_the_click_that_opens_them_moves_no_bar() {
    let mut s = playing_session();
    s.advance(TICK, Input { escape: true, ..Default::default() });
    let at = s.rows()[1].y + 5.0;
    s.advance(TICK, Input { click: true, drag: true, pointer_x: 160.0, pointer_y: at, ..Default::default() });
    assert!(s.in_options);
    for _ in 0..5 {
        s.advance(TICK, Input { drag: true, pointer_moved: true, pointer_x: 150.0, pointer_y: at, ..Default::default() })
    }
    assert!(s.settings == Settings::default());
}

#[test]
fn options_from_the_pause_they_go_back_to_the_pause_and_the_sensitivity_counts_at_once() {
    let mut s = playing_session();
    let mut yaw = s.office.player.yaw;
    s.advance(TICK, Input { controls: Controls { turn: 0.1, ..Default::default() }, ..Default::default() });
    assert!((s.office.player.yaw - yaw - 0.1).abs() < 0.001);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(s.screen == Screen::Paused);
    s.choose(Action::Options);
    s.settings.mouse_sensitivity = 0.6;
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(!s.in_options && s.screen == Screen::Paused);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(s.screen == Screen::Playing);
    yaw = s.office.player.yaw;
    s.advance(TICK, Input { controls: Controls { turn: 0.1, ..Default::default() }, ..Default::default() });
    assert!((s.office.player.yaw - yaw - 0.06).abs() < 0.001);
}

#[test]
fn options_the_file_is_written_read_back_and_nothing_breaks_without_it() {
    let folder = std::env::temp_dir().join(format!("deploy-settings-{}", std::process::id()));
    let path = folder.join("novo/settings.cfg");
    assert!(load_settings(&path) == Settings::default());
    let wanted = Settings { mouse_sensitivity: 1.7, volume: 0.25, fullscreen: false, frame_limit: 60, ..Settings::default() };
    write_settings(&path, &wanted).unwrap();
    assert!(load_settings(&path) == wanted);
    write_settings(&path, &Settings::default()).unwrap();
    assert!(load_settings(&path) == Settings::default());
    // No leftovers beside it.
    assert!(std::fs::read_dir(folder.join("novo")).unwrap().count() == 1);
    // Where it cannot be written, it says so and nothing breaks.
    assert!(write_settings(&path.join("settings.cfg"), &wanted).is_err());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn pause_time_stops_and_messages_notices_and_the_objective_wait() {
    let mut s = playing_session();
    s.office.intro_sent = 2;
    s.hud.take(&Cue::Message { sender: "Portaria".to_string(), text: "Teste".to_string(), urgent: false }, 3.0);
    s.hud.take(&Cue::Notice("Teste".to_string()), 3.0);
    run_for(&mut s, 1.0);
    let elapsed = s.office.elapsed;
    let played = s.play_time;
    assert!(s.hud.phone == 1.0 && s.hud.objective_left > 0.0);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    let left = s.hud.objective_left;
    run_for(&mut s, 10.0);
    assert!(s.office.elapsed == elapsed && s.play_time == played && s.hud.phone == 1.0 && s.hud.objective_left == left);
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    run_for(&mut s, 1.0);
    assert!(s.screen == Screen::Playing && s.hud.phone == 1.0 && s.hud.notice_left > 0.0);
    run_for(&mut s, 4.0);
    assert!(s.hud.phone == 0.0 && s.hud.notice_left <= 0.0);
}

#[test]
fn focus_losing_it_pauses_the_game_and_nothing_else() {
    let mut s = fresh_session();
    let away = Input { focused: false, ..Default::default() };
    s.advance(TICK, away);
    assert!(s.screen == Screen::Title);
    s.start_attempt();
    s.advance(TICK, away);
    assert!(s.screen == Screen::Paused);
    s.advance(TICK, away);
    assert!(s.screen == Screen::Paused);
}

#[test]
fn objective_shown_at_the_start_and_at_each_change_never_for_what_does_not_change_it() {
    let mut s = playing_session();
    assert!(s.hud.objective.contains(&names().coworkers[3]) && s.hud.objective_left > 0.0);
    run_for(&mut s, 7.0);
    assert!(s.hud.objective_left <= 0.0);
    // The receipt taken early.
    s.office.take(2);
    run_for(&mut s, 0.1);
    assert!(s.hud.objective_left <= 0.0);
    s.office.examine(Who::Deploy);
    run_for(&mut s, 0.1);
    assert!(s.hud.objective.ends_with(line_of(OBJECTIVES, 1)) && s.hud.objective_left > 0.0);
    s.hud.objective_left = 0.0;
    finish(&mut s.office, Who::Expenses);
    run_for(&mut s, 0.1);
    assert!(s.hud.objective_left > 0.0);
    finish(&mut s.office, Who::Meeting);
    finish(&mut s.office, Who::Contract);
    run_for(&mut s, 0.1);
    assert!(s.hud.objective.ends_with(line_of(OBJECTIVES, 2)) && s.hud.objective.contains(&names().deploy_system));
}

pub fn catch_player(s: &mut Session, why: Reason) {
    s.office.cues.push(Cue::Caught(why));
    s.office.running = false;
    s.advance(TICK, Input::default())
}

#[test]
fn capture_tells_why_holds_the_view_for_a_moment_and_starts_again() {
    let mut s = playing_session();
    run_for(&mut s, 2.0);
    catch_player(&mut s, Reason::Noise);
    assert!(s.screen == Screen::Caught && reason_text(s.reason).contains("barulho") && s.rows().is_empty());
    s.advance(TICK, Input { use_key: true, confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Caught);
    run_for(&mut s, 3.0);
    assert!(s.rows()[0].label == "[E] Tentar de novo");
    s.advance(TICK, Input { use_key: true, confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Playing && s.office.elapsed < 0.1 && s.play_time < 0.1);
}

/// Everything that a match changes, to compare one with another.
fn state_of(o: &Office) -> String {
    let c = &o.colleagues;
    let doors: Vec<_> = o.doors.iter().map(|d| (d.is_open, d.locked, d.angle, o.solids[d.solid].layer)).collect();
    let people: Vec<_> = o.coworkers.iter().map(|p| (p.is_here, o.solids[p.solid].layer)).collect();
    let away: Vec<_> = o.evacuees.iter().map(|e| e.state).collect();
    let items: Vec<_> = o.pickups.iter().map(|i| i.taken).collect();
    let helps: Vec<_> = EVERYBODY.iter().map(|who| (c.roster.is_saved(*who), c.roster.help(*who))).collect();
    let p = &o.player;
    format!(
        "{:?} {:?} {doors:?} {people:?} {away:?} {items:?} {helps:?} {:?} {:?} {:?} {:?} {:?}",
        o.mission.step(),
        (p.at.x, p.at.z, o.mission.has_badge, p.battery.ratio(), p.battery.is_on, p.spare_light, p.stamina.ratio(), p.spot),
        (c.rollback, c.attachment, c.renewal.progress, c.meeting.remaining(), c.report.has_receipt, c.report.attached),
        (o.evacuees[3].state, o.daniel.active, o.daniel.anger, o.daniel.tuning.patrol_speed, o.daniel.tuning.inspect_chance),
        (o.exit.lock, o.exit.lets_out, o.last_stretch, o.elapsed, o.arrival_time, o.intro_sent),
        (o.announced, o.arrived, o.later.len(), o.pending_noise.is_some(), o.bright_noticed),
        o.director.tuning.relief_seconds,
    )
}

#[test]
fn capture_loses_the_whole_match_and_the_next_one_begins_from_nothing() {
    let mut s = fresh_session();
    s.start_attempt();
    let first = state_of(&s.office);
    for saved in 0..=OTHERS.len() {
        s.office.examine(Who::Deploy);
        s.office.finish_rollback();
        for who in &OTHERS[..saved] {
            finish(&mut s.office, *who);
        }
        s.office.use_switch(0);
        s.office.use_door(0);
        s.office.player.battery.toggle();
        run_for(&mut s, 2.0);
        assert!(state_of(&s.office) != first && s.office.colleagues.roster.count() == saved + 1);
        catch_player(&mut s, Reason::Sight);
        run_for(&mut s, 3.0);
        assert!(s.rows().len() == 1 && s.rows()[0].label == "[E] Tentar de novo");
        s.advance(TICK, Input { use_key: true, ..Default::default() });
        assert!(s.screen == Screen::Playing && s.play_time == 0.0);
        assert_eq!(state_of(&s.office), first);
        assert!(s.hud.objective.ends_with(&s.office.objective()) && s.colleagues_text().lines().count() == 4);
    }
}

#[test]
fn threshold_caught_beside_the_open_exit_nobody_wins_afterwards() {
    let mut s = playing_session();
    catch_player(&mut s, Reason::Sight);
    s.office.cues.push(Cue::Won);
    s.play(TICK, Controls::default());
    assert!(s.screen == Screen::Caught);
}

/// Whoever is still walking presses S and E with the end already on the screen: that closed the game.
pub fn check_end_waits_for_the_keys(s: &mut Session) {
    let screen = s.screen;
    for _ in 0..25 {
        s.advance(TICK, Input { down: true, ..Default::default() });
        s.advance(
            TICK,
            Input { confirm: true, use_key: true, click: true, pointer_x: 160.0, pointer_y: 195.0, ..Default::default() },
        );
        assert!(s.screen == screen && !s.wants_to_quit && s.rows().is_empty());
    }
    run_for(s, 0.5);
    assert!(s.screen == screen && chosen(s) == Action::Again);
}

#[test]
fn end_tells_who_left_how_long_it_took_and_goes_back_to_the_title() {
    let mut s = playing_session();
    leave_now(&mut s.office);
    s.advance(TICK, Input::default());
    assert!(s.screen == Screen::Won && s.office.colleagues.roster.is_complete());
    check_end_waits_for_the_keys(&mut s);
    assert!(clock_text(65.9) == "1:05" && clock_text(605.0) == "10:05");
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Title && s.play_time == 0.0 && !s.office.mission.rolled_back);
}

#[test]
fn hud_the_colleagues_lines_say_who_speaks() {
    let mut h = Hud::default();
    let line = |subtitle| Cue::Line { who: Speaker::Crew(Who::Deploy), text: "Oi".to_string(), seconds: 2.0, subtitle };
    h.take(&line(false), 3.0);
    assert!(h.subtitle.is_empty());
    h.take(&line(true), 3.0);
    assert!(h.subtitle == format!("{}: Oi", names().coworkers[3]) && h.subtitle_left == 2.0);
    // The call waits for the end of what is being read.
    h.take(&Cue::Shout(Vec3::ZERO), 3.0);
    assert!(h.subtitle.ends_with(": Oi"));
    h.update(1.9);
    assert!(h.subtitle.ends_with(": Oi"));
    h.update(0.2);
    assert!(h.subtitle_left == SHOUT_SECONDS);
    assert!(h.subtitle == format!("{}: {}, tem um minutinho?", names().coworkers[1], names().manager));
}

#[test]
fn sounds_the_pause_holds_them_and_another_attempt_starts_without_those_of_the_last_one() {
    let mut s = fresh_session();
    s.with_daniel = false;
    assert!(s.hush(Screen::Title, 0) == Hush::Keep);
    s.start_attempt();
    assert!(s.hush(Screen::Title, 0) == Hush::Clear);
    let attempts = s.attempts;
    s.advance(TICK, Input::default());
    assert!(s.hush(Screen::Playing, attempts) == Hush::Keep);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(s.hush(Screen::Playing, attempts) == Hush::Freeze);
    s.advance(TICK, Input { down: true, ..Default::default() });
    assert!(s.hush(Screen::Paused, attempts) == Hush::Keep);
    s.advance(TICK, Input { escape: true, ..Default::default() });
    assert!(s.hush(Screen::Paused, attempts) == Hush::Thaw);
    // The capture does not cut what he is saying; trying again does.
    s.office.cues.push(Cue::Caught(Reason::Sight));
    s.advance(TICK, Input::default());
    assert!(s.screen == Screen::Caught && s.hush(Screen::Playing, attempts) == Hush::Keep);
    s.locked_left = 0.0;
    s.advance(TICK, Input { use_key: true, ..Default::default() });
    assert!(s.screen == Screen::Playing && s.hush(Screen::Caught, attempts) == Hush::Clear);
    s.show_title();
    assert!(s.hush(Screen::Won, attempts + 1) == Hush::Clear);
}

#[test]
fn options_only_a_whole_path_is_a_place_for_the_file() {
    let end = "deploy-de-sexta-rust/settings.cfg";
    let file = |config: &str, home: &str| {
        let path = |text: &str| (!text.is_empty()).then(|| text.into());
        settings_file(path(config), path(home)).map(|p| p.display().to_string())
    };
    assert!(file("/x", "/home/a") == Some(format!("/x/{end}")));
    assert!(file("", "/home/a") == Some(format!("/home/a/.config/{end}")));
    assert!(file("rel", "/home/a") == Some(format!("/home/a/.config/{end}")));
    assert!(file("rel", "").is_none() && file("", "rel").is_none());
}

#[test]
fn options_the_limit_of_pictures_goes_from_30_to_60_and_back() {
    let mut s = fresh_session();
    s.choose(Action::Options);
    s.cursor = s.rows().iter().position(|row| row.action == Action::FrameLimit).unwrap();
    for expected in [60, 30] {
        s.advance(TICK, Input { confirm: true, ..Input::default() });
        assert!(s.settings.frame_limit == expected && s.rows()[s.cursor].label.ends_with(&expected.to_string()));
    }
    s.choose(Action::Back);
    assert!(s.must_save);
}

#[test]
fn frames_shorter_than_a_step_keep_the_turn_and_the_presses_for_the_next_one() {
    let mut s = playing_session();
    let yaw = s.office.player.yaw;
    let turned = |s: &Session| s.office.player.yaw - yaw;
    let controls = Controls { turn: 0.1, light_pressed: true, ..Default::default() };
    s.advance(TICK * 0.4, Input { controls, ..Default::default() });
    assert!(s.office.elapsed == 0.0 && turned(&s) == 0.0 && !s.office.player.battery.is_on);
    let controls = Controls { turn: 0.05, ..Default::default() };
    s.advance(TICK * 0.4, Input { controls, ..Default::default() });
    assert!(turned(&s) == 0.0);
    s.advance(TICK * 0.4, Input::default());
    assert!((turned(&s) - 0.15).abs() < 0.001 && s.office.player.battery.is_on);
    // Only once: neither the turn nor the key happens again.
    run_for(&mut s, 0.2);
    assert!((turned(&s) - 0.15).abs() < 0.001 && s.office.player.battery.is_on);
}

#[test]
fn frames_at_30_have_two_steps_and_a_turn_or_a_press_counts_in_only_one() {
    let mut s = playing_session();
    let yaw = s.office.player.yaw;
    let controls = Controls { turn: 0.1, light_pressed: true, ..Default::default() };
    s.advance(TICK * 2.0, Input { controls, ..Default::default() });
    assert!((s.office.elapsed - TICK * 2.0).abs() < 0.001);
    assert!((s.office.player.yaw - yaw - 0.1).abs() < 0.001 && s.office.player.battery.is_on);
}

#[test]
fn frames_after_a_hitch_the_game_slows_down_instead_of_jumping() {
    let mut s = playing_session();
    s.advance(5.0, Input::default());
    assert!(s.office.elapsed > 0.05 && s.office.elapsed < 0.11);
    // Nor does it run after the lost time.
    let before = s.office.elapsed;
    s.advance(TICK, Input::default());
    assert!(s.office.elapsed - before < TICK * 2.5);
}

/// How many bodies of him the renderer is told to draw.
fn bodies(o: &Office, who: Who) -> usize {
    scene_of(o).clusters().flat_map(|(_, props)| props).filter(|p| p.mesh == piece(who, B_HEAD)).count()
}

#[test]
fn people_there_is_only_one_of_each_until_they_leave_the_building() {
    let mut s = playing_session();
    let check = |o: &Office, when: &str| {
        for who in EVERYBODY {
            let expected = usize::from(o.evacuees[who.index()].state != Leaving::Gone);
            assert!(bodies(o, who) == expected, "{} aparece {} vezes {when}", who.name(), bodies(o, who));
        }
    };
    check(&s.office, "no início");
    for who in [Who::Deploy, Who::Expenses, Who::Meeting, Who::Contract] {
        finish(&mut s.office, who);
        check(&s.office, "logo depois de um resgate");
        stay(&mut s.office, 1.0);
        check(&s.office, "a caminho da saída");
    }
    assert!(wait_for(&mut s.office, 180.0, |o| o.evacuees.iter().all(|e| e.state == Leaving::Gone)));
    check(&s.office, "com os quatro fora");
    catch_player(&mut s, Reason::Sight);
    s.choose(Action::Retry);
    check(&s.office, "depois de tentar de novo");
}

#[test]
fn frames_a_thrown_mug_leaves_the_hand_only_once() {
    let mut s = playing_session();
    s.office.pick_up(0);
    let controls = Controls { throw_pressed: true, ..Default::default() };
    s.advance(TICK * 0.4, Input { controls, ..Default::default() });
    assert!(s.office.flight.is_none() && s.office.held().is_some());
    s.advance(TICK * 0.7, Input::default());
    assert!(s.office.flight.is_some() && s.office.held().is_none() && !s.pending.throw_pressed);
}

// --- The phone and its map
fn press_tab(s: &mut Session) {
    let controls = Controls { phone_pressed: true, ..Default::default() };
    s.advance(TICK, Input { controls, ..Default::default() });
}

fn walk(s: &mut Session, steps: usize, controls: Controls) {
    for _ in 0..steps {
        s.advance(TICK, Input { controls, ..Default::default() });
    }
}

#[test]
fn map_comes_out_of_the_pocket_with_tab_and_the_game_goes_on() {
    let mut s = playing_session();
    s.office.player.battery.toggle();
    press_tab(&mut s);
    let hand = s.office.player.handset;
    assert!(hand.is_out && hand.raise > 0.0 && hand.raise < 0.1 && !s.office.player.battery.is_on);
    let (clock, from) = (s.office.elapsed, s.office.player.at);
    walk(&mut s, 60, Controls { ahead: 1.0, run: true, ..Default::default() });
    let p = &s.office.player;
    assert!(p.handset.raise == 1.0 && s.office.elapsed > clock + 0.9);
    // It walks, slowly, and never runs.
    assert!(!p.running && flat_distance(from, p.at) > 0.5 && p.velocity.length() < p.tuning.walk_speed * 0.6);
    // The click changes the page and throws nothing.
    s.office.hold_only(Thing::Mug);
    walk(&mut s, 1, Controls { fire_pressed: true, ..Default::default() });
    assert!(s.office.player.handset.page == PhonePage::Notes && s.office.held().is_some() && s.office.flight.is_none());
    press_tab(&mut s);
    assert!(!s.office.player.handset.is_out && !s.office.player.battery.is_on);
    walk(&mut s, 40, Controls::default());
    // Back in the pocket, the flashlight is lit again.
    assert!(!s.office.player.handset.is_in_hand() && s.office.player.battery.is_on);
    press_tab(&mut s);
    catch_player(&mut s, Reason::Sight);
    s.choose(Action::Retry);
    assert!(!s.office.player.handset.is_out);
}

#[test]
fn map_what_needs_the_hand_puts_the_phone_away() {
    let mut s = playing_session();
    for controls in
        [Controls { light_pressed: true, ..Default::default() }, Controls { throw_pressed: true, ..Default::default() }]
    {
        s.office.hold_only(Thing::Mug);
        press_tab(&mut s);
        walk(&mut s, 50, Controls::default());
        assert!(s.office.player.handset.raise == 1.0);
        walk(&mut s, 1, controls);
        assert!(!s.office.player.handset.is_out);
        walk(&mut s, 40, Controls::default());
        assert!(!s.office.player.handset.is_in_hand());
        assert!(s.office.player.battery.is_on, "the flashlight that was asked for, and then the one that was lit");
    }
}

/// From the pocket to the eyes without jumps, turned to the face at the end and pixel for pixel.
#[test]
fn map_the_phone_moves_smoothly_and_ends_where_the_screen_is() {
    for (width, height) in SHAPES {
        phone_comes_up(Frame::of(width, height))
    }
}

fn phone_comes_up(frame: Frame) {
    let mut last = phone_pose(frame, 0.0, (0.0, 0.0));
    let below = on_picture(frame, last.translation).is_none_or(|(_, y)| y > frame.height + 20.0);
    assert!(below || frame.aspect() < 1.0, "it begins out of sight");
    let steps = (TAKE_OUT_SECONDS / TICK) as usize;
    for i in 1..=steps {
        let now = phone_pose(frame, i as f32 / steps as f32, (0.0, 0.0));
        assert!(now.translation.distance(last.translation) < 0.03 && now.x.dot(last.x) > 0.98 && now.z.dot(last.z) > 0.98);
        last = now;
    }
    let (width, height) = PHONE_SCREEN;
    let corner = |u: f32, v: f32| last.transform_point3(v3(u * width * PHONE_PIXEL * 0.5, v * height * PHONE_PIXEL * 0.5, 0.0));
    let near = |a: Option<(f32, f32)>, b: (f32, f32)| a.is_some_and(|a| (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05);
    let (left, top) = phone_corner(frame);
    assert!(near(on_picture(frame, corner(-1.0, 1.0)), (left, top)), "{frame:?}");
    assert!(near(on_picture(frame, corner(1.0, -1.0)), (left + width, top + height)), "{frame:?}");
    assert!(left + width <= frame.width && top + height <= frame.height);
}

#[test]
fn map_shows_only_what_was_visited_with_its_names() {
    let mut s = playing_session();
    s.advance(TICK, Input::default());
    let names = |s: &Session| known_zones(&s.office).into_iter().map(place_name).collect::<Vec<_>>();
    assert!(names(&s) == ["Mesas Leste"]);
    for (at, name) in [(v3(12.0, 0.0, -28.0), "RH"), (v3(-6.0, 0.0, -52.0), "Recepção"), (v3(5.8, 0.0, -100.0), "Cozinha")] {
        s.office.player.at = at;
        s.advance(TICK, Input::default());
        assert!(names(&s).iter().any(|known| known == name), "{name}");
    }
    assert!(names(&s).len() == 4 && s.office.visited.iter().filter(|v| **v).count() == 4);
}

/// Everything fits across, north is up, and the player is always in the strip.
#[test]
fn map_the_whole_floor_fits_on_the_phone() {
    let mut o = playing_session().office;
    o.visited = [true; ZONES.len()];
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let known = known_zones(&o);
    assert!(known.len() == ZONES.len());
    for (i, zone) in known.iter().enumerate() {
        assert!(zone_number(*zone) == i + 1);
        let wide = font.layout(&name_on_map(*zone), 0.0, false).width;
        assert!(wide + 2.0 <= PHONE_SCREEN.0, "{}: {wide}", name_on_map(*zone));
        let tall = font.layout(&place_name(*zone), PHONE_SCREEN.0 - 6.0, false).height;
        assert!(12.0 + tall <= MAP_TOP, "{}: {tall}", place_name(*zone));
    }
    for z in &ZONES {
        let a = z.area;
        let at = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
        o.player.at = at;
        let ((left, top), (right, bottom)) = (on_map(v3(a.x, 0.0, a.z), at), on_map(v3(a.x + a.width, 0.0, a.z + a.depth), at));
        assert!(left >= 0.0 && right <= PHONE_SCREEN.0 && left < right && top < bottom);
        let (x, y) = on_map(at, at);
        assert!(x > 0.0 && x < PHONE_SCREEN.0 && (MAP_TOP..=MAP_BOTTOM).contains(&y));
        let named = named_zones(&o);
        assert!(named.len() == NAMED && !named.contains(&zone_of(at).unwrap()));
    }
}

#[test]
fn map_tells_where_the_fire_closes_the_way_even_if_never_visited() {
    let mut o = playing_session().office;
    o.start_fire();
    let fire = o.fire.as_mut().unwrap();
    let zone = 3;
    fire.blocked = fire.pieces.iter().position(|p| p.zone == zone);
    o.visited = [false; ZONES.len()];
    assert!(known_zones(&o) == [zone] && closed_piece(&o).unwrap().zone == zone && named_zones(&o)[0] == zone);
    o.visited[0] = true;
    assert!(known_zones(&o).len() == 2);
}

/// E is a letter of the password and also tries again.
#[test]
fn capture_while_typing_the_key_of_a_letter_does_not_begin_another_attempt() {
    let key = Input { use_key: true, confirm: true, ..Default::default() };
    for (types, seconds) in [(true, 2.4), (false, 0.8)] {
        let mut s = playing_session();
        if types {
            s.office.open_login()
        }
        s.office.cues.push(Cue::Caught(Reason::Sight));
        s.advance(TICK, Input::default());
        for _ in 0..(seconds / TICK) as usize {
            s.advance(TICK, key)
        }
        assert!(s.screen == Screen::Caught && s.attempts == 1 && s.rows().is_empty());
        run_for(&mut s, 0.2);
        s.advance(TICK, key);
        assert!(s.screen == Screen::Playing && s.attempts == 2);
    }
}

#[test]
fn pack_open_still_tells_the_messages_and_the_notices() {
    let mut h = Hud { sender: "Portaria".to_string(), message: "Oi".to_string(), message_left: 3.0, ..Hud::default() };
    assert!(message_over_pack(&h) == Some("Portaria: Oi".to_string()));
    // Its time stands still under a subtitle, unless it cannot wait.
    h.subtitle_left = 1.0;
    assert!(message_over_pack(&h).is_none());
    h.is_urgent = true;
    assert!(message_over_pack(&h).is_some());
}
