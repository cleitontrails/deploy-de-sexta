//! The gun beside the open exit: the choice, the shots, the blood, his end, and how often a robot with
//! human hands wins. `cargo test --locked showdown_ -- --nocapture` tells the numbers.

use crate::game::session_tests::{check_end_waits_for_the_keys, playing_session};
use crate::prelude::*;

/// Beside the exit, already open, with the first colleague there and Daniel at a point.
fn open_exit(seed: usize, daniel: Vec3) -> Office {
    let mut o = quiet_office(seed);
    ready(&mut o);
    o.summon(daniel, 0.0);
    o
}

fn ready(o: &mut Office) {
    free_first(o);
    o.pending_noise = None;
    o.mission.join();
    o.companion.brain.state = Company::Follow;
    o.companion.body.at = EXIT_AT.add(v3(0.6, 0.0, 1.6));
    put(o, GUN_CASE.point(v3(0.2, 0.0, 1.1)));
    o.exit.lock = Lock::Open;
    o.solids[o.exit.solid].layer = 0;
}

fn gun_aim() -> Vec3 {
    GUN_CASE.point(v3(0.0, 1.35, 0.12))
}

fn armed(seed: usize, daniel: Vec3) -> Office {
    let mut o = open_exit(seed, daniel);
    use_at(&mut o, gun_aim());
    assert!(o.showdown.is_on());
    o
}

fn chest(o: &Office) -> Vec3 {
    o.daniel.at.add(v3(0.0, 1.2, 0.0))
}

fn fire_at(o: &mut Office, point: Vec3) {
    let look = Bot::look_at(o, point);
    o.tick(STEP, Controls { fire_pressed: true, ..look })
}

fn has_won(o: &Office) -> bool {
    o.cues.iter().any(|cue| matches!(cue, Cue::Won))
}

const FAR: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -36.0 };

#[test]
fn showdown_the_gun_only_shows_with_the_exit_open_and_leaving_still_works() {
    let mut o = open_exit(3, v3(-9.0, 0.0, -14.1));
    assert!(o.is_gun_offered() && o.objective().contains("Fuja") && o.objective().contains("arma"));
    o.tick(STEP, Bot::look_at(&o, gun_aim()));
    assert!(o.target() == Some(Target::Gun) && o.prompt().contains(&names().manager));
    o.exit.lock = Lock::Locked;
    assert!(!o.is_gun_offered() && o.target() != Some(Target::Gun));
    o.exit.lock = Lock::Open;
    put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    stay(&mut o, 0.1);
    assert!(has_escaped(&o) && !has_won(&o) && !o.mission.won);
}

#[test]
fn showdown_with_the_gun_he_comes_from_anywhere_after_a_head_start_and_one_can_still_flee() {
    let mut o = armed(3, v3(-9.0, 0.0, -14.1));
    assert!(o.showdown.staples == 4 && !o.is_gun_offered());
    let from = o.daniel.at;
    stay(&mut o, 1.5);
    assert!(o.daniel.at == from);
    stay(&mut o, 3.0);
    assert!(o.daniel.at.distance(from) > 3.0 && o.daniel.brain.mood == Mood::Chase);
    // Saving somebody else no longer shuts the way out.
    assert!(!o.relock_exit() && o.exit.lock == Lock::Open);
    put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    stay(&mut o, 0.1);
    assert!(has_escaped(&o) && !o.mission.won);
}

#[test]
fn showdown_whoever_stands_there_is_caught_and_no_hiding_place_helps() {
    let mut o = armed(4, FAR);
    assert!(wait_for(&mut o, 20.0, |x| !x.running));
    assert!(caught_by(&o) == Some(Reason::Showdown));
    let mut o = armed(4, v3(7.4, 0.0, -30.0));
    o.enter_hiding(3);
    assert!(wait_for(&mut o, 30.0, |x| !x.running));
    assert!(caught_by(&o).is_some());
}

