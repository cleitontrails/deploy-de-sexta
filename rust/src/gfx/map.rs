//! A planta do andar na tela do celular, com o norte em cima. O que aparece vem de `world/phone_map.rs`.

use super::interface::{Anchor, Interface, ink};
use super::rl::Color;
use crate::prelude::*;

/// Os desenhos pequenos do mapa, de 7 por 7.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sign {
    Todo,
    Done,
    Save,
    Exit,
    Wanted,
    Lock,
    Bar,
}

impl Sign {
    fn rows(self) -> [&'static str; 7] {
        match self {
            Sign::Todo => ["#######", "###.###", "###.###", "###.###", "#######", "###.###", "#######"],
            Sign::Done => [".......", "......#", ".....##", "#...##.", "##.##..", ".###...", "..#...."],
            Sign::Save => ["######.", "#.##.##", "#.##..#", "#.....#", "#.###.#", "#.###.#", "#######"],
            Sign::Exit => ["...#...", "...##..", "######.", "#######", "######.", "...##..", "...#..."],
            Sign::Wanted => [".####..", "##..##.", "....##.", "...##..", "..##...", ".......", "..##..."],
            Sign::Lock => [".......", "..###..", ".#...#.", ".#####.", ".##.##.", ".#####.", "......."],
            Sign::Bar => [".......", "#.....#", "#######", "#.#.#.#", "#######", "#.....#", "......."],
        }
    }

    fn color(self) -> (f32, f32, f32) {
        match self {
            Sign::Todo | Sign::Wanted => (1.0, 0.75, 0.2),
            Sign::Done | Sign::Exit => (0.35, 0.9, 0.45),
            Sign::Save => (0.92, 0.94, 0.9),
            Sign::Lock => (1.0, 0.32, 0.25),
            Sign::Bar => (1.0, 0.55, 0.2),
        }
    }
}

const BACK: (f32, f32, f32) = (0.04, 0.07, 0.08);
const FLOOR: (f32, f32, f32) = (0.13, 0.19, 0.2);
const WALL_INK: (f32, f32, f32) = (0.8, 0.83, 0.74);
const GLASS_INK: (f32, f32, f32) = (0.28, 0.6, 0.66);
const DOOR_INK: (f32, f32, f32) = (0.82, 0.58, 0.3);
const FREED_INK: (f32, f32, f32) = (0.35, 0.9, 0.45);
const NAME_INK: (f32, f32, f32) = (0.62, 0.72, 0.7);

fn shade((r, g, b): (f32, f32, f32)) -> Color {
    ink(r, g, b, 1.0)
}

/// A parte de uma zona em que o nome dela cabe sem cair em cima das que estão dentro.
fn name_area(zone: usize) -> Area {
    match zone {
        Z_RECEPTION => Area { x: -8.5, z: -78.0, width: 14.5, depth: 10.0 },
        Z_AUDITORIUM => Area { x: 9.0, z: -80.5, width: 18.0, depth: 12.5 },
        _ => ZONES[zone].area,
    }
}

/// Os nomes que cabem, cada um com o meio e o alto. No andar inteiro não há nomes.
#[cfg(test)]
pub fn placed_names(font: &Font, map: &PhoneMap, view: &MapView) -> Vec<(String, f32, f32)> {
    names_clear_of(font, map, view, None)
}

