//! What the renderer is told to draw besides the floor itself.

use crate::prelude::*;

pub fn board_texts(o: &Office) -> String {
    let mut all = String::new();
    for b in o.boards() {
        all = format!("{all}{}|", b.text);
    }
    all
}

/// Everything that is there, wherever the camera is.
pub fn scene_of(o: &Office) -> Scene {
    let mut all = Scene::default();
    o.set_scene(&mut all);
    all
}

pub fn shows(o: &Office, mesh: usize) -> bool {
    scene_of(o).clusters().any(|(_, props)| props.iter().any(|p| p.mesh == mesh))
}

fn count_lights(o: &Office) -> usize {
    let mut all = Vec::new();
    o.scenery_lights(&mut all);
    all.len()
}

#[test]
fn scenery_every_prop_has_a_mesh_small_enough_for_16_bit_indices() {
    let plan = empty_plan();
    let catalogue = build_catalogue(plan, FINE);
    let balloons = plan.balloons.len();
    assert!(catalogue.len() == P_BALLOONS + balloons);
    assert!(catalogue.iter().all(|m| is_sound(m) && inside_out(m) < 0.01));
    let mut o = joined_office(3, false);
    for who in OTHERS {
        finish(&mut o, who)
    }
    stay(&mut o, 1.0);
    for (c, props) in scene_of(&o).clusters() {
        for p in props {
            assert!(p.mesh < catalogue.len());
            // Bodies, lamps and strings are where their cluster is lit.
            assert!(p.at.translation.distance(c.center) < 3.2);
        }
    }
}

#[test]
fn scenery_the_switches_turn_off_a_projector_the_screen_and_its_light() {
    let mut o = joined_office(3, false);
    assert!(shows(&o, P_BIG_SCREEN) && shows(&o, P_LENS) && board_texts(&o).contains("CAIU"));
    let before = count_lights(&o);
    o.use_switch(2);
    assert!(!shows(&o, P_BIG_SCREEN) && shows(&o, P_LENS) && !board_texts(&o).contains("CAIU"));
    o.use_switch(0);
    o.use_switch(1);
    assert!(!shows(&o, P_LENS) && !shows(&o, P_SWITCH_LAMP) && count_lights(&o) == before - 1);
}

#[test]
fn scenery_the_terminal_and_the_totem_tell_how_far_the_work_is() {
    let mut o = new_office(3);
    o.without_daniel();
    assert!(board_texts(&o).contains("ROLLBACK\npronto"));
    o.take(RECEIPT);
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    assert!(board_texts(&o).contains("VENCIDO"));
    o.login.unlocked = true;
    o.hold_terminal(4.0);
    assert!(board_texts(&o).contains("%"));
    o.finish_rollback();
    assert!(board_texts(&o).contains("concluído"));
    o.hold_totem(6.1);
    assert!(board_texts(&o).contains("2/3 termo"));
    o.hold_totem(6.1);
    o.hold_totem(6.1);
    assert!(board_texts(&o).contains("renovado"));
}

#[test]
fn scenery_phones_blink_and_doors_are_marked_only_while_the_help_is_ready() {
    let mut o = joined_office(3, false);
    assert!(!shows(&o, P_DOOR_MARK) && !shows(&o, P_PHONE_LAMP));
    finish(&mut o, Who::Contract);
    finish(&mut o, Who::Meeting);
    let mut lit: usize = 0;
    for _ in 0..240 {
        o.tick(STEP, Controls::default());
        if shows(&o, P_PHONE_LAMP) {
            lit += 1;
        }
    }
    assert!(shows(&o, P_DOOR_MARK) && lit > 100 && lit < 140);
    o.colleagues.roster.use_help(Who::Contract);
    assert!(!shows(&o, P_DOOR_MARK));
}

#[test]
fn scenery_a_log_rolls_one_line_at_a_time_and_comes_around() {
    let lines = ["a", "b", "c"];
    assert!(rolling(&lines, 2, 1.0, 0.5) == "a\nb");
    assert!(rolling(&lines, 2, 1.0, 1.5) == "b\nc");
    assert!(rolling(&lines, 2, 1.0, 2.5) == "c\na");
    assert!(rolling(&lines, 2, 1.0, 3.5) == "a\nb");
}

#[test]
fn scenery_the_picture_leaves_out_only_what_is_far_or_beside() {
    let mut o = joined_office(3, false);
    finish(&mut o, Who::Contract);
    let eye = o.eye();
    let everything = scene_of(&o);
    for (width, height) in SHAPES {
        leaves_out_only_what_does_not_show(&o, eye, &everything, Frame::of(width, height))
    }
}

fn leaves_out_only_what_does_not_show(o: &Office, eye: Vec3, everything: &Scene, frame: Frame) {
    let (across, up) = frame.lens();
    let mut kept = 0;
    let mut dropped = 0;
    for turn in 0..8 {
        let ahead = forward_of(turn as f32 * PI / 4.0);
        let view = View::of_player(eye, ahead, frame);
        let mut some = Scene::default();
        some.view = Some(view);
        o.set_scene(&mut some);
        let chosen: Vec<Vec3> = some.clusters().map(|(c, _)| c.center).collect();
        for (c, _) in everything.clusters() {
            let to = c.center.sub(eye);
            let right = v3(-ahead.z, 0.0, ahead.x);
            // The middle of it inside the picture and before the fog closes.
            let (along, aside) = (to.dot(ahead), to.dot(right).abs());
            let inside = along > 0.1 && aside / along < across && to.y.abs() / along < up && to.length() < 21.0;
            let is_there = chosen.iter().any(|at| at.distance(c.center) < 0.001);
            assert!(is_there || !inside, "{frame:?}");
            if is_there { kept += 1 } else { dropped += 1 }
        }
    }
    assert!(kept > 20 && dropped > kept / 2, "{kept} {dropped}");
}

#[test]
fn scenery_the_state_of_the_boards_changes_whenever_a_text_does() {
    let mut o = joined_office(3, false);
    let mut before = (o.board_state(), board_texts(&o));
    let mut same = 0;
    for step in 0..2400 {
        match step {
            600 => o.use_switch(2),
            1200 => o.colleagues.renewal.progress = 0.01,
            _ => {}
        }
        if step > 1300 && step < 2100 {
            o.hold_totem(STEP);
        }
        o.tick(STEP, Controls::default());
        let now = (o.board_state(), board_texts(&o));
        assert!(now.0 != before.0 || now.1 == before.1);
        same += usize::from(now.0 == before.0);
        before = now;
    }
    assert!(same > 1800);
}

#[test]
fn scenery_the_lights_of_the_tree_take_turns_and_the_first_string_begins() {
    assert!(is_first_string(0.0, TREE_SWAP) && is_first_string(TREE_SWAP * 0.9, TREE_SWAP));
    assert!(!is_first_string(TREE_SWAP * 1.1, TREE_SWAP) && is_first_string(TREE_SWAP * 2.1, TREE_SWAP));
}