#[test]
fn showdown_six_hits_with_one_reload_fell_him_and_that_is_the_victory() {
    let mut o = armed(5, FAR);
    let mut speeds = vec![o.showdown.rush()];
    for hit in 1..=6 {
        if o.showdown.staples == 0 {
            // Nothing comes out of an empty gun.
            let shots = o.showdown.shots;
            let at = chest(&o);
            fire_at(&mut o, at);
            assert!(o.showdown.shots == shots && o.staples_hint().contains("Caixa de grampos"));
            put(&mut o, STAPLE_BOXES[0]);
            assert!(o.showdown.staples == 4 && !o.is_box_there(0) && o.staples_hint().is_empty());
            put(&mut o, v3(7.4, 0.0, -46.0));
        }
        o.daniel.at = FAR;
        o.daniel.pose.at = FAR;
        let at = chest(&o);
        fire_at(&mut o, at);
        assert!(o.showdown.hits == hit, "o tiro {hit} errou");
        assert!(o.showdown.specks.iter().any(|s| s.stuff == Stuff::Blood));
        speeds.push(o.showdown.rush());
        // The next one has to wait.
        fire_at(&mut o, at);
        assert!(o.showdown.shots == hit);
        assert!(o.showdown.kneels == (hit == 3));
        stay(&mut o, 0.75);
        // Long enough to run for the staples, but not for ever.
        assert!((o.showdown.stun_left > 1.5) == (hit == 3));
        if hit == 3 {
            assert!(wait_for(&mut o, 5.0, |x| x.showdown.stun_left == 0.0));
        }
    }
    assert!(speeds[1] > speeds[0] && speeds[4] > speeds[3]);
    assert!(o.showdown.has_fallen() && !o.daniel.active && o.daniel.pose.stance == Stance::Fallen && o.running);
    // Walking out over him does not turn it into an escape.
    put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    stay(&mut o, 0.5);
    assert!(o.running && !has_escaped(&o));
    assert!(wait_for(&mut o, 6.0, |x| !x.running));
    assert!(has_won(&o) && !has_escaped(&o) && caught_by(&o).is_none() && o.mission.won);
    let (at, spread) = o.blood_pool().unwrap();
    assert!(spread == 1.0 && flat_distance(at, o.daniel.pose.at) < 1.5);
}

#[test]
fn showdown_walls_doors_and_bad_aim_waste_the_shot() {
    let mut o = armed(6, FAR);
    let at = chest(&o).add(v3(1.2, 0.0, 0.0));
    fire_at(&mut o, at);
    assert!(o.showdown.shots == 1 && o.showdown.hits == 0 && o.showdown.specks[0].stuff == Stuff::Staple);
    stay(&mut o, 0.75);
    o.daniel.at = v3(12.4, 0.0, -36.5);
    o.daniel.pose.at = o.daniel.at;
    let at = chest(&o);
    fire_at(&mut o, at);
    assert!(o.showdown.shots == 2 && o.showdown.hits == 0);
}

#[test]
fn showdown_the_boxes_come_back_so_missing_everything_is_not_the_end() {
    let mut o = armed(6, v3(-9.0, 0.0, -14.1));
    for i in 0..STAPLE_BOXES.len() {
        assert!(!o.grid.path(EXIT_ZONE, STAPLE_BOXES[i]).is_empty());
        let near = o.grid.nearest_point(STAPLE_BOXES[i]);
        assert!(flat_distance(near, STAPLE_BOXES[i]) < 0.3, "caixa {i} dentro de algo");
        // With a full gun it stays there for later.
        o.showdown.staples = 4;
        put(&mut o, STAPLE_BOXES[i]);
        assert!(o.is_box_there(i));
        o.showdown.staples = 1;
        stay(&mut o, 0.03);
        assert!(!o.is_box_there(i) && o.showdown.staples == 4);
    }
    o.showdown.boxes[0] = 0.02;
    o.showdown.stun_left = 9.0;
    stay(&mut o, 0.1);
    assert!(o.is_box_there(0));
}