/// Como `placed_names`, sem cair debaixo de `arrow`, a seta do jogador. Sem lugar livre, o nome não vai: o
/// de onde se está já vai em cima do mapa.
fn names_clear_of(font: &Font, map: &PhoneMap, view: &MapView, arrow: Option<Area>) -> Vec<(String, f32, f32)> {
    if view.scale < REGION_SCALE {
        return Vec::new();
    }
    let frame = view.frame;
    // As paredes e as portas, como retângulos na tela: nenhum nome cai sobre elas.
    let mut lines: Vec<Area> = map
        .walls
        .iter()
        .map(|w| (w.from, w.to))
        .chain(map.doors.iter().map(|d| (d.at, d.at)))
        .map(|(from, to)| {
            let ((ax, ay), (bx, by)) = (view.to_screen(from), view.to_screen(to));
            Area { x: ax.min(bx) - 1.0, z: ay.min(by) - 1.0, width: (bx - ax).abs() + 2.0, depth: (by - ay).abs() + 2.0 }
        })
        .collect();
    lines.extend(arrow);
    let crosses = |a: Area, b: &Area| a.x < b.x + b.width && b.x < a.x + a.width && a.z < b.z + b.depth && b.z < a.z + a.depth;
    let mut taken: Vec<Area> = Vec::new();
    let mut names = Vec::new();
    for &zone in &map.named {
        let a = name_area(zone);
        let (left, top) = view.to_screen(v3(a.x, 0.0, a.z));
        let (right, bottom) = view.to_screen(v3(a.x + a.width, 0.0, a.z + a.depth));
        // O que da sala está à vista.
        let (left, top) = (left.max(frame.x), top.max(frame.z));
        let (right, bottom) = (right.min(frame.x + frame.width), bottom.min(frame.z + frame.depth));
        let found = map_labels(zone).into_iter().find_map(|label| {
            let size = font.layout(&label, 0.0, true);
            let (width, height) = (size.width, size.height);
            if width + 3.0 > right - left || height + 2.0 > bottom - top {
                return None;
            }
            // O meio do que se vê; se há parede ali, o lugar livre mais perto dele.
            let middle = (((left + right) * 0.5).floor(), ((top + bottom - height) * 0.5).floor());
            let reach = (((right - left - width) * 0.5) as i32 / STEP, ((bottom - top - height) * 0.5) as i32 / STEP);
            let mut spots: Vec<(i32, i32)> =
                (-reach.0..=reach.0).flat_map(|i| (-reach.1..=reach.1).map(move |j| (i, j))).collect();
            spots.sort_by_key(|(i, j)| i * i + j * j);
            spots.into_iter().map(|(i, j)| (middle.0 + (i * STEP) as f32, middle.1 + (j * STEP) as f32)).find_map(|(x, y)| {
                // A tinta, sem a folga de cima e de baixo da linha.
                let ink = Area { x: x - width * 0.5, z: y + 2.0, width, depth: height - 4.0 };
                let whole = Area { x: ink.x, z: y, width, depth: height };
                let is_free = !lines.iter().any(|line| crosses(ink, line)) && !taken.iter().any(|t| crosses(whole, t));
                is_free.then_some((label.clone(), x, y, whole))
            })
        });
        if let Some((label, x, y, whole)) = found {
            taken.push(whole);
            names.push((label, x, y))
        }
    }
    names
}

/// De quantos em quantos pontos se procura um lugar livre para um nome.
const STEP: i32 = 3;

/// Metade do tamanho da seta, de perto.
const ARROW: f32 = 6.0;

impl Interface {
    /// Um desenho com o meio em `(x, y)`, sobre uma borda escura.
    pub fn sign(&self, sign: Sign, x: f32, y: f32) {
        self.fill(x - 4.0, y - 4.0, 9.0, 9.0, shade(BACK));
        let color = shade(sign.color());
        for (row, line) in sign.rows().iter().enumerate() {
            for (column, pixel) in line.bytes().enumerate() {
                if pixel == b'#' {
                    self.fill(x - 3.0 + column as f32, y - 3.0 + row as f32, 1.0, 1.0, color)
                }
            }
        }
    }

    fn floor_piece(&self, view: &MapView, a: Area, color: Color) {
        let (left, top) = view.to_screen(v3(a.x, 0.0, a.z));
        let (right, bottom) = view.to_screen(v3(a.x + a.width, 0.0, a.z + a.depth));
        self.fill(left, top, right - left, bottom - top, color)
    }

    /// Uma parede reta, de `thick` pontos.
    fn map_line(&self, view: &MapView, from: Vec3, to: Vec3, thick: f32, color: Color) {
        let (x, y) = view.to_screen(from);
        let (to_x, to_y) = view.to_screen(to);
        let half = (thick * 0.5).floor();
        self.fill(x.min(to_x) - half, y.min(to_y) - half, (to_x - x).abs() + thick, (to_y - y).abs() + thick, color)
    }

