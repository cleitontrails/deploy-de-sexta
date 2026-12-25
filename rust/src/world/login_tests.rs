use crate::prelude::*;

/// Standing at the computer with the screen open.
fn at_the_screen(seed: usize) -> Office {
    let mut o = quiet_office(seed);
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    o.open_login();
    o.tick(STEP, Controls::default());
    o
}

fn write(o: &mut Office, text: &str) {
    for letter in text.chars() {
        let mut c = Controls::default();
        c.typed.push(letter);
        o.tick(STEP, c)
    }
}

fn enter(o: &mut Office) {
    o.tick(STEP, Controls { enter_pressed: true, ..Controls::default() })
}

#[test]
fn login_the_right_password_opens_the_rollback_and_small_letters_do() {
    let mut o = at_the_screen(4);
    let password = o.speech.password.concat();
    assert!(password.len() == PASSWORD_LETTERS);
    write(&mut o, &password.to_lowercase());
    assert!(o.login.typed == password && !o.login.unlocked);
    enter(&mut o);
    assert!(o.login.unlocked && !o.login.is_open);
    let half = o.tuning.rollback_seconds * 0.5;
    hold(&mut o, TERMINAL_AIM, half);
    assert!(o.colleagues.rollback > 0.4);
}

#[test]
fn login_without_it_the_computer_only_opens_the_screen() {
    let mut o = quiet_office(4);
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    hold(&mut o, TERMINAL_AIM, 2.0);
    assert!(o.login.is_open && o.colleagues.rollback == 0.0);
    // The key that opened it, still down, does not write.
    let mut c = Controls { use_held: true, ..Controls::default() };
    c.typed.push('e');
    o.close_login();
    o.open_login();
    o.tick(STEP, c);
    assert!(o.login.typed.is_empty());
    // Nor does the last repetition of it, that comes when it is already up.
    o.tick(STEP, Controls { use_held: false, ..c });
    assert!(o.login.typed.is_empty());
    stay(&mut o, 0.2);
    o.tick(STEP, c);
    assert!(o.login.typed == "E");
}

#[test]
fn login_wrong_makes_noise_he_comes_and_it_can_be_tried_again() {
    let mut o = at_the_screen(4);
    let at = o.grid.nearest_point(o.player.at.add(v3(9.0, 0.0, 0.0)));
    o.summon(at, 0.0);
    o.daniel.brain.mood = Mood::Patrol;
    write(&mut o, "AAAA");
    enter(&mut o);
    assert!(!o.login.unlocked && o.login.is_open && o.login.typed.is_empty() && o.login.wrong_left > 0.0);
    assert!(o.daniel.brain.mood != Mood::Patrol, "he heard it");
    let mut o = at_the_screen(4);
    write(&mut o, "AAAA");
    enter(&mut o);
    stay(&mut o, 0.2);
    let says =
        |cue: &Cue| matches!(cue, Cue::Line { who: Speaker::Leo, subtitle: true, text, .. } if text.contains("Errei a senha"));
    assert!(o.cues.iter().any(says));
    write(&mut o, "B");
    assert!(o.login.typed.is_empty(), "it refuses for a moment");
    stay(&mut o, 1.5);
    let password = o.speech.password.concat();
    write(&mut o, &password);
    enter(&mut o);
    assert!(o.login.unlocked);
}

#[test]
fn login_takes_eight_letters_and_the_last_can_be_erased() {
    let mut o = at_the_screen(4);
    write(&mut o, "ab-c 12345678");
    assert!(o.login.typed == "ABC12345");
    let mut c = Controls::default();
    c.typed.erase();
    o.tick(STEP, c);
    assert!(o.login.typed == "ABC1234");
    let mut all = Typed::default();
    "abcdefghijkl".chars().for_each(|letter| all.push(letter));
    assert!(all.keys().flatten().collect::<String>() == "ABCDEFGH");
}

#[test]
fn login_open_the_floor_goes_on_and_the_letters_move_nothing() {
    let mut o = at_the_screen(4);
    let (at, clock) = (o.player.at, o.elapsed);
    let light = o.player.battery.is_on;
    let mut c =
        Controls { ahead: 1.0, run: true, light_pressed: true, pack_pressed: true, slot_pressed: Some(1), ..Controls::default() };
    c.typed.push('f');
    for _ in 0..30 {
        o.tick(STEP, c)
    }
    assert!(o.elapsed > clock + 0.4 && flat_distance(o.player.at, at) < 0.01);
    assert!(!o.pack.is_open && o.player.battery.is_on == light);
    // The phone with the notes comes over it, and the letters still go to the screen.
    o.tick(STEP, Controls { phone_pressed: true, ..Controls::default() });
    stay(&mut o, 1.0);
    assert!(o.player.handset.is_out && o.player.handset.page == PhonePage::Notes && o.login.is_open);
}

