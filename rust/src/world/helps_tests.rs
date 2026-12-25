//! The three helps on the floor. Same checks as `tests/verify_helps.gd`.

use crate::prelude::*;

/// These saved, Daniel on the floor but busy with nothing.
pub fn helped_office(saved: &[Who]) -> Office {
    let mut o = joined_office(8, true);
    o.summon(v3(0.0, 0.0, -12.0), 0.0);
    for who in saved {
        finish(&mut o, *who)
    }
    stay(&mut o, 0.05);
    o
}

pub fn press_light(o: &mut Office) {
    o.tick(STEP, Controls { light_pressed: true, ..Default::default() })
}

/// He stands where he is and notices nothing.
pub fn numb(o: &mut Office) {
    o.daniel.active = false;
}

#[test]
fn light_the_next_f_turns_on_the_strong_one_which_spends_no_battery_and_ends_once() {
    let mut o = helped_office(&[Who::Expenses]);
    numb(&mut o);
    if o.player.battery.is_on {
        press_light(&mut o)
    }
    press_light(&mut o);
    assert!(o.player.is_spare_light_on() && o.player.light_level() > 1.0 && notices(&o).contains("luz forte"));
    let battery = o.player.battery.ratio();
    stay(&mut o, 5.0);
    assert!(o.player.battery.ratio() == battery);
    press_light(&mut o);
    let left = o.player.spare_light;
    stay(&mut o, 2.0);
    assert!(o.player.spare_light == left && !o.player.battery.is_on);
    press_light(&mut o);
    o.player.spare_light = 0.05;
    stay(&mut o, 0.2);
    assert!(!o.player.is_spare_light_on() && o.player.battery.is_on && o.player.light_level() <= 1.0);
    assert!(o.colleagues.roster.help(Who::Expenses) == Help::Used && notices(&o).contains("apagou"));
    press_light(&mut o);
    press_light(&mut o);
    assert!(!o.player.is_spare_light_on());
}

#[test]
fn light_with_the_player_s_own_already_on_f_changes_to_the_strong_one() {
    let mut o = helped_office(&Vec::new());
    numb(&mut o);
    press_light(&mut o);
    assert!(o.player.battery.is_on);
    o.player.spare_light = 60.0;
    stay(&mut o, 0.5);
    assert!(!o.player.is_spare_light_on() && o.player.spare_light == 60.0);
    press_light(&mut o);
    assert!(o.player.is_spare_light_on());
    press_light(&mut o);
    assert!(!o.player.battery.is_on);
}

#[test]
fn light_without_battery_the_strong_one_still_turns_on_and_then_there_is_only_the_phone() {
    let mut o = helped_office(&[Who::Expenses]);
    numb(&mut o);
    o.player.battery.restore(0.0);
    press_light(&mut o);
    assert!(o.player.is_spare_light_on());
    o.player.spare_light = 0.05;
    stay(&mut o, 0.2);
    assert!(o.player.battery.is_on && o.player.battery.is_empty() && o.player.light_level() < 0.3);
    press_light(&mut o);
    assert!(!o.player.battery.is_on);
}

pub fn call(o: &mut Office, phone: usize) {
    put(o, PHONES[phone].point(v3(0.0, 0.0, 0.9)));
    let aim = Errand::Call(phone).aim(o);
    use_at(o, aim)
}

#[test]
fn phone_he_goes_far_away_to_see_who_called_once() {
    let mut o = helped_office(&[Who::Meeting]);
    o.daniel.at = v3(7.4, 0.0, -20.0);
    call(&mut o, 1);
    assert!(o.daniel.brain.mood == Mood::Investigate && o.daniel.brain.target.distance(o.player.at) > 15.0);
    assert!(subtitles(&o).contains("tem um minutinho?") && o.colleagues.roster.help(Who::Meeting) == Help::Used);
    assert!(wait_for(&mut o, 60.0, |x| x.daniel.at.distance(x.daniel.brain.target) < 1.5));
    o.daniel.brain.enter(Mood::Patrol);
    o.player.at = PHONES[1].point(v3(0.0, 0.0, 0.9));
    o.use_phone(1);
    assert!(o.daniel.brain.mood == Mood::Patrol);
}