#[test]
fn showdown_the_blood_is_few_squares_that_settle() {
    let mut o = armed(7, FAR);
    for _ in 0..12 {
        o.showdown.cooldown = 0.0;
        o.showdown.staples = 4;
        o.showdown.hits = 0;
        o.daniel.at = FAR;
        o.daniel.pose.at = FAR;
        let at = chest(&o);
        fire_at(&mut o, at);
    }
    assert!(o.showdown.shots == 12 && o.showdown.specks.len() == MAX_SPECKS);
    o.showdown.stun_left = 9.0;
    stay(&mut o, 2.0);
    assert!(o.showdown.specks.iter().all(|s| s.rests && s.at.y >= 0.0));
    let still = o.showdown.specks[0].at;
    stay(&mut o, 1.0);
    assert!(o.showdown.specks[0].at == still);
}

/// Against a wall, in a corridor or in the open, his body does not end inside anything.
#[test]
fn showdown_he_falls_where_there_is_room() {
    for daniel in [v3(7.4, 0.0, -45.8), v3(6.2, 0.0, -40.0), v3(13.2, 0.0, -42.2), v3(-9.0, 0.0, -36.0)] {
        for turn in 0..8 {
            let mut o = armed(8, daniel);
            let away = turn_y(v3(0.0, 0.0, -1.0), turn as f32 * TAU / 8.0);
            o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
            o.player.at = daniel.sub(away.scale(1.2));
            let at = chest(&o);
            o.hit_daniel(at);
            assert!(o.showdown.has_fallen());
            let pose = o.daniel.pose;
            let head = pose.at.sub(forward_of(pose.yaw).scale(1.9));
            assert!(line_clear(&o.solids, pose.at.add(v3(0.0, 0.3, 0.0)), head.add(v3(0.0, 0.3, 0.0)), BLOCKS_BODY));
        }
    }
}

#[test]
fn showdown_without_the_gun_a_click_throws_and_with_it_r_still_does() {
    let mut o = quiet_office(3);
    o.pick_up(0);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(o.carried.is_none() && o.showdown.shots == 0);
    let mut o = armed(3, v3(-9.0, 0.0, -14.1));
    o.pick_up(0);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(o.carried.is_some() && o.showdown.shots == 1);
    o.tick(STEP, Controls { throw_pressed: true, ..Controls::default() });
    assert!(o.carried.is_none() && o.showdown.shots == 1);
}

#[test]
fn showdown_the_session_tells_the_choice_and_ends_in_a_screen_of_its_own() {
    let mut s = playing_session();
    ready(&mut s.office);
    s.advance(TICK, Input::default());
    assert!(s.hud.objective.contains("Fuja") && s.hud.objective.contains(&names().manager));
    s.office.take_gun();
    s.advance(TICK, Input::default());
    assert!(s.hud.objective.contains("Derrube"));
    // One shot for one click, however many steps the frame has.
    let shots = Input { controls: Controls { fire_pressed: true, ..Default::default() }, ..Default::default() };
    s.advance(TICK * 2.0, shots);
    assert!(s.office.showdown.shots == 1 && !s.pending.fire_pressed);
    s.office.showdown.hits = 5;
    s.office.showdown.cooldown = 0.0;
    s.office.daniel.at = v3(7.4, 0.0, -42.0);
    s.office.daniel.pose.at = s.office.daniel.at;
    let look = Bot::look_at(&s.office, chest(&s.office));
    s.advance(TICK, Input { controls: Controls { fire_pressed: true, ..look }, ..Default::default() });
    assert!(s.office.showdown.has_fallen() && s.screen == Screen::Playing);
    for _ in 0..400 {
        if s.screen == Screen::Playing {
            s.advance(TICK, Input::default())
        }
    }
    assert!(s.screen == Screen::Won);
    check_end_waits_for_the_keys(&mut s);
    assert!(s.rows()[0].action == Action::Again);
    let r = s.office.colleagues.roster;
    assert!(r.victory_summary().contains("Vitória") && !r.summary().contains("Vitória"));
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Title);
    // Another match, from zero.
    s.start_attempt();
    let fight = &s.office.showdown;
    assert!(fight.stage == Stage::Peace && fight.hits == 0 && fight.specks.is_empty() && !s.office.mission.won);
}

