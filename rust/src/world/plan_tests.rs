use crate::prelude::*;

/// The floor without its letters, built once for all the tests.
pub fn empty_plan() -> &'static Plan {
    static PLAN: std::sync::OnceLock<Plan> = std::sync::OnceLock::new();
    PLAN.get_or_init(|| Plan::build(Font { glyphs: Vec::new() }))
}

/// One thing of the approved plan; `y` there is `z` here.
struct Drawn {
    what: String,
    kind: String,
    name: String,
    area: Area,
    vertical: bool,
}

/// Enough of JSON for a list of flat objects.
fn approved() -> Vec<Drawn> {
    let file = include_str!("../../docs/mapa-aprovado.json");
    let text = |object: &str, key: &str| {
        let Some((_, rest)) = object.split_once(&format!("\"{key}\":")) else {
            return String::new();
        };
        match rest.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next().unwrap().to_string(),
            None => rest.split([',', '}']).next().unwrap().to_string(),
        }
    };
    let number = |object: &str, key: &str| text(object, key).parse().unwrap_or(0.0);
    file.split('{')
        .skip(1)
        .map(|o| Drawn {
            what: text(o, "t"),
            kind: text(o, "kind"),
            name: text(o, "name"),
            area: Area { x: number(o, "x"), z: number(o, "y"), width: number(o, "w"), depth: number(o, "h") },
            vertical: text(o, "v") == "true",
        })
        .collect()
}

#[test]
fn map_every_area_of_the_approved_plan_is_a_zone_of_the_floor_and_there_is_no_other() {
    let areas: Vec<Drawn> =
        approved().into_iter().filter(|d| ["sala", "corredor", "aberto"].contains(&d.kind.as_str())).collect();
    assert_eq!(areas.len(), ZONES.len());
    let plain = |name: &str| name.to_uppercase().replace("JURIDICO", "JURÍDICO").replace("DEPOSITO", "DEPÓSITO");
    // Where the plan repeats a name, the floor has one of its own for each.
    let is_named = |drawn: &str, name: &str| match drawn {
        "CORREDOR" => name.starts_with("CORREDOR D"),
        "ÁREA DE TRABALHO" => name.starts_with("MESAS "),
        "SALA DE VIDRO" => name.starts_with("SALA ") || ["TREINAMENTO", "REUNIÃO GRANDE"].contains(&name),
        _ => name == drawn,
    };
    for d in areas {
        let is_it = |z: &Zone| z.area == d.area && is_named(&plain(&d.name), z.name);
        assert!(ZONES.iter().any(is_it), "{} em {}, {}", d.name, d.area.x, d.area.z);
    }
}

/// The fire, the map and the mission tell places by their names.
#[test]
fn map_no_two_zones_have_the_same_name_and_those_of_the_mission_are_there() {
    let names: Vec<String> = (0..ZONES.len()).map(place_name).collect();
    for (i, name) in names.iter().enumerate() {
        assert!(!names[..i].contains(name), "{name}");
    }
    let o = quiet_office(3);
    for (who, name) in [(Who::Contract, "Sala 6"), (Who::Meeting, "Reunião Grande")] {
        assert!(o.status(who).to_lowercase().contains(&name.to_lowercase()) && names.iter().any(|n| n == name));
    }
    // The signs over the doors are those of the rooms behind them.
    assert!(where_is(v3(5.0, 0.0, -72.5)) == "Sala 6" && where_is(v3(-18.0, 0.0, -74.5)) == "Reunião Grande");
    assert!(where_is(v3(-18.0, 0.0, -88.5)) == "Treinamento");
    assert!(where_is(MANAGER_ENTRY) == "Elevador" && where_is(STAIRS_AT) == "Escada");
    assert!(where_is(v3(16.1, 0.0, ELEVATOR_AT.z)) == "Elevador" && where_is(v3(-15.1, 0.0, EXIT_AT.z)) == "Escada");
}

#[test]
fn map_the_desks_the_doors_and_the_marks_are_where_they_were_drawn() {
    let all = approved();
    let p = empty_plan();
    let banks: Vec<&Drawn> = all.iter().filter(|d| d.name == "Mesas").collect();
    assert_eq!(banks.len(), BANKS.len());
    assert!(banks.iter().all(|d| BANKS.contains(&(d.area.x, d.area.z)) && d.area.width == BANK_LENGTH));
    let doors: Vec<&Drawn> = all.iter().filter(|d| d.what == "porta").collect();
    assert_eq!(doors.len(), p.doors.len());
    for d in doors {
        let is_there = |s: &DoorSpot| s.at == v3(d.area.x, 0.0, d.area.z) && (s.yaw == 90.0) == d.vertical;
        assert!(p.doors.iter().any(is_there), "porta em {}, {}", d.area.x, d.area.z);
    }
    let marks: Vec<Vec3> = all.iter().filter(|d| d.what == "marcador").map(|d| v3(d.area.x, 0.0, d.area.z)).collect();
    let near = |at: Vec3, reach: f32| marks.iter().any(|m| flat_distance(*m, at) <= reach);
    // The elevator is drawn in the middle of its hall, and comes out of its wall.
    assert!(marks.len() == 3 && near(START_AT, 0.0) && near(EXIT_AT, 0.2) && near(v3(12.5, 0.0, ELEVATOR_AT.z), 0.0));
    // The big tables and the counter are solid all along.
    for d in all.iter().filter(|d| d.kind == "mesas" && d.name != "Mesas") {
        let middle = v3(d.area.x + d.area.width * 0.5, 0.6, d.area.z + d.area.depth * 0.5);
        let from = v3(d.area.x - 0.4, 0.6, middle.z);
        assert!(!line_clear(&p.solids, from, middle.add(v3(d.area.width, 0.0, 0.0)), ON_WORLD), "{}", d.name);
    }
}

