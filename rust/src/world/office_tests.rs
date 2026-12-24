//! The whole slice played without a window, at 60 steps per second.

use crate::prelude::*;

pub const BADGE_FROM: Vec3 = Vec3 { x: -8.4, y: 0.0, z: -4.2 };

pub fn new_office(seed: usize) -> Office {
    let mut o = Office::new(&empty_plan(), seed);
    o.begin();
    o
}

/// Walks there, or gives up after two minutes.
pub fn walk(o: &mut Office, goal: Vec3, run: bool) -> bool {
    let mut bot = Bot::default();
    for _ in 0..7200 {
        if Bot::is_at(o, goal) {
            return true;
        }
        if !o.running {
            return false;
        }
        o.tick(STEP, bot.walk_to(o, goal, run, STEP))
    }
    false
}

pub fn stay(o: &mut Office, seconds: f32) {
    for _ in 0..((seconds / STEP).ceil() as usize) {
        o.tick(STEP, Controls::default())
    }
}

pub fn use_at(o: &mut Office, point: Vec3) {
    o.tick(STEP, Bot::look_at(o, point));
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() })
}

pub fn caught_by(o: &Office) -> Option<Reason> {
    for cue in &o.cues {
        if let Cue::Caught(reason) = cue {
            return Some(*reason);
        }
    }
    None
}

pub fn has_escaped(o: &Office) -> bool {
    for cue in &o.cues {
        if let Cue::Escaped = cue {
            return true;
        }
    }
    false
}

#[test]
fn slice_the_badge_is_reached_on_foot_through_the_door_of_daniel_s_room() {
    let mut o = new_office(5);
    assert!(walk(&mut o, BADGE_FROM, false));
    assert!(o.elapsed < 75.0);
    use_at(&mut o, v3(-9.35, 0.85, -4.3));
    assert!(o.player.has_badge && o.pickups[2].taken);
    assert!(o.doors[6].is_open);
}

#[test]
fn slice_before_he_arrives_the_reader_is_down_and_without_a_badge_it_refuses() {
    let mut o = new_office(5);
    assert!(walk(&mut o, v3(7.6, 0.0, -47.2), false));
    use_at(&mut o, v3(8.0, 1.2, -48.0));
    assert!(o.exit.lock == Lock::Locked);
    o.player.has_badge = true;
    use_at(&mut o, v3(8.0, 1.2, -48.0));
    assert!(o.exit.lock == Lock::Locked);
    assert!(notices(&o).contains("Reiniciando após o deploy"));
}

#[test]
fn slice_standing_in_front_of_him_he_sees_chases_and_catches() {
    let mut o = new_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -14.0), 0.0);
    stay(&mut o, 10.0);
    assert!(caught_by(&o) == Some(Reason::Sight));
    assert!(!o.running);
}

#[test]
fn slice_hiding_in_his_sight_does_not_work_hiding_unseen_does() {
    let mut seen = new_office(5);
    seen.player.at = v3(7.7, 0.0, -43.6);
    seen.summon(v3(7.4, 0.0, -39.0), 0.0);
    for _ in 0..300 {
        if seen.daniel.brain.mood == Mood::Chase {
            break;
        }
        seen.tick(STEP, Controls::default())
    }
    use_at(&mut seen, v3(8.6, 1.4, -43.6));
    assert!(seen.player.spot.is_some());
    stay(&mut seen, 15.0);
    assert!(caught_by(&seen) == Some(Reason::Hiding));
    let mut unseen = new_office(5);
    unseen.player.at = v3(7.7, 0.0, -43.6);
    use_at(&mut unseen, v3(8.6, 1.4, -43.6));
    unseen.summon(v3(7.4, 0.0, -39.0), 0.0);
    stay(&mut unseen, 60.0);
    assert!(caught_by(&unseen).is_none());
}

/// Standing, the head shows above the dividers; it takes crouching behind the desks to be lost.
#[test]
fn slice_lost_behind_the_desks_he_soon_gives_up_running_and_searches_around_the_last_place() {
    let mut o = new_office(8);
    o.player.at = v3(7.4, 0.0, -24.0);
    o.summon(v3(7.4, 0.0, -13.0), 180.0);
    o.daniel.brain.start_chase(Reason::Sight);
    let mut bot = Bot::default();
    for _ in 0..600 {
        if o.daniel.brain.unseen_time > 1.0 {
            break;
        }
        let crouch = o.player.at.z < -32.0;
        o.tick(STEP, Controls { crouch, ..bot.walk_to(&o, v3(-3.8, 0.0, -35.1), true, STEP) })
    }
    assert!(o.daniel.brain.mood == Mood::Chase && o.daniel.brain.unseen_time > 1.0);
    let last_seen = o.daniel.brain.target;
    let gap = flat_distance(o.daniel.at, last_seen);
    let lost = o.elapsed;
    o.enter_hiding(6);
    for _ in 0..600 {
        if o.daniel.brain.mood == Mood::Search {
            break;
        }
        o.tick(STEP, Controls::default())
    }
    assert!(o.daniel.brain.mood == Mood::Search);
    assert!(o.elapsed - lost < o.daniel.tuning.chase_timeout && flat_distance(o.daniel.at, last_seen) < gap);
    let near = o.daniel.tuning.search_radius;
    assert!(flat_distance(o.daniel.brain.target, last_seen) <= near);
}

#[test]
fn daniel_patrols_the_floor_for_five_minutes_without_getting_stuck() {
    let mut o = new_office(12);
    // The player is out of the way.
    o.enter_hiding(6);
    o.summon(MANAGER_ENTRY, 0.0);
    let mut cells: Vec<(i32, i32)> = Vec::new();
    let mut opened: Vec<usize> = Vec::new();
    let mut still: f32 = 0.0;
    let mut longest: f32 = 0.0;
    let mut anchor = o.daniel.at;
    for _ in 0..18000 {
        o.tick(STEP, Controls::default());
        o.cues.clear();
        let cell = (((o.daniel.at.x / 8.0).floor() as i32), ((o.daniel.at.z / 8.0).floor() as i32));
        if !cells.contains(&cell) {
            cells.push(cell)
        }
        for i in 0..o.doors.len() {
            if o.doors[i].is_open && !o.doors[i].spot.starts_open && !opened.contains(&i) {
                opened.push(i)
            }
        }
        if o.daniel.at.distance(anchor) > 0.5 {
            anchor = o.daniel.at;
            still = 0.0;
        }
        still += STEP;
        longest = longest.max(still);
        assert!(!o.solids_overlap(o.daniel.at));
    }
    assert!(cells.len() >= 10);
    assert!(opened.len() >= 2);
    assert!(longest < 9.0);
}

impl Office {
    /// Whether the middle of a body at the point is inside something solid.
    pub fn solids_overlap(&self, at: Vec3) -> bool {
        for s in &self.solids {
            if s.layer & BLOCKS_WALKER != 0 && s.lo.y < 1.0 && s.hi.y > 0.2 && s.contains_flat(at) {
                return true;
            }
        }
        false
    }
}

#[test]
fn battery_spare_cells_and_noise_reach_the_simulation() {
    let mut o = new_office(5);
    o.tick(STEP, Controls { light_pressed: true, ..Default::default() });
    assert!(o.player.battery.is_on);
    stay(&mut o, 80.0);
    let before = o.player.battery.ratio();
    assert!(before < 0.7);
    o.player.at = v3(14.9, 0.0, -38.6);
    use_at(&mut o, v3(15.72, 1.05, -38.6));
    assert!(o.pickups[0].taken && o.player.battery.ratio() > before);
}
