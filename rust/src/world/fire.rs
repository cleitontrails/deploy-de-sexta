//! The fire that starts when the badge leaves his pocket. It takes the floor piece by piece, from the
//! farthest one to the door of the stairs, always behind whoever goes straight there.

use crate::prelude::*;

/// No piece of the floor is longer than this.
const PIECE: f32 = 8.6;
/// How long before a piece burns its first flames show.
pub const KINDLING: f32 = 3.0;
/// The smoke on the ceiling is over the whole floor by then.
const SMOKE_SECONDS: f32 = 25.0;
/// Between the flames of a piece.
const FLAME_GAP: f32 = 2.7;
/// Of all the pieces that burn, those that light what is around them.
const LIT_PIECES: usize = 3;

pub struct Piece {
    pub zone: usize,
    pub area: Area,
    /// When it burns, in seconds from the beginning of the fire.
    pub starts: f32,
}

pub struct Fire {
    pub age: f32,
    pub pieces: Vec<Piece>,
    /// On the shortest way out, and burning from the start.
    pub blocked: Option<usize>,
    /// When even the door of the stairs burns.
    pub deadline: f32,
    /// 0..1: how near the player is to dying.
    pub heat: f32,
    pub warned: bool,
}

/// All the zones, cut in pieces.
pub fn floor_pieces() -> Vec<(usize, Area)> {
    let mut all = Vec::new();
    for (zone, z) in ZONES.iter().enumerate() {
        let a = z.area;
        let (across, along) = ((a.width / PIECE).ceil(), (a.depth / PIECE).ceil());
        let (width, depth) = (a.width / across, a.depth / along);
        for row in 0..along as usize {
            for column in 0..across as usize {
                all.push((zone, Area { x: a.x + width * column as f32, z: a.z + depth * row as f32, width, depth }));
            }
        }
    }
    all
}

impl NavGrid {
    /// How far each cell is from the goal, walking; infinite where nobody gets.
    pub fn distances(&self, goal: Vec3, is_shut: impl Fn(usize) -> bool) -> Vec<f32> {
        let mut far = vec![f32::INFINITY; self.open.len()];
        let Some(start) = self.nearest_open(goal) else {
            return far;
        };
        let mut queue: BinaryHeap<Step> = BinaryHeap::new();
        far[start] = 0.0;
        queue.push(Step { total: 0.0, cell: start });
        while let Some(Step { total, cell }) = queue.pop() {
            let (row, column) = (cell / self.columns, cell % self.columns);
            if total > far[cell] || row == 0 || column == 0 || row + 1 == self.rows || column + 1 == self.columns {
                continue;
            }
            let free = |next: usize| self.open[next] && !is_shut(next);
            let sides = [(cell - 1, cell - self.columns), (cell - self.columns, cell + 1), (cell + 1, cell + self.columns)];
            for (side, turn) in sides.into_iter().chain([(cell + self.columns, cell - 1)]) {
                for (next, step) in [(side, CELL), (side + turn - cell, CELL * DIAGONAL)] {
                    if free(side) && (next == side || free(turn)) && free(next) && total + step < far[next] {
                        far[next] = total + step;
                        queue.push(Step { total: total + step, cell: next })
                    }
                }
            }
        }
        far
    }
}

/// Which piece each cell belongs to.
fn pieces_of_cells(grid: &NavGrid, pieces: &[(usize, Area)]) -> Vec<Option<usize>> {
    let piece_at = |at| zone_of(at).and_then(|zone| pieces.iter().position(|(z, a)| *z == zone && a.holds(at)));
    (0..grid.open.len()).map(|cell| if grid.open[cell] { piece_at(grid.center(cell)) } else { None }).collect()
}

/// The nearest cell of each piece to the goal.
fn nearest_of_pieces(count: usize, owners: &[Option<usize>], far: &[f32]) -> Vec<f32> {
    let mut near = vec![f32::INFINITY; count];
    for (cell, owner) in owners.iter().enumerate() {
        if let Some(i) = *owner {
            near[i] = near[i].min(far[cell])
        }
    }
    near
}