/// The corners of the stairs were out of the navigation: he stopped in the doorway, being shot at.
#[test]
fn showdown_the_stairs_have_no_corner_out_of_his_reach() {
    for corner in [v3(6.2, 0.0, -50.7), v3(8.6, 0.0, -50.7), v3(6.2, 0.0, -48.6), v3(8.6, 0.0, -49.5), STAIRS_AT] {
        let mut o = armed(4, FAR);
        // Brian stayed behind, so going through the door does not end the match.
        o.companion.brain.state = Company::Wait;
        o.companion.body.at = v3(7.4, 0.0, -30.0);
        put(&mut o, corner);
        assert!(wait_for(&mut o, 20.0, |x| !x.running), "não pegou em {corner:?}: parou em {:?}", o.daniel.at);
        assert!(caught_by(&o) == Some(Reason::Showdown) && !has_escaped(&o));
    }
}

/// Leaning on a slammed door, the box that takes the shots comes out of the other side of it.
#[test]
fn showdown_no_shot_goes_through_a_shut_door_he_leans_on() {
    let mut pokes = 0;
    for i in 0..empty_plan().doors.len() {
        let mut o = armed(6, FAR);
        o.showdown.stun_left = 9.0;
        let leaf = o.solids[o.doors[i].solid];
        // Some start the night open.
        if leaf.layer == 0 {
            continue;
        }
        let middle = leaf.lo.add(leaf.hi).scale(0.5);
        let across = if leaf.hi.x - leaf.lo.x < leaf.hi.z - leaf.lo.z { Vec3::X } else { Vec3::Z };
        for side in [-1.0, 1.0] {
            let at = |gap: f32| v3(middle.x, 0.0, middle.z).add(across.scale(side * gap));
            o.daniel.at = at(0.025 + 0.281);
            o.daniel.pose.at = o.daniel.at;
            o.player.at = at(-1.2);
            let point = chest(&o);
            let look = Bot::look_at(&o, point);
            o.player.yaw += look.turn;
            o.player.pitch += look.tilt;
            assert!(!o.aim().1, "porta {i}, lado {side}");
            // The same shot with the door out of the way.
            let layer = std::mem::replace(&mut o.solids[o.doors[i].solid].layer, 0);
            pokes += usize::from(o.aim().1);
            o.solids[o.doors[i].solid].layer = layer;
        }
    }
    assert!(pokes > 20, "{pokes}");
}

#[test]
fn showdown_a_click_inside_a_hiding_place_says_why_nothing_comes_out() {
    let mut o = armed(4, v3(-9.0, 0.0, -14.1));
    o.enter_hiding(3);
    o.cues.clear();
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    let told = |o: &Office| o.cues.iter().any(|c| matches!(c, Cue::Notice(text) if text.contains("para atirar")));
    assert!(told(&o) && o.showdown.shots == 0 && o.showdown.staples == 4);
    // Without the gun there is nothing to say.
    let mut o = open_exit(4, v3(-9.0, 0.0, -14.1));
    o.enter_hiding(3);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(!told(&o));
}

#[test]
fn showdown_whoever_is_saved_in_the_middle_of_it_goes_down_the_stairs() {
    let mut o = armed(4, FAR);
    o.showdown.stun_left = 999.0;
    finish(&mut o, Who::Expenses);
    assert!(o.exit.lock == Lock::Open && o.evacuees[0].state == Leaving::Outside);
    assert!(wait_for(&mut o, 60.0, |x| x.evacuees[0].body.at.z < EXIT_AT.z - 1.0));
}

// --- The robot
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fighter {
    /// Shoots from afar, runs when he comes near and goes for the boxes.
    Moves,
    /// The same with the hands of who never played one of these.
    Clumsy,
    /// Shoots until it is empty and does not leave the place.
    Stands,
}

struct Gunslinger {
    kind: Fighter,
    rng: Rng,
    way: Vec<Vec3>,
    rethink: f32,
    /// Where the hand is, off the middle of him, in radians.
    error: (f32, f32),
    settle: f32,
    door_rest: f32,
}

