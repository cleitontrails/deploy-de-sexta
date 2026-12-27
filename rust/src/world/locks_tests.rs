//! As trancas no andar: nada prende ninguém, cada porta abre com o que é dela e o Daniel as respeita.

use crate::prelude::*;

/// Uma noite como começa de verdade, com as trancas, sem o gerente.
fn locked_office(seed: usize) -> Office {
    let mut o = Office::new(empty_plan(), seed);
    o.sees_in_the_dark = true;
    o.begin();
    o.without_daniel();
    o
}

/// Diante da porta, do lado dado, e um `E`.
fn press_door(o: &mut Office, i: usize, side: f32) {
    let d = o.doors[i].spot;
    let normal = turn_y(v3(0.0, 0.0, 0.8), radians(d.yaw));
    let at = [normal, normal.scale(-1.0)].map(|n| d.at.add(n));
    let here = at.into_iter().find(|p| o.doors[i].side_of(*p) == side).expect("um lado");
    put(o, here);
    o.use_door(i)
}

#[test]
fn lock_the_night_starts_with_each_bolt_shut() {
    let o = locked_office(3);
    for (i, door) in o.doors.iter().enumerate() {
        assert_eq!(door.locked, bolt_of(i) != Bolt::Free, "porta {i}");
        assert!(!door.locked || !door.is_open, "a porta {i} começa trancada e aberta");
    }
    assert_eq!(o.pockets, Pockets::default());
}

#[test]
fn lock_the_mail_prints_a_card_that_opens_the_first_fire_door() {
    let mut o = locked_office(3);
    press_door(&mut o, D_FIRE_SOUTH, 1.0);
    assert!(o.doors[D_FIRE_SOUTH].locked && !o.doors[D_FIRE_SOUTH].is_open);
    assert!(o.find_at(Find::Card).is_none());
    o.finish_job(Job::Mail);
    assert!(o.find_at(Find::Card).is_some() && notices(&o).contains("crachá provisório"));
    o.take_find(Find::Card);
    assert!(o.find_at(Find::Card).is_none() && o.pack.count() == 0);
    press_door(&mut o, D_FIRE_SOUTH, 1.0);
    assert!(!o.doors[D_FIRE_SOUTH].locked && o.doors[D_FIRE_SOUTH].is_open);
}

#[test]
fn lock_the_network_releases_the_electronic_ones_and_nothing_else() {
    let mut o = locked_office(3);
    o.finish_job(Job::Network);
    for (i, door) in o.doors.iter().enumerate() {
        let still = !matches!(bolt_of(i), Bolt::Free | Bolt::Electronic);
        assert_eq!(door.locked, still, "porta {i}");
    }
}

#[test]
fn lock_a_bar_only_comes_off_from_its_side_and_for_good() {
    for (door, x, z) in BARS {
        let mut o = locked_office(3);
        let open_side = o.doors[door].side_of(v3(x, 0.0, z));
        press_door(&mut o, door, -open_side);
        assert!(o.doors[door].locked && !o.doors[door].is_open, "{door}");
        press_door(&mut o, door, open_side);
        assert!(!o.doors[door].locked && o.doors[door].is_open, "{door}");
    }
}

#[test]
fn lock_the_drawer_has_the_storeroom_key() {
    let mut o = locked_office(3);
    assert!(o.find_at(Find::StorageKey).is_none());
    let outside = -o.doors[D_STORAGE].inside;
    press_door(&mut o, D_STORAGE, outside);
    assert!(o.doors[D_STORAGE].locked);
    o.open_stash(ST_DRAWER);
    assert!(o.find_at(Find::StorageKey).is_some());
    o.take_find(Find::StorageKey);
    let outside = -o.doors[D_STORAGE].inside;
    press_door(&mut o, D_STORAGE, outside);
    assert!(o.doors[D_STORAGE].is_open && !o.doors[D_STORAGE].locked);
}

#[test]
fn lock_a_jammed_cabinet_asks_for_the_crowbar_in_the_hand() {
    let mut o = locked_office(3);
    assert!(!o.is_clue_out(Clue::MailEnd));
    o.open_stash(ST_HR);
    assert!(!o.stashes[ST_HR]);
    o.hold_only(Thing::Crowbar);
    o.open_stash(ST_HR);
    assert!(o.stashes[ST_HR] && o.is_clue_out(Clue::MailEnd));
    // O pé de cabra não se gasta.
    assert_eq!(o.held(), Some(Thing::Crowbar));
}

