use crate::prelude::*;

pub fn empty_plan() -> Plan {
    Plan::build(Font { glyphs: Vec::new() })
}

#[test]
fn the_floor_every_patrol_point_and_every_hiding_place_can_be_reached_from_the_elevator() {
    let p = empty_plan();
    let grid = p.navigation();
    for point in patrol_points() {
        assert!(!grid.path(MANAGER_ENTRY, point).is_empty());
    }
    for place in &p.places {
        assert!(!grid.path(MANAGER_ENTRY, place.entrance).is_empty());
    }
    assert!(!grid.path(player_start(), v3(7.4, 0.0, -47.2)).is_empty());
    assert!(p.places.len() == 18 && p.doors.len() == 25 && p.items.len() == 7);
}

#[test]
fn the_floor_north_of_the_wall_only_the_stairs_are_open_to_him() {
    let grid = empty_plan().navigation();
    let north: Vec<Vec3> =
        (0..grid.open.len()).filter(|&c| grid.open[c]).map(|c| grid.center(c)).filter(|p| p.z < -48.4).collect();
    assert!(!north.is_empty() && north.iter().all(|p| p.x > STAIRS.x && p.x < STAIRS.x + STAIRS.width && p.z > STAIRS.z));
}

#[test]
fn the_floor_whoever_stands_on_a_patrol_point_touches_nothing() {
    let p = empty_plan();
    for point in patrol_points() {
        assert!(flat_distance(slide(&p.solids, point, Vec3::ZERO, 0.28, 1.8, BLOCKS_WALKER), point) < 0.001);
    }
}

#[test]
fn the_floor_each_chunk_fits_in_16_bit_indices() {
    let p = empty_plan();
    let mut total: usize = 0;
    for c in &p.chunks {
        assert!(c.mesh.vertex_count() < 65536);
        total += c.mesh.vertex_count();
    }
    assert!(total > 20000);
}