    /// Fechada: uma barra no vão. Aberta: o vão livre e a folha em L. Destrancada: barra verde. Trancada: barra
    /// vermelha com cadeado. Atalho barrado: barra laranja com a tranca atravessada.
    pub fn map_door(&self, view: &MapView, door: MapDoor) {
        let (x, y) = view.to_screen(door.at);
        if view.scale < REGION_SCALE {
            // No andar inteiro, um ponto da cor do estado; a porta comum não se marca.
            let dot = match door.state {
                DoorState::Locked => Some(Sign::Lock.color()),
                DoorState::Barred => Some(Sign::Bar.color()),
                DoorState::Unlocked => Some(FREED_INK),
                DoorState::Open | DoorState::Closed => None,
            };
            if let Some(color) = dot {
                self.fill(x - 1.0, y - 1.0, 3.0, 3.0, shade(color))
            }
            return;
        }
        let half = (DOOR_WIDTH * 0.5 * view.scale).round();
        let (along, across) = if door.vertical { ((0.0, 1.0), (1.0, 0.0)) } else { ((1.0, 0.0), (0.0, 1.0)) };
        // `length` para o lado de `way`, a partir de `from`.
        let bar = |from: (f32, f32), way: (f32, f32), length: f32, thick: f32, color: Color| {
            let side = (thick * 0.5).floor();
            let width = if way.0 != 0.0 { length } else { thick };
            let height = if way.0 != 0.0 { thick } else { length };
            let left = from.0 - if way.0 != 0.0 { 0.0 } else { side };
            let top = from.1 - if way.0 != 0.0 { side } else { 0.0 };
            self.fill(left, top, width, height, color)
        };
        let jamb = (x - along.0 * half, y - along.1 * half);
        match door.state {
            DoorState::Open => bar(jamb, across, half * 2.0, 1.0, shade(DOOR_INK)),
            DoorState::Closed => bar(jamb, along, half * 2.0 + 1.0, 3.0, shade(DOOR_INK)),
            DoorState::Unlocked => bar(jamb, along, half * 2.0 + 1.0, 3.0, shade(FREED_INK)),
            DoorState::Barred => {
                bar(jamb, along, half * 2.0 + 1.0, 3.0, shade(Sign::Bar.color()));
                self.sign(Sign::Bar, x, y)
            }
            DoorState::Locked => {
                bar(jamb, along, half * 2.0 + 1.0, 3.0, shade(Sign::Lock.color()));
                self.sign(Sign::Lock, x, y)
            }
        }
    }

    pub fn paint_map(&self, o: &Office) {
        let hand = &o.player.handset;
        let at = o.player.at;
        let view = MapView::of(at, hand.pan, hand.whole_floor);
        let close = !hand.whole_floor;
        let map = o.phone_map();
        for piece in &map.floors {
            self.floor_piece(&view, *piece, shade(FLOOR))
        }
        self.map_fire(o, &view);
        let thick = if close { 2.0 } else { 1.0 };
        // O vidro primeiro: nos cantos, a parede cheia fica por cima.
        for glass in [true, false] {
            for wall in map.walls.iter().filter(|w| w.is_glass == glass) {
                let color = shade(if glass { GLASS_INK } else { WALL_INK });
                self.map_line(&view, wall.from, wall.to, thick, color)
            }
        }
        for door in &map.doors {
            self.map_door(&view, *door)
        }
        let (px, py) = view.to_screen(at);
        let arrow = Area { x: px - ARROW, z: py - ARROW, width: ARROW * 2.0, depth: ARROW * 2.0 };
        for (text, x, y) in names_clear_of(&self.font, &map, &view, Some(arrow)) {
            self.text(&text, x, y, 0.0, Anchor::Middle, 1.0, shade(NAME_INK));
        }
        for (place, symbol) in &map.symbols {
            let (x, y) = view.to_screen(*place);
            let sign = match symbol {
                Symbol::Job { done: false, .. } => Sign::Todo,
                Symbol::Job { done: true, .. } => Sign::Done,
                Symbol::Save => Sign::Save,
                Symbol::Exit => Sign::Exit,
            };
            if view.shows((x, y)) {
                self.sign(sign, x, y)
            }
        }
        self.map_marks(o, &view);
        self.map_player(o, &view);
    }