/// Glass stops a body and lets the eyes through; the other walls stop both.
#[test]
fn map_what_was_drawn_as_glass_is_glass_and_the_closed_rooms_are_walled() {
    let p = empty_plan();
    // How many of the places along a wall let a line go through it.
    let through = |d: &Drawn, mask: u32| {
        let a = d.area;
        let long = a.width > a.depth;
        let is_clear = |along: f32| {
            let (from, to) = if long {
                (v3(a.x + along, 1.0, a.z - 0.4), v3(a.x + along, 1.0, a.z + 0.7))
            } else {
                (v3(a.x - 0.4, 1.0, a.z + along), v3(a.x + 0.7, 1.0, a.z + along))
            };
            line_clear(&p.solids, from, to, mask)
        };
        (1..(a.width.max(a.depth) / 0.25) as usize).filter(|i| is_clear(0.25 * *i as f32)).count()
    };
    let all = approved();
    for d in all.iter().filter(|d| d.kind == "vidro") {
        // Only the door is missing from the glass.
        assert!(through(d, ON_GLASS) <= 5, "{} {}", d.area.x, d.area.z);
        assert!(through(d, ON_WORLD) > 10, "{} {}", d.area.x, d.area.z);
    }
    for z in &ZONES[17..] {
        let a = z.area;
        let middle = v3(a.x + a.width * 0.5, 2.3, a.z + a.depth * 0.5);
        let out = v3(0.0, 0.0, a.depth * 0.5 + 0.4);
        assert!(!line_clear(&p.solids, middle, middle.add(out), ON_GLASS));
        assert!(line_clear(&p.solids, middle, middle.add(out), ON_WORLD));
    }
}

#[test]
fn the_floor_every_patrol_point_and_every_hiding_place_can_be_reached_from_the_elevator() {
    let p = empty_plan();
    let grid = p.navigation();
    let is_reached = |at: Vec3| {
        let way = grid.path(MANAGER_ENTRY, at);
        !way.is_empty() && flat_distance(way[0], at) < 0.6
    };
    for point in patrol_points() {
        assert!(is_reached(point), "ronda em {}, {}", point.x, point.z);
    }
    for place in &p.places {
        assert!(is_reached(place.entrance), "esconderijo em {}, {}", place.at.x, place.at.z);
    }
    assert!(is_reached(START_AT) && is_reached(STAIRS_AT));
    assert!(p.places.len() == 30 && p.doors.len() == 18 && p.items.len() == 7);
}

/// With the doors of the approved plan and the gaps between open areas.
#[test]
fn the_floor_there_is_a_way_from_the_start_into_every_zone() {
    let grid = empty_plan().navigation();
    for z in &ZONES {
        let middle = v3(z.area.x + z.area.width * 0.5, 0.0, z.area.z + z.area.depth * 0.5);
        let mut cells = (0..grid.open.len()).filter(|c| grid.open[*c] && z.area.holds(grid.center(*c)));
        let inside = cells
            .by_ref()
            .min_by(|a, b| flat_distance(grid.center(*a), middle).total_cmp(&flat_distance(grid.center(*b), middle)));
        let inside = grid.center(inside.unwrap());
        let way = grid.path(START_AT, inside);
        assert!(flat_distance(way[0], inside) < 0.3, "{} em {}, {}", z.name, z.area.x, z.area.z);
    }
}

/// What there is to do, to take and to hide in is spread over the floor.
#[test]
fn the_floor_every_zone_has_something_to_use() {
    let p = empty_plan();
    let mut spots: Vec<Vec3> = p.places.iter().map(|x| x.entrance).collect();
    spots.extend(p.items.iter().map(|x| x.at));
    spots.extend(p.loose.iter().map(|x| x.at));
    spots.extend(SECTORS.iter().map(|x| x.breaker.at));
    spots.extend(PHONES.iter().map(|x| x.point(v3(0.0, 0.0, 0.5))));
    spots.extend(EVERYBODY.map(|who| coworker_stand(who).at));
    for (i, z) in ZONES.iter().enumerate() {
        assert!(spots.iter().any(|at| zone_of(*at) == Some(i)), "{} em {}, {}", z.name, z.area.x, z.area.z);
    }
}

#[test]
fn the_floor_outside_of_the_plan_only_the_stairs_and_the_elevator_are_open_to_him() {
    let grid = empty_plan().navigation();
    for cell in (0..grid.open.len()).filter(|c| grid.open[*c]) {
        let at = grid.center(cell);
        let is_in_a_doorway = flat_distance(at, EXIT_AT) < 0.7 || flat_distance(at, ELEVATOR_AT) < 0.8;
        assert!(zone_of(at).is_some() || STAIRS.holds(at) || CABIN.holds(at) || is_in_a_doorway, "{}, {}", at.x, at.z);
    }
}

#[test]
fn the_floor_whoever_stands_on_a_patrol_point_touches_nothing() {
    let p = empty_plan();
    for point in patrol_points().into_iter().chain(SPEAKERS) {
        let pushed = flat_distance(slide(&p.solids, point, Vec3::ZERO, 0.28, 1.8, BLOCKS_WALKER), point);
        assert!(pushed < 0.001, "{}, {}", point.x, point.z);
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
