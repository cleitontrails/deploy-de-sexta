//! A planta de papel: achar, abrir, trocar de ala e o que o Leo anota nela.

use super::locks_tests::Regions;
use crate::prelude::*;

fn locked_night() -> Office {
    let mut o = Office::new(empty_plan(), 3);
    o.sees_in_the_dark = true;
    o.begin();
    o.without_daniel();
    o
}

fn with_plan() -> Office {
    let mut o = locked_night();
    o.pockets.take(Find::Plan);
    o
}

fn press(o: &mut Office, c: Controls) {
    o.tick(STEP, c)
}

fn rest() -> Controls {
    Controls::default()
}

fn m() -> Controls {
    Controls { plan_pressed: true, ..rest() }
}

fn z() -> Controls {
    Controls { wing_pressed: true, ..rest() }
}

fn x() -> Controls {
    Controls { here_pressed: true, ..rest() }
}

fn front_of(o: &Office, i: usize, side: f32) -> Vec3 {
    let d = o.doors[i].spot;
    let normal = turn_y(v3(0.0, 0.0, 0.8), radians(d.yaw));
    [normal, normal.scale(-1.0)].map(|n| d.at.add(n)).into_iter().find(|p| o.doors[i].side_of(*p) == side).expect("um lado")
}

/// Cada trecho impresso tem parede ou vidro sólido no meio.
#[test]
fn paper_walls_are_the_ones_of_the_world() {
    let plan = Plan::build(Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt")));
    let walls = printed_walls();
    assert!(walls.len() > WALLS.len() && walls.iter().any(|w| w.is_glass) && walls.iter().any(|w| !w.is_glass));
    for wall in &walls {
        let middle = wall.from.add(wall.to).scale(0.5).add(v3(0.0, 1.0, 0.0));
        let solid = plan.solids.iter().any(|s| {
            middle.x >= s.lo.x - 0.16
                && middle.x <= s.hi.x + 0.16
                && middle.z >= s.lo.z - 0.16
                && middle.z <= s.hi.z + 0.16
                && s.lo.y <= 1.0
                && s.hi.y >= 1.0
        });
        assert!(solid, "nada em {:?} a {:?}", wall.from, wall.to);
    }
}

#[test]
fn paper_without_the_plan_the_key_only_says_that_it_is_missing() {
    let mut o = locked_night();
    press(&mut o, m());
    assert!(!o.player.paper.is_open && notices(&o).contains("Falta um mapa"));
}

/// Chega-se a ela a pé, sem abrir tranca nenhuma, e a mira a acha.
#[test]
fn paper_the_plan_is_reached_early_and_opens_when_taken() {
    let mut o = locked_night();
    let regions = Regions::of(&o);
    let free: Vec<_> = (0..o.doors.len()).filter(|i| bolt_of(*i) == Bolt::Free).map(|i| regions.sides(&o.doors[i])).collect();
    let mut here = std::collections::BTreeSet::from([regions.at(o.player.at)]);
    for _ in 0..free.len() {
        for door in &free {
            if door.iter().any(|(_, r)| here.contains(r)) {
                here.extend(door.map(|(_, r)| r))
            }
        }
    }
    assert!(here.contains(&regions.at(PLAN_AT)));
    // Perto de onde a noite começa: uns doze metros.
    assert!(flat_distance(START_AT, PLAN_AT) < 13.0 && zone_of(PLAN_AT) == Some(Z_MAIN_CORRIDOR));
    for from in [v3(7.3, 0.0, -26.2), v3(7.4, 0.0, -27.3), v3(8.2, 0.0, -25.6)] {
        put(&mut o, from);
        let look = Bot::look_at(&o, PLAN_AT);
        press(&mut o, look);
        assert!(matches!(o.target(), Some(Target::Find(Find::Plan))), "{from:?}: {}", o.prompt());
    }
    press(&mut o, Controls { use_pressed: true, ..rest() });
    assert!(o.pockets.has(Find::Plan) && o.find_at(Find::Plan).is_none() && o.pack.count() == 0);
    assert!(o.player.paper.is_open && o.player.paper.wing == Wing::Floor && notices(&o).contains("[M]"));
}

#[test]
fn paper_opens_turns_and_closes_while_the_game_goes_on() {
    let mut o = with_plan();
    let clock = o.elapsed;
    press(&mut o, m());
    stay(&mut o, 1.0);
    assert!(o.shows_plan() && o.player.paper.raise == 1.0 && o.elapsed > clock + 0.9);
    assert!(o.player.paper.wing == Wing::South);
    let mut seen = Vec::new();
    for _ in WINGS {
        press(&mut o, z());
        seen.push(o.player.paper.wing)
    }
    assert_eq!(seen, [Wing::Floor, Wing::Canteen, Wing::North, Wing::Centre, Wing::South]);
    press(&mut o, z());
    press(&mut o, x());
    assert!(o.player.paper.wing == Wing::South);
    // Anda-se, devagar e sem correr.
    let from = o.player.at;
    for _ in 0..60 {
        press(&mut o, Controls { ahead: 1.0, run: true, ..rest() })
    }
    assert!(!o.player.running && flat_distance(from, o.player.at) > 0.4);
    assert!(o.player.velocity.length() < o.player.tuning.walk_speed * 0.6);
    press(&mut o, m());
    stay(&mut o, 1.0);
    assert!(!o.player.paper.is_in_hand());
}

#[test]
fn paper_leaves_the_hands_when_they_are_needed() {
    let mut o = with_plan();
    let open = |o: &mut Office| {
        o.player.paper = PaperMap::held(Wing::Floor);
        o.player.handset = Handset::default();
    };
    open(&mut o);
    press(&mut o, Controls { phone_pressed: true, ..rest() });
    assert!(!o.player.paper.is_open && o.player.handset.is_out);
    // E o contrário.
    stay(&mut o, 1.0);
    press(&mut o, m());
    assert!(o.player.paper.is_open && !o.player.handset.is_out);
    open(&mut o);
    press(&mut o, Controls { pack_pressed: true, ..rest() });
    assert!(!o.shows_plan());
    o.pack.is_open = false;
    open(&mut o);
    o.open_panel(Job::Mail);
    press(&mut o, rest());
    assert!(!o.player.paper.is_open && !o.shows_plan());
    o.close_panel();
    open(&mut o);
    o.start_hiding(0);
    assert!(!o.player.paper.is_open);
}

#[test]
fn paper_a_door_gets_its_cross_when_tried_and_loses_it_when_unlocked() {
    let mut o = locked_night();
    assert!(o.plan_notes().is_empty(), "{:?}", o.plan_notes());
    let at = front_of(&o, D_STORAGE, -o.doors[D_STORAGE].inside);
    put(&mut o, at);
    o.use_door(D_STORAGE);
    // Vale desde antes de achar a planta.
    assert!(!o.pockets.has(Find::Plan) && o.plan_notes().contains(&Note::Locked(D_STORAGE)));
    o.pockets.take(Find::StorageKey);
    o.use_door(D_STORAGE);
    assert!(!o.doors[D_STORAGE].locked && !o.plan_notes().contains(&Note::Locked(D_STORAGE)));
    // Uma porta comum nunca ganha marca.
    let free = (0..o.doors.len()).find(|i| bolt_of(*i) == Bolt::Free).expect("há porta comum");
    o.use_door(free);
    assert!(!o.doors[free].tried);
    // A rede solta as eletrônicas, e os X delas somem juntos.
    for i in 0..o.doors.len() {
        o.doors[i].tried = o.doors[i].locked
    }
    o.finish_job(Job::Network);
    for note in o.plan_notes() {
        assert!(!matches!(note, Note::Locked(i) if bolt_of(i) == Bolt::Electronic || !o.doors[i].locked), "{note:?}")
    }
}

#[test]
fn paper_a_job_is_noted_when_seen_and_ticked_when_done() {
    let mut o = locked_night();
    let of = |o: &Office, job: Job| {
        o.plan_notes().into_iter().find_map(|note| match note {
            Note::Job { job: of, done } if of == job => Some(done),
            _ => None,
        })
    };
    assert_eq!(of(&o, Job::Power), None);
    let zone = zone_of(Errand::Task(Job::Power).stand(&o)).expect("fica numa sala");
    o.visited[zone] = true;
    assert_eq!(of(&o, Job::Power), Some(false));
    o.finish_job(Job::Power);
    assert_eq!(of(&o, Job::Power), Some(true));
}

/// As alas cobrem o andar inteiro, e cada porta e cada painel está em alguma.
#[test]
fn paper_every_place_of_the_floor_is_on_the_page_of_its_wing() {
    let o = locked_night();
    for zone in &ZONES {
        let middle = v3(zone.area.x + zone.area.width * 0.5, 0.0, zone.area.z + zone.area.depth * 0.5);
        assert!(WINGS[1..].iter().any(|wing| wing.holds(middle)), "{}", zone.name);
        assert!(Wing::Floor.holds(middle));
    }
    for door in &o.doors {
        assert!(WINGS[1..].iter().any(|wing| wing.holds(door.spot.at)), "{:?}", door.spot.at);
    }
    for (job, wing) in [(Job::Power, Wing::of(Job::Power.stand().at)), (Job::Mail, Wing::of(Job::Mail.stand().at))] {
        assert!(wing.holds(job.stand().at), "{job:?}");
    }
}
