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
fn scenery_a_log_rolls_one_line_at_a_time_and_comes_around() {
    let lines = ["a", "b", "c"];
    assert!(rolling(&lines, 2, 1.0, 0.5) == "a\nb");
    assert!(rolling(&lines, 2, 1.0, 1.5) == "b\nc");
    assert!(rolling(&lines, 2, 1.0, 2.5) == "c\na");
    assert!(rolling(&lines, 2, 1.0, 3.5) == "a\nb");
}

#[test]
fn scenery_the_lights_of_the_tree_take_turns_and_the_first_string_begins() {
    assert!(is_first_string(0.0, TREE_SWAP) && is_first_string(TREE_SWAP * 0.9, TREE_SWAP));
    assert!(!is_first_string(TREE_SWAP * 1.1, TREE_SWAP) && is_first_string(TREE_SWAP * 2.1, TREE_SWAP));
}
