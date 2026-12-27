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
    mark: String,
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
            mark: text(o, "mark"),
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
        "CORREDOR" => name.starts_with("CORREDOR "),
        "ÁREA DE TRABALHO" => name.starts_with("MESAS "),
        "SALA DE VIDRO" => name.starts_with("SALA ") && name != "SALA DA TI",
        "ARMÁRIOS" | "BANHEIRO FEMININO" | "BANHEIRO MASCULINO" => name.starts_with(drawn),
        "BANHEIRO PARA DEFICIENTE" => name == "BANHEIRO ACESSÍVEL",
        "AUDITORIO" => name == "AUDITÓRIO",
        "CORREDOR PRINCIPAL" => name == drawn,
        _ => name == drawn,
    };
    for d in areas {
        let is_it = |z: &Zone| z.area == d.area && is_named(&plain(&d.name), z.name);
        assert!(ZONES.iter().any(is_it), "{} em {}, {}", d.name, d.area.x, d.area.z);
    }
}

#[test]
fn map_the_desks_the_doors_and_the_marks_are_where_they_were_drawn() {
    let all = approved();
    let p = empty_plan();
    let is_desk = |d: &&Drawn| d.kind == "mesas" && d.area.width == DESK_SPAN && d.area.depth == 1.5;
    let drawn: Vec<&Drawn> = all.iter().filter(is_desk).collect();
    let desks: usize = ISLANDS.iter().map(|i| i.desks * i.rows).sum();
    assert_eq!(drawn.len(), desks);
    for d in drawn {
        let holds = |i: &Island| {
            let column = (d.area.x - i.x) / DESK_SPAN;
            let row = (d.area.z - i.z) / 1.5;
            column >= 0.0
                && column < i.desks as f32
                && column.fract() == 0.0
                && row >= 0.0
                && row < i.rows as f32
                && row.fract() == 0.0
        };
        assert!(ISLANDS.iter().any(holds), "mesa em {}, {}", d.area.x, d.area.z);
    }
    // The doors of the stairs and of the elevator have rules of their own.
    let is_special = |d: &Drawn| {
        let at = v3(d.area.x, 0.0, d.area.z);
        flat_distance(at, EXIT_AT) < 0.1 || flat_distance(at, ELEVATOR_AT) < 0.1
    };
    let doors: Vec<&Drawn> = all.iter().filter(|d| d.what == "porta").collect();
    assert_eq!(doors.iter().filter(|d| is_special(d)).count(), 2);
    assert_eq!(doors.len() - 2, p.doors.len());
    for d in doors.into_iter().filter(|d| !is_special(d)) {
        let is_there = |s: &DoorSpot| s.at == v3(d.area.x, 0.0, d.area.z) && (s.yaw == 90.0) == d.vertical;
        assert!(p.doors.iter().any(is_there), "porta em {}, {}", d.area.x, d.area.z);
    }
    for mark in all.iter().filter(|d| d.what == "marcador") {
        let at = v3(mark.area.x, 0.0, mark.area.z);
        let near = |spot: Vec3, reach: f32| assert!(flat_distance(spot, at) <= reach, "{} em {}, {}", mark.mark, at.x, at.z);
        match mark.mark.as_str() {
            // On the chairs: the player begins in the aisle beside them.
            "inicio" => near(START_AT, 1.6),
            "saida" => near(EXIT_AT, 2.1),
            // Drawn in the middle of its block, and comes out of its face.
            "elevador" => near(ELEVATOR_AT, 2.1),
            // Drawn in the middle of the corridor, where there is no wall.
            "arma" => near(GUN_CASE.at, 1.5),
            "item" => near(POWER_BOARD.at, 1.1),
            "fogo" => near(FIRE_ORIGIN, 0.5),
            "esconderijo" => {
                assert!(p.places.iter().any(|h| flat_distance(h.at, at) <= 1.3), "esconderijo em {}, {}", at.x, at.z)
            }
            other => panic!("marcador {other}"),
        }
    }
    // The furniture drawn by name is solid.
    for d in all.iter().filter(|d| d.kind == "mesas" && !is_desk(d)) {
        let middle = v3(d.area.x + d.area.width * 0.5, 0.3, d.area.z + d.area.depth * 0.5);
        let from = v3(d.area.x - 0.4, 0.3, middle.z);
        assert!(
            !line_clear(&p.solids, from, middle.add(v3(d.area.width * 0.5, 0.0, 0.0)), ON_WORLD),
            "{} em {}, {}",
            d.name,
            d.area.x,
            d.area.z
        );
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
        // The blinds of the RH are shut: it stops a body and the eyes, as a wall.
        if d.area.x == ZONES[Z_HR].area.x && d.area.z == ZONES[Z_HR].area.z {
            assert!(through(d, ON_WORLD) <= 5);
            continue;
        }
        // Only the door is missing from the glass.
        assert!(through(d, ON_GLASS) <= 5, "{} {}", d.area.x, d.area.z);
        assert!(through(d, ON_WORLD) > 10, "{} {}", d.area.x, d.area.z);
    }
    // Each meeting room is glass to its corridor: looked through at two metres from the middle, clear of
    // the doors.
    for z in &ZONES[Z_HALL_1..Z_NORTH_WEST_CORRIDOR] {
        let a = z.area;
        let middle = v3(a.x + a.width * 0.5, 2.3, a.z + a.depth * 0.5 + 2.5);
        let toward = if a.width < 10.0 && a.x < -5.0 { -1.0 } else { 1.0 };
        let mut out = v3(toward * (a.width * 0.5 + 0.4), 0.0, 0.0);
        let mut middle = middle;
        // The first one has a solid wall to the west: its corridor is the one to the north.
        if z.name == "SALA 1" {
            middle = v3(a.x + a.width * 0.5 - 2.6, 2.3, a.z + a.depth * 0.5);
            out = v3(0.0, 0.0, -(a.depth * 0.5 + 0.4));
        }
        let (stops, passes) = if FROSTED_ROOMS.contains(&z.name) { (ON_WORLD, ON_GLASS) } else { (ON_GLASS, ON_WORLD) };
        assert!(!line_clear(&p.solids, middle, middle.add(out), stops), "{}", z.name);
        assert!(line_clear(&p.solids, middle, middle.add(out), passes), "{}", z.name);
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
    assert!(p.places.len() >= 24 && p.doors.len() == 30 && p.items.len() == 10);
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
    // There is nothing to do on the stairs nor inside the elevator.
    for (i, z) in ZONES.iter().enumerate().filter(|(i, _)| ![Z_STAIRS, Z_ELEVATOR].contains(i)) {
        assert!(spots.iter().any(|at| zone_of(*at) == Some(i)), "{} em {}, {}", z.name, z.area.x, z.area.z);
    }
}

#[test]
fn the_floor_outside_of_the_plan_only_the_stairs_and_the_elevator_are_open_to_him() {
    let grid = empty_plan().navigation();
    for cell in (0..grid.open.len()).filter(|c| grid.open[*c]) {
        let at = grid.center(cell);
        let is_in_a_doorway = flat_distance(at, EXIT_AT) < 0.7 || flat_distance(at, ELEVATOR_AT) < 0.8;
        assert!(zone_of(at).is_some() || is_in_a_doorway, "{}, {}", at.x, at.z);
    }
}

#[test]
fn the_floor_whoever_stands_on_a_patrol_point_touches_nothing() {
    let p = empty_plan();
    for point in patrol_points() {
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

/// The signs with the names of desks and sectors left the floor, and so did the labels of the equipment.
#[test]
fn map_no_sector_desk_or_equipment_is_named_on_the_scenery() {
    let written = &empty_plan().written;
    assert!(written.len() > 8);
    let labels = ["QUADRO GERAL", "REDE", "PONTO", "DISJUNTOR", "MERCADINHO", "ATENDIMENTO"];
    for text in written {
        // Line breaks are only how it fits on the wall.
        let text = text.to_uppercase().replace('\n', " ");
        for name in ZONES.iter().map(|z| z.name).chain(labels) {
            assert!(!text.split(|c: char| !c.is_alphanumeric() && c != ' ').any(|part| part.trim() == name), "{name} em {text}");
        }
    }
}

/// The fire doors are shut at the start, and with them shut no eye goes through. Which of them are locked
/// is in `locks_tests`.
#[test]
fn map_the_fire_doors_cut_the_long_corridors() {
    let o = Office::new(empty_plan(), 1);
    for (i, door) in o.doors.iter().enumerate().skip(FIRE_DOORS) {
        assert!(!door.is_open && !door.spot.is_glass, "porta {i}");
        let near = |z: f32, x: f32| door.spot.at.add(v3(x, 1.5, z));
        for x in [-1.3_f32, 0.0, 1.3] {
            assert!(!line_clear(&o.solids, near(-2.0, x), near(2.0, x), BLOCKS_SIGHT), "porta {i}");
        }
    }
    // The longest stretch of the main corridor left to the eye.
    let eye = |z: f32| v3(7.5, 1.58, z);
    let mut longest: f32 = 0.0;
    let mut from = 0.0_f32;
    for step in 1..1330 {
        let z = -0.1 * step as f32;
        if !line_clear(&o.solids, eye(z + 0.1), eye(z), BLOCKS_SIGHT) {
            from = z;
        }
        longest = longest.max(from - z);
    }
    assert!(longest < 40.0, "{longest}");
}

/// Every row of screens and of cabinets is in the approved plan, where it was built.
#[test]
fn map_the_tall_dividers_are_in_the_plan_and_hide_whoever_stands() {
    let all = approved();
    let p = empty_plan();
    for (kind, a) in dividers() {
        let name = if kind == Tall::Screen { "Biombo" } else { "Arquivo alto" };
        let near = |d: &Drawn| {
            let pairs = [(d.area.x, a.x), (d.area.z, a.z), (d.area.width, a.width), (d.area.depth, a.depth)];
            d.name == name && pairs.iter().all(|(one, other)| (one - other).abs() < 0.011)
        };
        assert!(all.iter().any(near), "{name} em {}, {} ({} x {})", a.x, a.z, a.width, a.depth);
        let middle = v3(a.x + a.width * 0.5, TALL - 0.1, a.z + a.depth * 0.5);
        let across = if a.width > a.depth { v3(0.0, 0.0, 1.0) } else { v3(1.0, 0.0, 0.0) };
        assert!(!line_clear(&p.solids, middle.sub(across), middle.add(across), BLOCKS_SIGHT));
    }
}

/// How far the eye of whoever stands in the work areas goes, at most, from each place.
#[test]
fn map_the_work_areas_do_not_let_the_eye_run() {
    let p = empty_plan();
    let grid = p.navigation();
    let mut longest = Vec::new();
    for zone in [Z_CENTRE_DESKS, Z_WEST_DESKS, Z_EAST_DESKS] {
        let a = ZONES[zone].area;
        let (mut z, mut here) = (a.z + 0.7, Vec::new());
        while z < a.z + a.depth {
            let mut x = a.x + 0.7;
            while x < a.x + a.width {
                let eye = v3(x, 1.58, z);
                if grid.open[grid.cell_of(eye)] {
                    let far = (0..32).map(|i| {
                        let way = turn_y(v3(0.0, 0.0, -1.0), i as f32 * TAU / 32.0);
                        let reach = |metres: &f32| line_clear(&p.solids, eye, eye.add(way.scale(*metres)), BLOCKS_SIGHT);
                        (1..=80).map(|m| m as f32).take_while(reach).count() as f32
                    });
                    let all: Vec<f32> = far.collect();
                    here.push((all.iter().copied().fold(0.0_f32, f32::max), all.iter().sum::<f32>() / all.len() as f32));
                }
                x += 1.3;
            }
            z += 1.3;
        }
        longest.extend(here);
    }
    let count = longest.len() as f32;
    let beyond = longest.iter().filter(|(far, _)| *far > 20.0).count() as f32 / count;
    let mean_far = longest.iter().map(|x| x.0).sum::<f32>() / count;
    let mean = longest.iter().map(|x| x.1).sum::<f32>() / count;
    eprintln!("vista nas mesas: média {mean:.1} m, mais longa em média {mean_far:.1} m, além de 20 m em {:.0}%", beyond * 100.0);
    assert!(mean < 11.5, "{mean}");
}

/// The rooms behind frosted glass, in turns, so that from a corridor no whole row of rooms shows.
const FROSTED_ROOMS: [&str; 6] = ["SALA 2", "SALA 3", "SALA 6", "SALA 7", "SALA 10", "SALA GRANDE 2"];

#[test]
fn map_no_eye_gets_into_a_frosted_room_and_the_others_still_show() {
    let p = empty_plan();
    for (i, z) in ZONES.iter().enumerate().skip(Z_HALL_1).take(13) {
        let a = z.area;
        let middle = v3(a.x + a.width * 0.5, 1.58, a.z + a.depth * 0.5);
        // From just outside of each side, between the posts and clear of the doors.
        let mut shows = 0;
        for (side, half) in [(Vec3::X, a.width * 0.5), (Vec3::Z, a.depth * 0.5)] {
            for way in [1.0_f32, -1.0] {
                let along = if side == Vec3::X { Vec3::Z } else { Vec3::X };
                let from = middle.add(side.scale(way * (half + 0.4))).add(along.scale(2.6));
                let to = middle.add(side.scale(way * (half - 0.6))).add(along.scale(2.6));
                shows += usize::from(line_clear(&p.solids, from, to, BLOCKS_SIGHT));
            }
        }
        let frosted = FROSTED_ROOMS.contains(&z.name);
        assert!(shows > 0 || frosted, "{}", z.name);
        assert!(shows == 0 || !frosted, "{}", z.name);
        assert!(has_glass(i) != frosted, "{}", z.name);
    }
}

/// Across each point of the corridors with something left in it, one still gets through, and there is a
/// place to hide near.
#[test]
fn map_the_chokes_narrow_the_corridor_without_closing_it() {
    let all = approved();
    let p = empty_plan();
    let grid = p.navigation();
    for (kind, a) in CHOKES {
        let name = match kind {
            Choke::Cart => "Carrinho",
            Choke::Cartons => "Caixas",
            Choke::Desk => "Mesa tombada",
        };
        let drawn = |d: &Drawn| d.name == name && (d.area.x - a.x).abs() < 0.01 && (d.area.z - a.z).abs() < 0.01;
        assert!(all.iter().any(drawn), "{name} em {}, {}", a.x, a.z);
        let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
        let corridor = &ZONES[zone_of(middle).unwrap()];
        assert!(corridor.name.starts_with("CORREDOR"), "{}", corridor.name);
        // Beside it, between it and the other wall, two metres before and two after.
        let c = corridor.area;
        let (from, to) = if a.width > a.depth {
            let free = if a.x > c.x + 0.5 { (c.x + a.x) * 0.5 } else { (a.x + a.width + c.x + c.width) * 0.5 };
            (v3(free, 0.0, a.z - 1.0), v3(free, 0.0, a.z + a.depth + 1.0))
        } else {
            let free = (a.z + a.depth + c.z + c.depth) * 0.5;
            (v3(a.x - 1.0, 0.0, free), v3(a.x + a.width + 1.0, 0.0, free))
        };
        let way = grid.path(from, to);
        let length: f32 = way.windows(2).map(|w| flat_distance(w[0], w[1])).sum();
        assert!(!way.is_empty() && flat_distance(way[0], to) < 0.3 && length < flat_distance(from, to) + 2.0, "{name} {way:?}");
        assert!(p.places.iter().any(|h| flat_distance(h.entrance, middle) < 25.0), "{name} sem esconderijo");
    }
}

/// Games, counters and tables: from one to the next there are two ways, and no corner of the canteen is
/// left with only one.
#[test]
fn map_the_canteen_has_two_ways_through_each_division() {
    let all = approved();
    let p = empty_plan();
    let grid = p.navigation();
    for (x, shelves) in DIVISIONS {
        for (north, south) in shelves {
            let drawn = |d: &Drawn| d.name == "Estante alta" && (d.area.x - x).abs() < 0.01 && (d.area.z - north).abs() < 0.01;
            assert!(all.iter().any(drawn), "estante em {x}, {north}");
            assert!(south - north >= 2.0);
        }
        // The stretches of the line of the division where one can walk.
        let (mut ways, mut wide, mut z) = (0, 0.0_f32, -153.0_f32);
        while z < -133.0 {
            if grid.open[grid.cell_of(v3(x + SHELF_THICK * 0.5, 0.0, z))] {
                wide += 0.2;
            } else {
                ways += usize::from(wide > 1.0);
                wide = 0.0;
            }
            z += 0.2;
        }
        assert_eq!(ways + usize::from(wide > 1.0), 2, "divisória em {x}");
    }
}

/// Everything written on the scenery: the company's name and what the screens show. A new sign or poster
/// has to be asked for, and then listed here. The exit signs are pictures, not writing.
#[test]
fn map_nothing_is_written_on_the_scenery_but_the_logo_and_the_screens() {
    let n = names();
    let (deploy, projects, meetings, access) = (&n.deploy_system, &n.projects, &n.meetings, &n.access);
    let mut allowed = vec![
        n.company_long.clone(),
        format!("{deploy} 500"),
        format!("{projects}\nMarco 1: atrasado\nMarco 2: atrasado\nMarco 3: sexta"),
        format!("{projects}\nATRASADO\nsem dono"),
        "rolling".to_string(),
        format!("{deploy}\nERRO 500"),
        format!("{projects}\n1 pendência"),
        format!("{projects}\natrasado"),
        format!("{meetings}\n9 não lidas"),
        format!("{projects}\nvencido"),
        format!("{access}\n47 alertas"),
        "Contrato\nminuta 38".to_string(),
    ];
    // E o número de cada sala de vidro junto à porta, que as pistas dos papéis citam.
    allowed.extend((1..=13).map(|n| n.to_string()));
    // An empty one is a screen of code.
    let mut written: Vec<String> = empty_plan().written.iter().filter(|t| !t.is_empty()).cloned().collect();
    allowed.sort();
    written.sort();
    assert_eq!(written, allowed);
}

/// A frame lower than the door left a hole between it and the wall above, and crossed the leaf.
#[test]
fn every_door_frame_goes_around_the_door_and_up_to_the_wall_above_it() {
    let plan = empty_plan();
    let frames: Vec<_> = plan.models.iter().filter(|m| m.name.starts_with("batente")).collect();
    assert_eq!(frames.len(), 4, "wood, glass, exit and elevator");
    for model in frames {
        let mesh = model.mesh(FINE);
        let top = mesh.vertices.iter().map(|v| v.at.y).fold(0.0_f32, f32::max);
        assert!(top >= DOOR_HEIGHT + 0.05, "{} stops at {top}", model.name);
        // In the middle of the opening there is nothing below the top of the door.
        let crossing = mesh.vertices.iter().filter(|v| v.at.x.abs() < 0.5).map(|v| v.at.y).fold(f32::MAX, f32::min);
        assert!(crossing >= DOOR_HEIGHT - 0.01, "{} crosses the leaf at {crossing}", model.name);
    }
}

#[test]
fn map_each_glass_room_has_a_small_plate_beside_its_door_at_eye_height_outside() {
    let plates = room_plates(&empty_plan().doors);
    let mut numbered: Vec<usize> = plates.iter().map(|p| zone_number(p.zone)).collect();
    numbered.sort();
    numbered.dedup();
    assert_eq!(numbered, (1..=13).collect::<Vec<_>>());
    assert!(PLATE_SIZE.0 <= 0.16 && PLATE_SIZE.1 <= 0.11, "uma plaquinha, não um letreiro");
    for plate in plates {
        assert!((1.45..=1.7).contains(&plate.at.y), "à altura dos olhos: {}", plate.at.y);
        assert_ne!(zone_of(plate.at), Some(plate.zone), "do lado de fora");
        let beside = flat_distance(plate.at, plate.door);
        assert!(beside > DOOR_WIDTH * 0.5 && beside < DOOR_WIDTH * 0.5 + 0.35, "ao lado do batente: {beside}");
    }
    assert_eq!(PLATE_INK.energy, 0.0, "não brilha: só se lê com luz");
}