impl Fire {
    /// Plans everything at once, from where the player is. The front of the fire comes at `front_speed`
    /// behind somebody who left `head_start` ago, by a way that the fire itself never closes.
    pub fn plan(grid: &NavGrid, player: Vec3, tuning: FireTuning, rng: &mut Rng) -> Fire {
        let pieces = floor_pieces();
        let owners = pieces_of_cells(grid, &pieces);
        let door = EXIT.point(v3(0.0, 0.0, 0.7));
        let open_way = grid.distances(door, |_| false);
        let home = grid.nearest_open(player).unwrap_or(0);
        let first = nearest_of_pieces(pieces.len(), &owners, &open_way);
        let mut way = open_way[home];
        let mut near = first.clone();
        let mut head_start = tuning.head_start;
        let mut blocked = None;
        // A piece of the shortest way that leaves another one, not much longer.
        let mut tries = pieces_ahead(grid, &owners, &open_way, home, tuning);
        for _ in 0..3 {
            if tries.is_empty() {
                break;
            }
            let (piece, gap) = tries.swap_remove(rng.below(tries.len()));
            let around = grid.distances(door, |cell| owners[cell] == Some(piece));
            if around[home] <= way + tuning.longest_detour {
                near = nearest_of_pieces(pieces.len(), &owners, &around);
                way = around[home];
                // Whoever goes there to see it has time to come back.
                head_start += gap * 2.0 / tuning.look_speed;
                blocked = Some(piece);
                break;
            }
        }
        let shortest = open_way[home];
        let time_of = |i: usize, rng: &mut Rng| {
            if blocked == Some(i) {
                return 0.0;
            }
            if near[i] > way && first[i] > shortest {
                return rng.range_f32(tuning.behind_seconds.0, tuning.behind_seconds.1);
            }
            head_start + (way - near[i]).max(0.0) / tuning.front_speed
        };
        let deadline = head_start + way / tuning.front_speed;
        let pieces = pieces.iter().enumerate();
        let pieces = pieces.map(|(i, (zone, area))| Piece { zone: *zone, area: *area, starts: time_of(i, rng) }).collect();
        Fire { age: 0.0, pieces, blocked, deadline, heat: 0.0, warned: false }
    }

    pub fn piece_at(&self, at: Vec3) -> Option<usize> {
        let zone = zone_of(at)?;
        self.pieces.iter().position(|p| p.zone == zone && p.area.holds(at))
    }

    /// 0 before the first flames, 1 with the piece all burning.
    pub fn strength(&self, i: usize) -> f32 {
        ((self.age - self.pieces[i].starts + KINDLING) / (KINDLING + 1.0)).clamp(0.0, 1.0)
    }

    pub fn is_burning(&self, i: usize) -> bool {
        self.age >= self.pieces[i].starts
    }

    /// How thick the smoke is, from 0 to 1.
    pub fn smoke(&self) -> f32 {
        (self.age / SMOKE_SECONDS).min(1.0) * 0.7 + self.heat * 0.3
    }

    pub fn seconds_left(&self) -> f32 {
        (self.deadline - self.age).max(0.0)
    }

    /// Whether it burns there. Past the deadline there is no corner left.
    pub fn burns_at(&self, at: Vec3) -> bool {
        self.piece_at(at).map_or(self.age > self.deadline, |i| self.is_burning(i))
    }

    /// The pieces with flames, the nearest first.
    fn flaming(&self, from: Vec3) -> Vec<(f32, usize)> {
        let gap = |a: Area| (from.x - from.x.clamp(a.x, a.x + a.width)).hypot(from.z - from.z.clamp(a.z, a.z + a.depth));
        let burning = (0..self.pieces.len()).filter(|i| self.strength(*i) > 0.0);
        let mut near: Vec<(f32, usize)> = burning.map(|i| (gap(self.pieces[i].area), i)).filter(|(gap, _)| *gap < 21.0).collect();
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        near
    }

