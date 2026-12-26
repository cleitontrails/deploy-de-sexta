//! As quatro sabotagens: cada uma com o seu efeito e só ele, o estojo e o ponto de controle.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// O que as sabotagens podem mudar no Daniel e no andar.
#[derive(PartialEq, Debug)]
struct Him {
    dark: bool,
    chooses_region: bool,
    relief: f32,
    speed: f32,
}

fn him(o: &Office) -> Him {
    Him {
        dark: o.is_dark_at(o.player.at),
        chooses_region: o.his_region() == o.director.region_of(o.player.at),
        relief: o.director.tuning.relief_seconds,
        speed: o.daniel.tuning.chase_speed,
    }
}

#[test]
fn sabotagem_each_one_has_its_effect_and_only_it() {
    let calm = him(&quiet_office(3));
    for job in JOBS {
        let mut o = quiet_office(3);
        o.finish_job(job);
        let now = him(&o);
        assert_eq!(now.dark, job == Job::Power, "{job:?}");
        assert_eq!(now.chooses_region, job != Job::Network, "{job:?}");
        assert_eq!(now.relief > calm.relief, job == Job::Mail, "{job:?}");
        assert_eq!(now.speed < calm.speed, job == Job::Screen, "{job:?}");
        // A fúria é de qualquer uma delas.
        assert!(o.daniel.tuning.inspect_chance > ManagerTuning::default().inspect_chance);
        assert_eq!(o.daniel.anger, 1);
    }
}

#[test]
fn sabotagem_the_case_opens_with_the_main_board_and_two_more_and_not_before() {
    for left_out in JOBS {
        let mut o = quiet_office(3);
        for job in JOBS.into_iter().filter(|job| *job != left_out) {
            assert!(!o.is_gun_offered(), "arma com {} feitas", o.sabotage.count());
            o.finish_job(job);
        }
        assert!(o.is_gun_offered() == (left_out != Job::Power), "sem {left_out:?}");
        o.finish_job(left_out);
        assert!(o.is_gun_offered() && o.sabotage.count() == 4);
    }
}

#[test]
fn sabotagem_a_task_keeps_its_progress_and_makes_noise_when_done() {
    let mut o = new_office(6);
    o.summon(v3(7.4, 0.0, -72.0), 0.0);
    o.hold_job(Job::Mail, SABOTAGE.seconds(Job::Mail) * 0.5);
    let half = o.sabotage.progress(Job::Mail);
    assert!(half > 0.45 && half < 0.55 && !o.sabotage.is_done(Job::Mail));
    stay(&mut o, 1.0);
    assert!(o.sabotage.progress(Job::Mail) == half);
    o.daniel.noise = None;
    o.hold_job(Job::Mail, 999.0);
    assert!(o.sabotage.is_done(Job::Mail) && o.daniel.noise == Some(Job::Mail.stand().at));
}

#[test]
fn sabotagem_the_tasks_are_done_on_foot_with_the_key_held() {
    for job in [Job::Power, Job::Network, Job::Mail] {
        let mut o = quiet_office(3);
        assert!(do_it(&mut o, Errand::Task(job), 120.0), "{job:?}");
    }
}

#[test]
fn sabotagem_in_third_person_one_press_starts_and_another_lets_go() {
    let mut o = quiet_office(3);
    o.assisted = true;
    let at = Errand::Task(Job::Mail).stand(&o);
    put(&mut o, at);
    let press = Controls { use_pressed: true, ..Default::default() };
    o.tick(STEP, press);
    stay(&mut o, 1.0);
    let done = o.sabotage.progress(Job::Mail);
    assert!(done > 0.0 && o.working.is_some());
    o.tick(STEP, press);
    stay(&mut o, 1.0);
    assert!(o.working.is_none() && o.sabotage.progress(Job::Mail) == done);
}

#[test]
fn sabotagem_before_the_first_one_there_is_nothing_to_go_back_to() {
    let mut o = quiet_office(3);
    o.hold_job(Job::Power, 1.0);
    assert!(o.sabotage.checkpoint.is_none());
}

#[test]
fn sabotagem_being_caught_goes_back_to_the_last_one_with_him_far() {
    let mut s = playing_session();
    s.with_daniel = true;
    s.start_attempt();
    s.office.player.at = v3(7.4, 0.0, -36.0);
    s.office.finish_job(Job::Screen);
    s.office.finish_job(Job::Power);
    s.office.player.at = v3(7.4, 0.0, -20.0);
    s.office.hold_job(Job::Mail, 1.0);
    s.try_again();
    let o = &s.office;
    assert!(s.screen == Screen::Playing && o.running);
    assert!(o.sabotage.count() == 2 && o.sabotage.progress(Job::Mail) == 0.0);
    assert!(o.player.at == v3(7.4, 0.0, -36.0) && o.daniel.anger == 2);
    assert!(o.daniel.active && o.daniel.at.distance(o.player.at) > 30.0);
    assert!(o.daniel.tuning.chase_speed < ManagerTuning::default().chase_speed);
}

#[test]
fn sabotagem_without_any_done_a_capture_starts_the_match_over() {
    let mut s = playing_session();
    let seed = s.seed;
    s.try_again();
    assert!(s.seed == seed + 1 && s.office.sabotage.count() == 0);
}

#[test]
fn sabotagem_caught_in_the_shooting_goes_back_to_the_opening_of_the_case() {
    let mut s = playing_session();
    for job in [Job::Power, Job::Network, Job::Mail] {
        s.office.finish_job(job);
    }
    let front = Errand::Gun.stand(&s.office);
    s.office.player.at = front;
    s.office.take_gun();
    s.try_again();
    assert!(s.office.is_gun_offered() && !s.office.showdown.is_on() && s.office.player.at == front);
}