#[test]
fn lock_there_is_one_crowbar_in_the_storeroom() {
    let o = locked_office(3);
    let bars: Vec<_> = o.loose.iter().filter(|l| l.thing == Thing::Crowbar).collect();
    assert_eq!(bars.len(), 1);
    assert_eq!(zone_of(bars[0].at), Some(Z_STORAGE));
}

#[test]
fn lock_the_loose_key_goes_to_the_pocket() {
    let mut o = locked_office(3);
    let i = o.loose.iter().position(|l| l.thing == Thing::Key).unwrap();
    o.pick_up(i);
    assert!(o.pockets.has(Find::OfficeKey) && o.pack.count() == 0);
    assert!(o.loose.iter().all(|l| l.thing != Thing::Key));
}

#[test]
fn lock_the_gun_releases_everything() {
    let mut o = locked_office(3);
    o.take_gun();
    assert!(o.doors.iter().all(|d| !d.locked && !d.his_lock));
}

#[test]
fn lock_the_saved_night_keeps_pockets_drawers_and_doors() {
    let mut o = locked_office(3);
    o.open_stash(ST_DRAWER);
    o.take_find(Find::StorageKey);
    o.unlock_door(D_STORAGE);
    o.doors[D_FIRE_SOUTH].his_lock = true;
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.pockets, o.pockets);
    assert_eq!(back.stashes, o.stashes);
    for (a, b) in back.doors.iter().zip(&o.doors) {
        assert_eq!((a.locked, a.his_lock), (b.locked, b.his_lock));
    }
}

#[test]
fn lock_an_old_save_opens_the_new_locks() {
    let o = locked_office(3);
    let mut old = o.snapshot();
    old.doors_locked = Vec::new();
    let back = Office::restore(empty_plan(), &old, false);
    assert!(back.doors.iter().all(|d| !d.locked));
}

#[test]
fn lock_every_locked_door_shows_a_red_light_and_a_green_one_after() {
    let mut o = locked_office(3);
    let lamps = |o: &Office, part| o.lock_parts().iter().filter(|p| p.0 == part).count();
    let with_bolt = (0..o.doors.len()).filter(|i| bolt_of(*i) != Bolt::Free).count();
    assert_eq!((lamps(&o, LockPart::Red), lamps(&o, LockPart::Green)), (with_bolt * 2, 0));
    o.release_all();
    assert_eq!((lamps(&o, LockPart::Red), lamps(&o, LockPart::Green)), (0, with_bolt * 2));
}

// --- O Daniel

fn path_len(path: &[Vec3], from: Vec3) -> f32 {
    let mut at = from;
    path.iter().rev().map(|p| {
        let d = flat_distance(at, *p);
        at = *p;
        d
    }).sum()
}

#[test]
fn lock_he_goes_around_keys_and_bars_and_has_the_master_card() {
    let o = locked_office(3);
    let (south, north) = (v3(7.5, 0.0, -24.0), v3(7.5, 0.0, -36.0));
    let path = o.his_grid.path(south, north);
    assert!(flat_distance(path[0], north) < 0.5, "ele passa pelas portas de crachá");
    let locked = v3(-13.5, 0.0, -55.0);
    let path = o.his_grid.path(south, locked);
    assert!(path.is_empty() || flat_distance(path[0], locked) > 1.0, "a sala 1 trancada");
    // A recepção barrada: pela porta corta-fogo, mais longe.
    let (desks, desk) = (v3(-13.5, 0.0, -29.3), v3(-13.5, 0.0, -31.8));
    assert!(path_len(&o.his_grid.path(desks, desk), desks) > 20.0);
    assert!(!o.daniel.brain.planner.off_limits.iter().all(|a| !a.holds(locked)), "nem patrulha lá");
}

#[test]
fn lock_after_the_first_sabotage_he_locks_fire_doors_behind_him() {
    let mut o = locked_office(3);
    o.he_locks = true;
    o.pockets.take(Find::Card);
    o.unlock_door(D_FIRE_SOUTH);
    let pass = |o: &mut Office| {
        o.open_by_itself(D_FIRE_SOUTH);
        o.daniel.at = v3(7.5, 0.0, -39.0);
        stay(o, 6.0);
    };
    pass(&mut o);
    assert!(!o.doors[D_FIRE_SOUTH].his_lock, "antes de qualquer sabotagem");
    o.finish_job(Job::Mail);
    assert!(o.stage() >= 1);
    pass(&mut o);
    assert!(o.doors[D_FIRE_SOUTH].his_lock);
    press_door(&mut o, D_FIRE_SOUTH, 1.0);
    assert!(o.doors[D_FIRE_SOUTH].his_lock && !o.doors[D_FIRE_SOUTH].is_open);
    for _ in 0..((UNLOCK_SECONDS / STEP) as usize + 2) {
        o.hold_lock(D_FIRE_SOUTH, STEP)
    }
    assert!(!o.doors[D_FIRE_SOUTH].his_lock);
}