    /// Where the crackling comes from.
    pub fn nearest_flames(&self, from: Vec3) -> Option<Vec3> {
        let (_, i) = *self.flaming(from).first()?;
        let a = self.pieces[i].area;
        Some(v3(from.x.clamp(a.x, a.x + a.width), 0.6, from.z.clamp(a.z, a.z + a.depth)))
    }
}

/// The pieces of the shortest way out that may be closed: neither beside the player nor at the door.
/// Each one comes with how far it is.
fn pieces_ahead(grid: &NavGrid, owners: &[Option<usize>], far: &[f32], home: usize, tuning: FireTuning) -> Vec<(usize, f32)> {
    let mut found: Vec<(usize, f32)> = Vec::new();
    let mut cell = home;
    while far[cell].is_finite() && far[cell] > 0.0 {
        let around = [1, grid.columns - 1, grid.columns, grid.columns + 1];
        let sides = around.into_iter().flat_map(|step| [cell - step, cell + step]);
        let Some(next) = sides.min_by(|a, b| far[*a].total_cmp(&far[*b])) else { break };
        cell = next;
        let walked = far[home] - far[cell];
        if let Some(i) = owners[cell]
            && owners[home] != Some(i)
            && found.iter().all(|(known, _)| *known != i)
        {
            found.push((i, walked))
        }
    }
    let (nearest, farthest) = tuning.blocked_ahead;
    found.retain(|(i, walked)| {
        let last = (0..owners.len()).filter(|cell| owners[*cell] == Some(*i)).map(|cell| far[cell]).fold(f32::INFINITY, f32::min);
        (nearest..farthest).contains(walked) && last > tuning.clear_of_door
    });
    found
}