    fn map_fire(&self, o: &Office, view: &MapView) {
        let Some(fire) = &o.fire else { return };
        if let Some(p) = closed_piece(o) {
            self.floor_piece(view, p.area, ink(1.0, 0.92, 0.6, 1.0))
        }
        for (i, p) in fire.pieces.iter().enumerate() {
            if fire.strength(i) > 0.0 && (o.visited[p.zone] || fire.blocked == Some(i)) {
                let glow = 0.35 + 0.15 * (o.elapsed * 9.0 + i as f32).sin();
                self.floor_piece(view, p.area, ink(0.95, glow, 0.08, 1.0))
            }
        }
    }

    /// Onde procurar os papéis pedidos: o contorno da sala ou do círculo, piscando. Fora da vista, um
    /// quadrado na beirada do lado em que fica.
    fn map_marks(&self, o: &Office, view: &MapView) {
        let bright = 0.7 + 0.3 * (o.elapsed * 4.0).sin();
        let gold = ink(1.0, 0.75, 0.2, bright.clamp(0.0, 1.0));
        let frame = view.frame;
        for (_, region) in o.marks() {
            let (x, y) = view.to_screen(region.center);
            if !view.shows((x, y)) {
                let x = x.clamp(frame.x + 4.0, frame.x + frame.width - 5.0);
                let y = y.clamp(frame.z + 4.0, frame.z + frame.depth - 5.0);
                self.fill(x - 3.0, y - 3.0, 7.0, 7.0, shade(BACK));
                self.fill(x - 2.0, y - 2.0, 5.0, 5.0, gold);
                continue;
            }
            if region.round {
                let radius = region.area.width * 0.5 * view.scale;
                for k in 0..24 {
                    let turn = k as f32 * TAU / 24.0;
                    self.fill((x + radius * turn.cos()).floor() - 1.0, (y + radius * turn.sin()).floor() - 1.0, 2.0, 2.0, gold)
                }
            } else {
                let a = region.area;
                let corner = |x: f32, z: f32| v3(x, 0.0, z);
                let (north_west, south_east) = (corner(a.x, a.z), corner(a.x + a.width, a.z + a.depth));
                for (from, to) in [
                    (north_west, corner(a.x + a.width, a.z)),
                    (north_west, corner(a.x, a.z + a.depth)),
                    (corner(a.x, a.z + a.depth), south_east),
                    (corner(a.x + a.width, a.z), south_east),
                ] {
                    self.map_line(view, from, to, 2.0, gold)
                }
            }
            // Abaixo do nome da sala.
            let drop = if view.scale < REGION_SCALE { 0.0 } else { 12.0 };
            self.sign(Sign::Wanted, x, y + drop);
        }
    }

    /// Uma seta que aponta para onde o jogador olha.
    fn map_player(&self, o: &Office, view: &MapView) {
        let (x, y) = view.to_screen(o.player.at);
        if !view.shows((x, y)) {
            return;
        }
        let ahead = forward_of(o.player.yaw);
        let (side_x, side_y) = (-ahead.z, ahead.x);
        // No andar inteiro, menor: os símbolos ao lado continuam à vista.
        let steps = if view.scale < REGION_SCALE { 6 } else { 9 };
        // Um triângulo, primeiro a borda escura e por cima o amarelo.
        for (grow, color) in [(1.0, shade(BACK)), (0.0, ink(1.0, 0.92, 0.25, 1.0))] {
            for step in 0..=steps {
                let along = (steps / 2 + 1) as f32 - step as f32;
                let wide = step as f32 * 0.45;
                let (cx, cy) = (x + ahead.x * along, y + ahead.z * along);
                let mut across = -wide;
                while across <= wide {
                    let (px, py) = ((cx + side_x * across).round(), (cy + side_y * across).round());
                    self.fill(px - grow, py - grow, 1.0 + grow * 2.0, 1.0 + grow * 2.0, color);
                    across += 0.5;
                }
            }
        }
    }
}