#[test]
fn lock_he_does_not_lock_who_has_no_card() {
    let mut o = locked_office(3);
    o.he_locks = true;
    o.finish_job(Job::Mail);
    o.open_by_itself(D_FIRE_WEST - 1);
    o.daniel.at = v3(7.5, 0.0, -39.0);
    stay(&mut o, 6.0);
    assert!(o.doors.iter().all(|d| !d.his_lock));
}

// --- Ninguém fica preso

/// As regiões em que o andar se parte com todas as portas de tranca fechadas.
pub(super) struct Regions {
    of_cell: Vec<usize>,
    grid: NavGrid,
}

impl Regions {
    pub(super) fn of(o: &Office) -> Regions {
        Regions::split(o, |i| bolt_of(i) != Bolt::Free)
    }

    /// As regiões com estas portas fechadas.
    pub(super) fn split(o: &Office, shut: impl Fn(usize) -> bool) -> Regions {
        let mut grid = o.grid.clone();
        for (i, door) in o.doors.iter().enumerate().filter(|(i, _)| shut(*i)) {
            let (w, d) = if door.spot.yaw == 90.0 { (0.2, DOOR_WIDTH) } else { (DOOR_WIDTH, 0.2) };
            let area = Area {
                x: door.spot.at.x - w * 0.5 - CLEARANCE,
                z: door.spot.at.z - d * 0.5 - CLEARANCE,
                width: w + CLEARANCE * 2.0,
                depth: d + CLEARANCE * 2.0,
            };
            let cells: Vec<usize> = grid.cells_around(door.spot.at, DOOR_WIDTH).collect();
            assert!(cells.iter().any(|c| area.holds(grid.center(*c))), "{i}");
            for cell in cells.into_iter().filter(|c| area.holds(o.grid.center(*c))) {
                grid.open[cell] = false
            }
        }
        let mut of_cell = vec![usize::MAX; grid.open.len()];
        let mut count = 0;
        for cell in 0..grid.open.len() {
            if grid.open[cell] && of_cell[cell] == usize::MAX {
                for (other, reached) in grid.reached(grid.center(cell)).into_iter().enumerate() {
                    if reached {
                        of_cell[other] = count
                    }
                }
                count += 1
            }
        }
        Regions { of_cell, grid }
    }

    pub(super) fn at(&self, p: Vec3) -> usize {
        let cell = self.grid.nearest_open(p).unwrap_or_else(|| panic!("nada aberto em {:.2} {:.2}", p.x, p.z));
        self.of_cell[cell]
    }

    /// Os dois lados de uma porta: primeiro o que abre sozinho, quando há um.
    pub(super) fn sides(&self, door: &Door) -> [(f32, usize); 2] {
        let normal = turn_y(v3(0.0, 0.0, 0.8), radians(door.spot.yaw));
        [door.spot.at.add(normal), door.spot.at.sub(normal)].map(|p| (door.side_of(p), self.at(p)))
    }
}

/// O que se pode fazer numa noite, cada coisa um bit.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Drawer,
    Take(Find),
    Crowbar,
    Cabinet,
    Read(Clue),
    Job(Job),
}

#[test]
fn lock_no_order_of_doing_things_traps_anybody_or_anything() {
    let mut rooms = std::collections::BTreeSet::new();
    let mut seed = 0;
    while rooms.len() < ROOMS_FOR_PIECES {
        seed += 1;
        let o = locked_office(seed);
        if !rooms.insert(o.puzzles.solutions.pantry) {
            continue;
        }
        every_order(&o);
    }
}