/// Every match has its own, and each piece is kept from whoever tells it, in any order.
#[test]
fn login_the_pieces_are_drawn_and_kept_in_the_order_they_are_typed() {
    let all: std::collections::BTreeSet<_> = (0..30).map(|seed| quiet_office(seed).speech.password.concat()).collect();
    assert!(all.len() > 25);
    let mut o = quiet_office(5);
    assert!(o.known_pieces() == [None; 4]);
    for (i, who) in PIECE_ORDER.into_iter().enumerate().rev() {
        o.speech.told[who.index()] = true;
        assert!(o.known_pieces()[i] == Some(o.speech.password[i].as_str()));
        // What is said is what is noted.
        assert!(with_pieces(piece_line(who), &o.speech.password).contains(&o.speech.password[i]), "{who:?}");
    }
    let known: String = o.known_pieces().into_iter().flatten().collect();
    assert!(known == o.speech.password.concat());
}

/// Saved in any order and never listened to, all four pieces still arrive.
#[test]
fn login_nobody_leaves_without_telling_the_piece() {
    for seed in 0..6 {
        let mut o = quiet_office(seed);
        o.mission.find_coworker();
        for who in order_for(seed) {
            o.save_colleague(who, "", "")
        }
        o.start_meeting(Who::Deploy);
        o.player.at = START_AT;
        stay(&mut o, 60.0);
        assert!(!o.known_pieces().contains(&None), "{seed}: {:?}", o.speech.told);
        assert!(o.objective() == line_of(OBJECTIVES, 2));
    }
}

#[test]
fn login_whoever_is_crouched_stays_so_and_the_letter_c_does_not_crouch() {
    let low = Controls { crouch: true, ..Controls::default() };
    let mut o = quiet_office(4);
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    for _ in 0..30 {
        o.tick(STEP, low)
    }
    let seen_from = o.seen_from();
    o.open_login();
    o.tick(STEP, low);
    assert!(o.player.crouching && o.seen_from() == seen_from);
    // With Ctrl down the system gives no letters: it can be let go.
    write(&mut o, "ab");
    stay(&mut o, 0.5);
    assert!(o.login.typed == "AB" && o.player.crouching && o.seen_from() == seen_from);
    o.close_login();
    stay(&mut o, 0.5);
    assert!(!o.player.crouching && o.seen_from() > seen_from * 1.5);
    // Standing, the key C only writes, for as long as it is down.
    o.open_login();
    let mut c = low;
    c.typed.push('c');
    o.tick(STEP, Controls::default());
    o.tick(STEP, c);
    o.tick(STEP, low);
    assert!(o.login.typed == "C" && !o.player.crouching);
    o.tick(STEP, Controls::default());
    o.tick(STEP, low);
    assert!(o.player.crouching, "Ctrl still does");
}

#[test]
fn login_the_click_turns_the_page_of_the_phone_over_it() {
    let mut o = at_the_screen(4);
    let click = Controls { fire_pressed: true, ..Controls::default() };
    o.tick(STEP, click);
    assert!(o.player.handset.page == PhonePage::Notes);
    o.tick(STEP, Controls { phone_pressed: true, ..Controls::default() });
    stay(&mut o, 1.0);
    o.tick(STEP, click);
    assert!(o.player.handset.page == PhonePage::Map && o.login.is_open);
}

#[test]
fn login_what_is_typed_and_erased_at_once_keeps_its_order() {
    let mut o = at_the_screen(4);
    let mut c = Controls::default();
    c.typed.push('a');
    c.typed.erase();
    let mut later = Typed::default();
    later.push('b');
    c.typed = c.typed.and(later);
    o.tick(STEP, c);
    assert!(o.login.typed == "B");
}

/// The pieces are always in sight, whatever the phone gets meanwhile.
#[test]
fn login_no_message_covers_the_notes() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let mut o = at_the_screen(4);
    let mut whole = 0;
    for step in 0..2 {
        o.speech.told = [true; 4];
        if step == 1 {
            o.mission.find_coworker();
            OTHERS.into_iter().for_each(|who| o.save_colleague(who, "", ""))
        }
        for sender in ["Portaria", &names().meetings, name_of(FROM_THE_SYSTEM), name_of(FROM_THE_TEAM), name_of(FROM_THE_BOARD)] {
            for message in ["Daniel convocou você. Agora.", line_of(FROM_THE_BOARD, 0), &"palavra ".repeat(20)] {
                let h = Hud { sender: sender.to_string(), message: message.to_string(), message_left: 5.0, ..Hud::default() };
                let (top, text) = message_under_notes(&font, &h, &o);
                assert!(top >= notes_bottom(&font, &o), "{sender}: {top} {}", notes_bottom(&font, &o));
                assert!(top < HINT_TOP && text.contains(sender));
                whole += usize::from(text.contains(message));
            }
        }
    }
    assert!(whole > 0, "the short ones fit");
}
