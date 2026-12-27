//! The closed floor together with what Daniel and the saved game came to do.

use crate::prelude::*;

#[test]
fn closed_a_fire_door_found_open_is_checked_once_and_shut_and_his_round_goes_on() {
    for door in FIRE_DOORS..DOORS.len() {
        for side in [-1.0, 1.0] {
            let mut o = quiet_office(3);
            o.finish_job(Job::Mail);
            let spot = o.doors[door].spot;
            let him = spot.at.add(turn_y(v3(0.0, 0.0, side * 2.5), radians(spot.yaw)));
            o.summon(him, yaw_of(spot.at.sub(him)));
            o.daniel.brain.wait = 999.0;
            stay(&mut o, 0.3);
            o.set_door(door, true);
            stay(&mut o, 0.3);
            assert!(o.chore.is_some(), "não foi conferir a porta {door} pelo lado {side}");
            assert!(wait_for(&mut o, 40.0, |o| o.chore.is_none()), "preso na porta {door} pelo lado {side}");
            assert!(!o.doors[door].is_open, "não fechou a porta {door} pelo lado {side}");
            assert!(o.daniel.brain.mood == Mood::Patrol);
        }
    }
}

#[test]
fn closed_the_first_fire_door_and_the_storage_door_do_not_cross_when_open() {
    let mut o = quiet_office(3);
    let storage = HAVEN_DOORS[0];
    let fire = FIRE_DOORS;
    assert!(o.doors[fire].spot.at.z == -30.5);
    o.set_door(storage, true);
    o.set_door(fire, true);
    let along = |o: &Office, door: usize| -> Vec<Vec3> {
        (0..=24).map(|i| o.doors[door].leaf().transform_point3(v3(i as f32 * 0.05, 0.0, 0.0))).collect()
    };
    let nearest = along(&o, storage)
        .iter()
        .flat_map(|a| along(&o, fire).into_iter().map(move |b| flat_distance(*a, b)))
        .fold(f32::MAX, f32::min);
    assert!(nearest > 0.3, "{nearest}");
    // With either one shut or open, one walks to both sides of the fire door and up to the storage one.
    for (storage_open, fire_open) in [(false, false), (false, true), (true, false), (true, true)] {
        o.set_door(storage, storage_open);
        o.set_door(fire, fire_open);
        let south = v3(7.5, 0.0, -29.4);
        let north = v3(7.5, 0.0, -31.6);
        for at in [south, north, v3(8.4, 0.0, -29.0)] {
            assert!(o.grid.open[o.grid.cell_of(at)], "{}, {}", at.x, at.z);
        }
        assert!(o.grid.reached(south)[o.grid.cell_of(north)]);
    }
}

#[test]
fn closed_the_fire_doors_are_kept_in_a_saved_game() {
    let mut o = quiet_office(3);
    for door in FIRE_DOORS..DOORS.len() {
        o.set_door(door, door % 2 == 0);
    }
    let text = o.snapshot().format();
    let back = Office::restore(empty_plan(), &Snapshot::parse(&text).expect("a saved game"), true);
    for door in FIRE_DOORS..DOORS.len() {
        assert!(back.doors[door].is_open == (door % 2 == 0), "porta {door}");
    }
}

/// Behind a screen or a row of cabinets he does not see, near it or far from it.
#[test]
fn closed_the_tall_dividers_hide_from_his_eyes() {
    let (mut tried, mut hidden) = (0, 0);
    for (_, a) in dividers() {
        let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
        let across = if a.width > a.depth { v3(0.0, 0.0, 1.0) } else { v3(1.0, 0.0, 0.0) };
        let thick = a.width.min(a.depth) * 0.5;
        for side in [-1.0, 1.0] {
            for (near, far) in [(0.6, 2.0), (2.0, 2.0), (0.6, 4.0)] {
                let mut o = quiet_office(3);
                let player = middle.add(across.scale(side * (thick + near)));
                let him = middle.sub(across.scale(side * (thick + far)));
                if !o.grid.open[o.grid.cell_of(player)] || !o.grid.open[o.grid.cell_of(him)] {
                    continue;
                }
                put(&mut o, player);
                o.summon(him, yaw_of(player.sub(him)));
                o.daniel.brain.wait = 999.0;
                stay(&mut o, 0.2);
                tried += 1;
                hidden += usize::from(!o.daniel.sees_player);
            }
        }
    }
    eprintln!("atrás de biombo ou arquivo: escondido em {hidden} de {tried}");
    assert!(tried > 100 && hidden == tried, "{hidden} de {tried}");
}

/// Nothing of what closed the floor stands on a clue, on a panel, or where one stands to use them.
#[test]
fn closed_no_clue_and_no_panel_has_anything_built_over_it() {
    let mut mine: Vec<Area> = dividers().into_iter().map(|(_, a)| a).collect();
    mine.extend(CHOKES.map(|(_, a)| a));
    for (x, shelves) in DIVISIONS {
        mine.extend(shelves.map(|(north, south)| Area { x, z: north, width: SHELF_THICK, depth: south - north }));
    }
    // The fire doors, with what the leaf sweeps.
    mine.extend(DOORS.iter().skip(FIRE_DOORS).map(|d| Area { x: d.0 - 0.7, z: d.1 - 1.3, width: 1.4, depth: 2.6 }));
    let mut places: Vec<(String, Vec3)> = JOBS.iter().map(|j| (format!("painel {j:?}"), j.stand().at)).collect();
    for clue in CLUES {
        for room in 0..ROOMS_FOR_PIECES as u8 {
            places.push((format!("papel {clue:?} na sala {room}"), clue_place(clue, [room; 3]).at));
        }
    }
    let grid = empty_plan().navigation();
    for (name, at) in places {
        for a in &mine {
            // O primeiro papel da noite está pregado, de propósito, na divisória em frente do começo.
            if name.starts_with("papel MailStart") && a.holds(v3(at.x, 0.0, -28.0)) {
                continue;
            }
            let near = v3(at.x.clamp(a.x, a.x + a.width), 0.0, at.z.clamp(a.z, a.z + a.depth));
            assert!(flat_distance(at, near) > 0.4, "{name}: coisa em {}, {}", a.x, a.z);
        }
        let way = grid.nearest_point(at);
        assert!(flat_distance(way, at) < 1.6 && grid.reached(MANAGER_ENTRY)[grid.cell_of(way)], "{name}");
    }
}