impl Gunslinger {
    fn new(kind: Fighter, seed: usize) -> Gunslinger {
        let rng = Rng::seeded(seed as u64 + 900);
        Gunslinger { kind, rng, way: Vec::new(), rethink: 0.0, error: (0.0, 0.0), settle: 0.4, door_rest: 0.0 }
    }

    /// A mistake of the hand: bigger ones are rarer.
    fn miss(&mut self) -> f32 {
        let most = if self.kind == Fighter::Clumsy { 0.16 } else { 0.08 };
        (self.rng.range_f32(-most, most) + self.rng.range_f32(-most, most)) * 0.5
    }

    /// To a box when there is little left, or just away from him.
    fn choose(&mut self, o: &Office) {
        let him = o.daniel.at;
        let boxes = (0..STAPLE_BOXES.len()).filter(|i| o.showdown.staples < 2 && o.is_box_there(*i)).map(|i| STAPLE_BOXES[i]);
        let goals: Vec<(Vec3, f32)> = boxes.map(|p| (p, 14.0)).chain(patrol_points().into_iter().map(|p| (p, 0.0))).collect();
        let mut best = f32::MIN;
        for (goal, bonus) in goals {
            let gap = flat_distance(goal, o.player.at);
            if !(1.0..32.0).contains(&gap) {
                continue;
            }
            let way = forward_way(o, o.player.at, goal);
            let mut walked = 0.0;
            let mut risk: f32 = 0.0;
            for i in 1..way.len() {
                for k in 1..=4 {
                    let at = way[i - 1].lerp(way[i], k as f32 / 4.0);
                    let run = walked + way[i - 1].distance(way[i]) * k as f32 / 4.0;
                    risk = risk.max(run * 0.8 + 1.6 - flat_distance(him, at));
                }
                walked += way[i - 1].distance(way[i]);
            }
            let score = bonus - risk.max(0.0) * 6.0 - walked * 0.4 + flat_distance(goal, him).min(14.0);
            if way.len() > 1 && score > best {
                best = score;
                self.way = way;
            }
        }
        self.way.reverse()
    }

    fn controls(&mut self, o: &Office) -> Controls {
        let turned = |look: Controls| Controls { turn: look.turn.clamp(-7.0 * STEP, 7.0 * STEP), ..look };
        let gap = gap_to_him(o);
        let sees = line_clear(&o.solids, o.eye(), o.daniel.at.add(v3(0.0, 1.2, 0.0)), BLOCKS_BODY);
        let near = if self.kind == Fighter::Stands { 0.0 } else { 4.5 };
        if o.showdown.staples > 0 && sees && gap < 16.0 && (gap > near || o.showdown.stun_left > 0.25 && gap > 3.0) {
            self.way.clear();
            self.settle -= STEP;
            let to = o.daniel.at.add(v3(0.0, 1.2, 0.0)).sub(o.eye());
            let look = Bot::look_at(o, o.eye().add(to));
            let aimed = Controls { turn: look.turn + self.error.0, tilt: look.tilt + self.error.1, ..look };
            let steady = aimed.turn.abs() < 0.05;
            if self.settle <= 0.0 && steady && o.showdown.cooldown <= 0.0 {
                let fire = Controls { fire_pressed: true, ..aimed };
                self.error = (self.miss(), self.miss());
                self.settle = if self.kind == Fighter::Clumsy { 0.35 } else { 0.15 };
                return fire;
            }
            return turned(aimed);
        }
        if self.kind == Fighter::Stands {
            return Controls::default();
        }
        // It takes a moment to turn around and aim again.
        self.settle = if self.kind == Fighter::Clumsy { 0.6 } else { 0.35 };
        while self.way.last().is_some_and(|p| flat_distance(o.player.at, *p) < 0.3) {
            self.way.pop();
        }
        self.rethink -= STEP;
        if self.way.is_empty() || self.rethink <= 0.0 {
            self.rethink = 1.2;
            self.choose(o)
        }
        while self.way.len() > 1 && flat_distance(o.player.at, self.way[self.way.len() - 1]) < 0.3 {
            self.way.pop();
        }
        let Some(next) = self.way.last() else {
            return Controls::default();
        };
        let look = Bot::look_at(o, v3(next.x, o.eye().y, next.z));
        self.door_rest -= STEP;
        if let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
            && self.door_rest <= 0.0
        {
            self.door_rest = 0.5;
            return Controls { use_pressed: true, ..turned(look) };
        }
        Controls { ahead: if look.turn.abs() < 0.6 { 1.0 } else { 0.3 }, run: gap < 7.5, ..turned(look) }
    }