#[test]
fn phone_with_the_four_saved_it_always_calls_him_away_from_the_exit_and_opens_the_gap() {
    let mut o = helped_office(&[Who::Expenses, Who::Meeting, Who::Contract]);
    for phone in PHONES {
        o.player.at = phone.point(v3(0.0, 0.0, 0.9));
        assert!(o.distraction_point().distance(EXIT_AT) > 20.0);
    }
    // The noise of the meeting that ended had already called him away.
    o.daniel.brain.enter(Mood::Patrol);
    o.opening_left = 0.0;
    o.director.enter(Phase::Build);
    stay(&mut o, 0.05);
    assert!(o.is_exit_guarded());
    call(&mut o, 1);
    stay(&mut o, 0.05);
    assert!(!o.is_exit_guarded());
}

#[test]
fn phone_useless_in_a_chase_and_not_spent() {
    let mut o = helped_office(&[Who::Meeting]);
    o.daniel.brain.start_chase(Reason::Sight);
    o.use_phone(1);
    assert!(
        o.colleagues.roster.help(Who::Meeting) == Help::Ready
            && o.daniel.brain.mood == Mood::Chase
            && notices(&o).contains("não adianta")
    );
}

/// The player runs through the door with him behind.
pub fn cross(o: &mut Office, i: usize, chasing: bool) {
    o.set_door(i, true);
    let spot = o.doors[i].spot;
    let place = placed_yaw(spot.at, spot.yaw);
    put(o, place.transform_point3(v3(0.0, 0.0, 1.0)));
    o.daniel.at = place.transform_point3(v3(0.0, 0.0, 4.0));
    stay(o, 0.05);
    if chasing {
        o.daniel.brain.start_chase(Reason::Sight)
    }
    let mut bot = Bot::default();
    let goal = place.transform_point3(v3(0.0, 0.0, -2.2));
    for _ in 0..240 {
        if Bot::is_at(o, goal) {
            return;
        }
        o.tick(STEP, bot.walk_to(o, goal, true, STEP))
    }
}

#[test]
fn door_held_shut_between_him_and_the_player_in_each_of_the_five() {
    for i in 0..HOLDABLE_DOORS {
        let mut o = helped_office(&[Who::Contract]);
        cross(&mut o, i, true);
        assert!(o.doors[i].is_held() && !o.doors[i].is_open);
        let side = o.doors[i].side_of(o.player.at);
        stay(&mut o, 3.0);
        assert!(o.doors[i].is_held() && o.doors[i].side_of(o.daniel.at) != side);
    }
}

#[test]
fn door_says_so_opens_for_nobody_meanwhile_and_only_once() {
    let mut o = helped_office(&[Who::Contract]);
    cross(&mut o, 4, true);
    assert!(o.colleagues.roster.help(Who::Contract) == Help::Used && notices(&o).contains("travou a porta"));
    o.use_door(4);
    assert!(!o.doors[4].is_open && notices(&o).contains("ainda está segurando"));
    let from = o.elapsed;
    assert!(wait_for(&mut o, 12.0, |x| !x.doors[4].is_held()));
    assert!(o.elapsed - from > 6.0);
    if !o.doors[4].is_open {
        o.open_by_itself(4)
    }
    assert!(o.doors[4].is_open);
    cross(&mut o, 0, true);
    assert!(!o.doors[0].is_held());
}

#[test]
fn door_nothing_happens_without_a_chase() {
    let mut o = helped_office(&[Who::Contract]);
    cross(&mut o, 4, false);
    assert!(!o.doors[4].is_held() && o.colleagues.roster.help(Who::Contract) == Help::Ready);
}
