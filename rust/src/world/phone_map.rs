//! O que o mapa do celular mostra. Tudo sai do mesmo dado do mundo (`ZONES`, `WALLS`, `DOORS`) e do
//! estado da partida: mudou o andar, mudou o mapa. Como se pinta é em `gfx/map.rs`.

use crate::prelude::*;

/// Pontos da tela do celular por metro, no zoom de perto.
pub const REGION_SCALE: f32 = 4.5;
/// O andar inteiro.
pub const FLOOR_BOUNDS: Area = Area { x: -71.5, z: -153.0, width: 98.5, depth: 153.0 };
/// Quanto a vista de perto passa da beirada do andar.
const EDGE: f32 = 2.0;
/// Metros por segundo que as setas correm o mapa de perto.
const PAN_SPEED: f32 = 16.0;

/// O pedaço da tela do celular em que o mapa aparece: esquerda, alto, largura e altura.
pub fn map_frame(whole_floor: bool) -> Area {
    // No andar inteiro não há o nome do lugar em cima: sobra altura.
    let top = if whole_floor { 12.0 } else { 24.0 };
    Area { x: 0.0, z: top, width: PHONE_SCREEN.0, depth: PHONE_KEYS_TOP - top }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MapView {
    /// Pontos por metro.
    pub scale: f32,
    /// O ponto do andar que fica no meio.
    pub center: (f32, f32),
    pub frame: Area,
}

impl MapView {
    /// `pan` é o quanto as setas afastaram a vista do jogador, em metros.
    pub fn of(player: Vec3, pan: (f32, f32), whole_floor: bool) -> MapView {
        let frame = map_frame(whole_floor);
        let middle = |from: f32, length: f32| from + length * 0.5;
        if whole_floor {
            let scale = (frame.width / (FLOOR_BOUNDS.width + 2.0)).min(frame.depth / (FLOOR_BOUNDS.depth + 2.0));
            let center = (middle(FLOOR_BOUNDS.x, FLOOR_BOUNDS.width), middle(FLOOR_BOUNDS.z, FLOOR_BOUNDS.depth));
            return MapView { scale, center, frame };
        }
        let held = |at: f32, from: f32, length: f32, seen: f32| {
            at.clamp(from - EDGE + seen * 0.5, (from + length + EDGE - seen * 0.5).max(from - EDGE + seen * 0.5))
        };
        let center = (
            held(player.x + pan.0, FLOOR_BOUNDS.x, FLOOR_BOUNDS.width, frame.width / REGION_SCALE),
            held(player.z + pan.1, FLOOR_BOUNDS.z, FLOOR_BOUNDS.depth, frame.depth / REGION_SCALE),
        );
        MapView { scale: REGION_SCALE, center, frame }
    }

    /// Onde um ponto do andar cai na tela do celular.
    pub fn to_screen(self, at: Vec3) -> (f32, f32) {
        let part = |world: f32, center: f32, from: f32, length: f32| from + length * 0.5 + (world - center) * self.scale;
        (
            part(at.x, self.center.0, self.frame.x, self.frame.width).round(),
            part(at.z, self.center.1, self.frame.z, self.frame.depth).round(),
        )
    }

    pub fn shows(&self, (x, y): (f32, f32)) -> bool {
        self.frame.holds(v3(x, 0.0, y))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MapWall {
    pub from: Vec3,
    pub to: Vec3,
    pub is_glass: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DoorState {
    Open,
    Closed,
    /// Tinha tranca e está solta.
    Unlocked,
    /// Trancada, por chave, crachá, fechadura ou pelo Daniel.
    Locked,
    /// Atalho com a barra passada do outro lado.
    Barred,
}

#[derive(Clone, Copy)]
pub struct MapDoor {
    pub at: Vec3,
    /// Na parede que corre de norte a sul.
    pub vertical: bool,
    pub state: DoorState,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Symbol {
    /// Uma sabotagem, feita ou por fazer.
    Job {
        job: Job,
        done: bool,
    },
    /// Impressora que salva e baú.
    Save,
    Exit,
}

#[derive(Default)]
pub struct PhoneMap {
    /// O chão do que foi visitado.
    pub floors: Vec<Area>,
    pub walls: Vec<MapWall>,
    pub doors: Vec<MapDoor>,
    pub symbols: Vec<(Vec3, Symbol)>,
    /// As zonas com nome.
    pub named: Vec<usize>,
}

/// O nome de uma zona no mapa, do mais completo ao mais curto. Vazio: não se escreve. As salas com o
/// número na plaquinha da porta têm o mesmo número aqui.
pub fn map_labels(zone: usize) -> Vec<String> {
    let all = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
    match zone {
        Z_MAIN_CORRIDOR | Z_WEST_CORRIDOR | Z_MIDDLE_CORRIDOR | Z_NORTH_WEST_CORRIDOR | Z_LOCKERS_NORTH | Z_LOCKERS_SOUTH => {
            Vec::new()
        }
        Z_CENTRE_DESKS | Z_WEST_DESKS | Z_EAST_DESKS => all(&["Mesas"]),
        Z_IT => all(&["Sala\nda TI", "TI"]),
        Z_WOMEN | Z_WOMEN_NORTH => all(&["Banheiro\nfeminino", "Banh.\nfem.", "WC F"]),
        Z_MEN | Z_MEN_NORTH => all(&["Banheiro\nmasculino", "Banh.\nmasc.", "WC M"]),
        Z_ACCESSIBLE => all(&["Banheiro\nacessível", "WC"]),
        Z_ELEVATOR => all(&["Elev."]),
        Z_FOYER => all(&["Área\naberta"]),
        _ if (Z_HALL_1..Z_NORTH_WEST_CORRIDOR).contains(&zone) => {
            let n = zone_number(zone);
            vec![format!("Sala {n}"), format!("Sala\n{n}"), n.to_string()]
        }
        _ => {
            let name = place_name(zone);
            vec![name.clone(), name.replace(' ', "\n")]
        }
    }
}

/// O nome do lugar em que se está, em cima do mapa: o mesmo que a planta escreve nas salas numeradas.
pub fn map_title(at: Vec3) -> String {
    match zone_of(at) {
        Some(zone) if (Z_HALL_1..Z_NORTH_WEST_CORRIDOR).contains(&zone) => format!("Sala {}", zone_number(zone)),
        _ => where_is(at),
    }
}

/// O pedaço do chão cujas chamas fecham o caminho da saída.
pub fn closed_piece(o: &Office) -> Option<&Piece> {
    let fire = o.fire.as_ref()?;
    Some(&fire.pieces[fire.blocked?])
}

impl Office {
    pub fn door_state(&self, i: usize) -> DoorState {
        let door = &self.doors[i];
        match () {
            () if door.is_open => DoorState::Open,
            () if door.locked && bolt_of(i) == Bolt::Bar => DoorState::Barred,
            () if door.locked || door.his_lock => DoorState::Locked,
            () if bolt_of(i) != Bolt::Free => DoorState::Unlocked,
            () => DoorState::Closed,
        }
    }

    /// O mapa como o Leo o conhece: o contorno do andar desde o começo; o resto, de onde ele passou.
    pub fn phone_map(&self) -> PhoneMap {
        let seen = |zone: Option<usize>| zone.is_some_and(|zone| self.visited[zone]);
        let mut map = PhoneMap::default();
        for zone in (0..ZONES.len()).rev() {
            if self.visited[zone] {
                map.floors.extend(ground_of(zone));
                if !map_labels(zone).is_empty() {
                    map.named.push(zone)
                }
            }
        }
        for (vertical, line, from, to, kind) in WALLS {
            let at = |along: f32, off: f32| {
                if vertical { v3(line + off, 0.0, along) } else { v3(along, 0.0, line + off) }
            };
            let gaps = gaps_in(vertical, line, from, to);
            for piece in cuts(vertical, line, from, to).windows(2) {
                let middle = (piece[0] + piece[1]) * 0.5;
                let sides = [zone_of(at(middle, -0.2)), zone_of(at(middle, 0.2))];
                let outline = sides[0].is_some() != sides[1].is_some();
                if !outline && !sides.into_iter().any(seen) {
                    continue;
                }
                let is_glass = matches!(kind, Kind::Glass | Kind::Blind | Kind::Frosted);
                let mut cursor = piece[0];
                let holes = gaps.iter().map(|g| (g.from, g.to)).filter(|(a, b)| *b > piece[0] && *a < piece[1]);
                for (start, end) in holes.chain([(piece[1], piece[1])]) {
                    if start > cursor {
                        map.walls.push(MapWall { from: at(cursor, 0.0), to: at(start.min(piece[1]), 0.0), is_glass })
                    }
                    cursor = cursor.max(end);
                }
            }
        }
        for (i, door) in self.doors.iter().enumerate() {
            let vertical = door.spot.yaw == 90.0;
            let side = if vertical { v3(0.6, 0.0, 0.0) } else { v3(0.0, 0.0, 0.6) };
            if seen(zone_of(door.spot.at.add(side))) || seen(zone_of(door.spot.at.sub(side))) {
                map.doors.push(MapDoor { at: door.spot.at, vertical, state: self.door_state(i) })
            }
        }
        for job in JOBS {
            let errand = Errand::Task(job);
            if seen(zone_of(errand.stand(self))) {
                map.symbols.push((errand.aim(self), Symbol::Job { job, done: self.sabotage.is_done(job) }))
            }
        }
        for (i, zone) in HAVEN_ZONES.iter().enumerate() {
            if self.visited[*zone] {
                map.symbols.push((SAVE_SPOTS[i].at, Symbol::Save))
            }
        }
        if self.visited[Z_RECEPTION] {
            map.symbols.push((EXIT_AT, Symbol::Exit))
        }
        map
    }

    /// As teclas do mapa, com o celular na mão.
    pub fn tick_map(&mut self, delta: f32, c: &Controls) {
        let at = self.player.at;
        let hand = &mut self.player.handset;
        if c.zoom_pressed {
            hand.whole_floor = !hand.whole_floor;
        }
        if c.zoom_pressed || c.center_pressed {
            hand.pan = (0.0, 0.0);
        }
        if hand.whole_floor || (c.pan == (0.0, 0.0)) {
            return;
        }
        let step = PAN_SPEED * delta;
        let view = MapView::of(at, (hand.pan.0 + c.pan.0 * step, hand.pan.1 + c.pan.1 * step), false);
        // O que passa da beirada não se acumula: a seta contrária responde na hora.
        hand.pan = (view.center.0 - at.x, view.center.1 - at.z);
    }
}