    /// Until somebody falls. Never leaves by the exit: that would be giving up.
    fn fight(&mut self, o: &mut Office, seconds: f32) {
        let limit = o.elapsed + seconds;
        while o.running && o.elapsed < limit {
            let c = if o.showdown.has_fallen() { Controls::default() } else { self.controls(o) };
            o.tick(STEP, c)
        }
    }
}

/// Of 48 fights with him in different places, how many are won; and the shots and the time they took.
fn fights(kind: Fighter) -> f32 {
    let starts = [v3(7.4, 0.0, -43.6), v3(7.4, 0.0, -40.0), FAR, v3(7.4, 0.0, -28.0), v3(1.5, 0.0, -45.6), v3(-9.0, 0.0, -30.9)];
    let plan = empty_plan();
    let (mut won, mut caught, mut shots, mut time) = (0, 0, 0, 0.0);
    for i in 0..48 {
        let mut o = Office::new(&plan, 700 + i);
        o.without_daniel();
        o.begin();
        ready(&mut o);
        o.summon(starts[i % starts.len()], PI);
        use_at(&mut o, gun_aim());
        assert!(o.showdown.is_on());
        let began = o.elapsed;
        Gunslinger::new(kind, i).fight(&mut o, 180.0);
        assert!(!has_escaped(&o));
        won += usize::from(has_won(&o));
        caught += usize::from(caught_by(&o).is_some());
        shots += o.showdown.shots;
        time += o.elapsed - began;
    }
    let rate = won as f32 / 48.0;
    eprintln!(
        "{kind:?}: vence {:.0}% de 48 ({caught} pegos), {:.1} tiros e {:.0} s por luta",
        rate * 100.0,
        shots as f32 / 48.0,
        time / 48.0
    );
    rate
}

#[test]
fn showdown_whoever_shoots_and_runs_usually_wins_but_not_always() {
    let rate = fights(Fighter::Moves);
    assert!((0.7..0.99).contains(&rate), "{rate}");
}

#[test]
fn showdown_clumsy_hands_still_have_a_chance() {
    let rate = fights(Fighter::Clumsy);
    assert!((0.35..0.75).contains(&rate), "{rate}");
}

/// The gun has fewer staples than he takes.
#[test]
fn showdown_standing_and_shooting_never_wins() {
    assert!(fights(Fighter::Stands) == 0.0);
}

/// From the desk to his fall, with the whole mission in between.
#[test]
fn showdown_a_robot_plays_the_whole_night_and_fells_him() {
    let plan = empty_plan();
    let mut won = 0;
    for seed in 1..=4 {
        let mut o = Office::new(&plan, seed);
        o.begin();
        let mut r = Robot::default();
        while o.running && !o.is_gun_offered() && o.elapsed < 600.0 {
            let before = o.elapsed;
            r.pursue(&mut o);
            if o.elapsed == before {
                r.step(&mut o)
            }
        }
        r.release();
        for _ in 0..20 {
            if !o.running || !o.is_gun_offered() {
                break;
            }
            if r.travel(&mut o, GUN_CASE.point(v3(0.1, 0.0, 1.1)), 0.4) {
                r.use_it(&mut o, gun_aim())
            }
        }
        if o.showdown.is_on() {
            Gunslinger::new(Fighter::Moves, seed).fight(&mut o, 180.0)
        }
        won += usize::from(has_won(&o));
        eprintln!("noite {seed}: venceu {}, pego {:?}, {:.0} s", has_won(&o), caught_by(&o), o.elapsed);
    }
    assert!(won >= 2, "{won} de 4");
}