impl Office {
    /// The way of a robot, which knows what the fire closed as if it had already seen it.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let Some((fire, closed)) = self.fire.as_ref().and_then(|fire| Some((fire, fire.blocked?))) else {
            return self.grid.path(from, to);
        };
        let free = |cell| self.grid.open[cell] && fire.piece_at(self.grid.center(cell)) != Some(closed);
        let open = (0..self.grid.open.len()).map(free).collect();
        NavGrid { open, ..self.grid }.path(from, to)
    }

    pub fn start_fire(&mut self) {
        let fire = Fire::plan(&self.grid, self.player.at, FireTuning::default(), &mut self.rng);
        self.send("Portaria", "INCÊNDIO no andar! O elevador parou. Só a escada, ao lado da Recepção. Leve o crachá.");
        self.notice(&match fire.blocked {
            Some(i) => format!("FOGO! Há chamas no caminho: {}. Dê a volta.", place_name(fire.pieces[i].zone)),
            None => "FOGO! Corra até a escada da Recepção.".to_string(),
        });
        self.fire = Some(fire)
    }

    pub fn tick_fire(&mut self, delta: f32) {
        let Some(fire) = &mut self.fire else { return };
        fire.age += delta;
        let is_in = fire.burns_at(self.player.at);
        let tuning = FireTuning::default();
        fire.heat = (fire.heat + if is_in { delta / tuning.seconds_to_die } else { -delta * tuning.cooling }).clamp(0.0, 1.0);
        let is_dead = fire.heat >= 1.0;
        let warns = is_in && !fire.warned;
        fire.warned = is_in || (fire.warned && fire.heat > 0.0);
        if warns {
            self.sting(S_BREATH, 0.0);
            self.notice("Você está queimando! Saia daí!")
        }
        if is_dead {
            self.running = false;
            self.player.battery.turn_off();
            self.cues.push(Cue::Caught(Reason::Fire))
        }
    }

    /// The flames near the camera. Each piece is a cluster.
    pub fn set_flames(&self, all: &mut Scene) {
        let Some(fire) = &self.fire else { return };
        let eye = self.eye();
        for (_, i) in fire.flaming(eye) {
            let a = fire.pieces[i].area;
            let strength = fire.strength(i);
            let (across, along) = ((a.width / FLAME_GAP).floor().max(1.0), (a.depth / FLAME_GAP).floor().max(1.0));
            for k in 0..(across * along) as usize {
                let (column, row) = ((k % across as usize) as f32, (k / across as usize) as f32);
                // The same place every time, off the lines of the grid.
                let seed = (i * 31 + k * 17) as f32;
                let shift = v3((seed * 1.7).sin() * 0.45, 0.0, (seed * 2.3).cos() * 0.45);
                let at = v3(a.x + (column + 0.5) * a.width / across, 0.0, a.z + (row + 0.5) * a.depth / along).add(shift);
                let dance = 1.0 + 0.22 * (self.elapsed * 9.0 + seed).sin() + 0.13 * (self.elapsed * 23.0 + seed * 3.0).sin();
                let tall = strength * dance * (0.8 + 0.25 * (seed * 5.1).sin());
                if tall > 0.05 && all.open(at.add(v3(0.0, 1.0, 0.0)), 1.6, 19.0) {
                    let wide = 0.35 + 0.65 * strength;
                    let turned = placed_yaw(at, seed * 47.0);
                    let sized = Transform { x: turned.x.scale(wide), y: turned.y.scale(tall), z: turned.z.scale(wide), ..turned };
                    all.put(P_FLAMES + (self.elapsed * 7.0 + seed) as usize % 3, sized)
                }
            }
        }
    }

    pub fn fire_lights(&self, all: &mut Vec<Light>) {
        let Some(fire) = &self.fire else { return };
        let eye = self.eye();
        for (n, (_, i)) in fire.flaming(eye).into_iter().take(LIT_PIECES).enumerate() {
            let a = fire.pieces[i].area;
            let near = v3(eye.x.clamp(a.x + 1.0, a.x + a.width - 1.0), 1.4, eye.z.clamp(a.z + 1.0, a.z + a.depth - 1.0));
            let flicker = 0.85 + 0.15 * (self.elapsed * 13.0 + n as f32 * 2.0).sin();
            all.push(glow_at(near, v3(1.0, 0.5, 0.16), 3.6 * flicker * fire.strength(i), 9.0, layers_of(fire.pieces[i].zone)))
        }
    }
}

impl Mesh {
    /// Tongues of flame around the origin, up to 2.1 m. Each of the three is another moment of them.
    pub fn flames(&mut self, moment: u64) {
        let mut rng = Rng::seeded(700 + moment);
        for i in 0..9 {
            let turn = i as f32 * TAU / 4.0 + rng.range_f32(-0.4, 0.4);
            let away = if i == 0 { 0.0 } else { 0.35 + 0.095 * i as f32 };
            let at = v3(turn.cos() * away, 0.0, turn.sin() * away);
            let tall = if i == 0 { 2.1 } else { rng.range_f32(0.8, 1.8) };
            for (part, color) in [v3(1.0, 0.2, 0.03), v3(1.0, 0.42, 0.06), v3(1.0, 0.75, 0.25)].into_iter().enumerate() {
                let k = part as f32;
                let size = v3(0.44 - 0.13 * k, tall * (0.45 - 0.07 * k), 0.44 - 0.13 * k);
                let center = at.add(v3(rng.range_f32(-0.05, 0.05), tall * (0.2 + 0.3 * k), rng.range_f32(-0.05, 0.05)));
                self.block(HERE, size, center, color, FLAME, v3(rng.range_f32(-9.0, 9.0), rng.range_f32(0.0, 90.0), 0.0))
            }
        }
    }
}

const FLAME: Look = Look { glow: WHITE, energy: 1.5, ..PAINT };