fn every_order(o: &Office) {
    let regions = Regions::of(o);
    let locked: Vec<usize> = (0..o.doors.len()).filter(|i| bolt_of(*i) != Bolt::Free).collect();
    let start = regions.at(o.player.at);
    let mut acts: Vec<Act> = vec![Act::Drawer, Act::Crowbar, Act::Cabinet];
    acts.extend(FINDS.map(Act::Take));
    acts.extend(CLUES.map(Act::Read));
    acts.extend(JOBS.map(Act::Job));
    let crowbar = o.loose.iter().find(|l| l.thing == Thing::Crowbar).unwrap().at;
    let office_key = o.loose.iter().find(|l| l.thing == Thing::Key).unwrap().at;
    // Onde se fica para fazer cada coisa.
    let spot = |act: Act| match act {
        Act::Drawer | Act::Take(Find::StorageKey) => STASHES[ST_DRAWER].stand.point(v3(0.0, 0.0, 0.8)),
        Act::Cabinet => STASHES[ST_HR].stand.point(v3(0.0, 0.0, 0.8)),
        Act::Take(Find::Card) => Job::Mail.stand().point(v3(0.0, 0.0, 0.7)),
        Act::Take(Find::PantryKey) => pantry_key_at(o.puzzles.solutions.pantry),
        Act::Take(Find::OfficeKey) => office_key,
        Act::Take(Find::Plan) => PLAN_AT,
        Act::Crowbar => crowbar,
        Act::Read(clue) => o.clue_place(clue).front,
        Act::Job(job) => job.stand().point(v3(0.0, 0.0, 0.7)),
    };
    let spots: Vec<usize> = acts.iter().map(|a| regions.at(spot(*a))).collect();
    // Portas: cada uma ligada às duas regiões dela.
    let doors: Vec<[(f32, usize); 2]> = locked.iter().map(|i| regions.sides(&o.doors[*i])).collect();
    let free: Vec<[(f32, usize); 2]> =
        (0..o.doors.len()).filter(|i| bolt_of(*i) == Bolt::Free).map(|i| regions.sides(&o.doors[i])).collect();
    let total = acts.len() + locked.len();
    assert!(total < 64);

    let reach = |done: u64| {
        let mut here = std::collections::BTreeSet::from([start]);
        loop {
            let before = here.len();
            let opened = doors.iter().enumerate().filter(|(n, _)| done >> (acts.len() + n) & 1 == 1).map(|(_, d)| d);
            for door in free.iter().chain(opened) {
                if door.iter().any(|(_, r)| here.contains(r)) {
                    here.extend(door.map(|(_, r)| r))
                }
            }
            if here.len() == before {
                return here;
            }
        }
    };
    let has = |done: u64, act: Act| done >> acts.iter().position(|a| *a == act).unwrap() & 1 == 1;
    let possible = |done: u64| -> u64 {
        let here = reach(done);
        let mut pockets = Pockets::default();
        for find in FINDS {
            if has(done, Act::Take(find)) {
                pockets.take(find)
            }
        }
        let network = has(done, Act::Job(Job::Network));
        let mut next = 0;
        for (n, act) in acts.iter().enumerate() {
            let ready = match *act {
                Act::Take(Find::Card) => has(done, Act::Job(Job::Mail)),
                Act::Take(Find::StorageKey) => has(done, Act::Drawer),
                Act::Cabinet => has(done, Act::Crowbar),
                Act::Read(Clue::MailEnd) => has(done, Act::Cabinet),
                Act::Job(job) => CLUES.into_iter().filter(|c| c.job() == job).all(|c| has(done, Act::Read(c))),
                _ => true,
            };
            if ready && here.contains(&spots[n]) {
                next |= 1 << n
            }
        }
        for (n, (i, sides)) in locked.iter().zip(&doors).enumerate() {
            let opens = sides.iter().any(|(side, region)| {
                let from_inside = *side == o.doors[*i].inside;
                here.contains(region)
                    && match bolt_of(*i) {
                        // A eletrônica solta com a rede, sem ninguém nela.
                        Bolt::Electronic => network,
                        Bolt::Bar => from_inside,
                        bolt => from_inside || pockets.opens(bolt),
                    }
            });
            if opens {
                next |= 1 << (acts.len() + n)
            }
        }
        next & !done
    };
    // Nada se perde e nada volta a trancar: toda ordem chega ao mesmo fim se o que se pode fazer continua
    // podendo. Confere isso em cada passo de muitas ordens, e o fim.
    let mut rng = Rng::seeded(91);
    let mut finals = std::collections::BTreeSet::new();
    for _ in 0..400 {
        let mut done = 0_u64;
        let mut left = possible(done);
        while left != 0 {
            let choices: Vec<u64> = (0..total).map(|n| 1 << n).filter(|bit| left & bit != 0).collect();
            let chosen = choices[rng.below(choices.len())];
            done |= chosen;
            let now = possible(done);
            assert_eq!(left & !chosen & !now, 0, "algo que se podia fazer deixou de poder");
            left = now;
        }
        finals.insert(done);
    }
    assert_eq!(finals, std::collections::BTreeSet::from([(1_u64 << total) - 1]), "alguma coisa ficou fora de alcance");
}
