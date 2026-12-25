use crate::prelude::*;

/// What is said after ten seconds of pictures that take so many milliseconds.
fn verdict(milliseconds: f32, frame_limit: u32) -> Speed {
    let mut pace = Pace::default();
    let count = (10_000.0 / milliseconds) as usize;
    (0..count).find_map(|_| pace.note(milliseconds / 1000.0, frame_limit)).unwrap()
}

#[test]
fn pace_what_keeps_up_stays_and_what_does_not_is_told() {
    assert!(verdict(33.4, 30) == Speed::Enough);
    assert!(verdict(16.7, 60) == Speed::Enough);
    // A monitor of 75 pictures shows one in three.
    assert!(verdict(40.0, 30) == Speed::Enough);
    assert!(verdict(33.4, 60) == Speed::Slow);
    assert!(verdict(50.0, 30) == Speed::Unplayable && verdict(50.0, 60) == Speed::Unplayable);
    assert!(verdict(600.0, 30) == Speed::Unplayable);
}

#[test]
fn pace_a_hitch_or_the_first_moments_are_not_slowness() {
    let mut pace = Pace::default();
    // The first pictures are slow, and later one in twenty.
    let mut said = Vec::new();
    for i in 0..600 {
        let time = if i < 6 || i % 20 == 0 { 0.25 } else { 0.0334 };
        said.extend(pace.note(time, 30))
    }
    assert!(said.len() >= 3 && said.iter().all(|speed| *speed == Speed::Enough));
}

#[test]
fn pace_the_automatic_choice_goes_down_one_step_at_a_time_and_remembers() {
    let mut s = Settings::default();
    assert!(s.look(true) == Some(Quality::Medium) && s.look(false).is_none());
    assert!(!s.lighten(Speed::Enough) && s.lighten(Speed::Slow));
    assert!(s.look(true) == Some(Quality::Low));
    // Slow but playable, the lowest quality stays.
    assert!(!s.lighten(Speed::Slow) && s.look(true) == Some(Quality::Low));
    assert!(s.lighten(Speed::Unplayable) && s.look(true).is_none());
    let read = Settings::parse(&s.format());
    assert!(read == s && read.look(true).is_none());
    assert!(!s.lighten(Speed::Unplayable));
}

#[test]
fn pace_what_the_player_chose_is_theirs() {
    let mut s = Settings { graphics: Graphics::High, ..Settings::default() };
    assert!(!s.lighten(Speed::Unplayable) && s.look(false) == Some(Quality::Medium));
    s.change_graphics();
    assert!(s.graphics == Graphics::Light && s.look(true).is_none());
    s.is_high_too_heavy = true;
    s.change_graphics();
    assert!(s.graphics == Graphics::Automatic && s.look(true) == Some(Quality::Medium));
}
