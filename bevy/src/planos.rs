//! Os planos encenados, à moda do Silent Hill 3: em certas áreas do andar a câmera fica num canto e só gira
//! atrás de quem joga. Aqui está só a escolha: que plano vale e quanto dele já entrou. Quem desenha é
//! `terceira.rs`.

use crate::porta;
use nucleo::prelude as jogo;
use std::ops::Add;

/// Um plano: onde vale e de onde se olha.
#[derive(Clone, Copy)]
pub struct Shot {
    /// Só os testes dizem o nome.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub area: jogo::Area,
    /// Onde a câmera fica; `y` é a altura.
    pub eye: jogo::Vec3,
}

const fn shot(name: &'static str, (x, z, width, depth): (f32, f32, f32, f32), eye: (f32, f32, f32)) -> Shot {
    Shot { name, area: jogo::Area { x, z, width, depth }, eye: jogo::Vec3 { x: eye.0, y: eye.1, z: eye.2 } }
}

/// A tabela: área (canto, largura e fundo, como em `ZONES`) e câmera (x, altura, z). O teto está a 4,2.
pub const SHOTS: [Shot; 4] = [
    shot("entrada", (-15.0, -78.0, 21.0, 10.0), (4.5, 3.4, -68.6)),
    // Só um trecho dele: inteiro, são 133 m, e a névoa fecha antes dos 15.
    shot("corredor principal", (6.0, -24.0, 3.0, 12.0), (8.3, 3.4, -10.6)),
    shot("sala de vidro", (-15.0, -94.0, 10.5, 9.0), (-5.1, 3.4, -85.5)),
    shot("sala de reunião", (-30.0, -107.0, 14.0, 13.0), (-17.0, 3.4, -95.0)),
];

/// O que a câmera encenada não atravessa: o que tapa a vista e também o vidro.
pub const WALLS: u32 = jogo::BLOCKS_SIGHT | jogo::BLOCKS_BODY;

/// Para entrar é preciso passar tanto da borda para dentro, e para sair, tanto para fora.
pub const ENTER_MARGIN: f32 = 0.6;
pub const LEAVE_MARGIN: f32 = 0.3;
/// Daniel mais perto do que isto, mesmo atrás de uma parede, é alarme. Ele só acaba além de `FAR`.
pub const NEAR: f32 = 14.0;
pub const FAR: f32 = 17.0;
/// E depois de tanto tempo assim, sem interrupção: trocar a cada passo seria pior do que não trocar.
pub const CALM_SECONDS: f32 = 4.0;
/// Quanto leva para o plano entrar, para sair e para sair no susto.
pub const ENTER_SECONDS: f32 = 1.0;
pub const LEAVE_SECONDS: f32 = 0.8;
pub const ALARM_SECONDS: f32 = 0.2;

/// O que se sabe de Daniel. Sem ele no andar, tudo vazio.
#[derive(Clone, Copy, Default)]
pub struct Threat {
    /// No chão.
    pub distance: Option<f32>,
    pub seen: bool,
    pub chasing: bool,
}

#[derive(Default)]
pub struct Cut {
    /// A área em que quem joga entrou.
    area: Option<usize>,
    /// A área cujo plano a tecla de recentrar dispensou.
    dismissed: Option<usize>,
    /// Segundos de sossego que ainda faltam. Zero: não há alarme.
    calm_left: f32,
    showing: Option<usize>,
    weight: f32,
}

fn holds(area: jogo::Area, at: jogo::Vec3, grown: f32) -> bool {
    at.x > area.x - grown && at.x < area.x + area.width + grown && at.z > area.z - grown && at.z < area.z + area.depth + grown
}

impl Cut {
    pub fn step(&mut self, at: jogo::Vec3, threat: Threat, recentre: bool, delta: f32) {
        if self.area.is_some_and(|i| !holds(SHOTS[i].area, at, LEAVE_MARGIN)) {
            (self.area, self.dismissed) = (None, None)
        }
        if self.area.is_none() {
            self.area = SHOTS.iter().position(|s| holds(s.area, at, -ENTER_MARGIN))
        }
        if recentre {
            self.dismissed = self.area
        }
        let within = |range: f32| threat.distance.is_some_and(|d| d < range);
        if threat.seen || threat.chasing || within(NEAR) {
            self.calm_left = CALM_SECONDS
        } else if !within(FAR) {
            self.calm_left = (self.calm_left - delta).max(0.0)
        } else if self.calm_left > 0.0 {
            self.calm_left = CALM_SECONDS
        }
        let alarmed = self.calm_left > 0.0;
        let wanted = self.area.filter(|_| !alarmed && self.area != self.dismissed);
        if self.weight == 0.0 {
            self.showing = wanted
        }
        // De um plano a outro, passa pela câmera que segue.
        self.weight = if wanted.is_some() && wanted == self.showing {
            (self.weight + delta / ENTER_SECONDS).min(1.0)
        } else {
            let lasts = if alarmed { ALARM_SECONDS } else { LEAVE_SECONDS };
            (self.weight - delta / lasts).max(0.0)
        }
    }

    /// A câmera deixou de ser de terceira pessoa: o plano volta a entrar do começo. O alarme continua.
    pub fn rest(&mut self) {
        self.weight = 0.0
    }

    /// Qual plano está na tela, ainda que só em parte.
    pub fn shot(&self) -> Option<usize> {
        self.showing
    }

    /// De 0, a câmera que segue, a 1, o plano; devagar no começo e no fim.
    pub fn blend(&self) -> f32 {
        if self.showing.is_none() {
            return 0.0;
        }
        self.weight * self.weight * (3.0 - 2.0 * self.weight)
    }
}

/// Altura da câmera nas salas fechadas, e quanto ela fica das paredes.
const HIGH: f32 = 2.9;
const INSET: f32 = 0.7;
/// Escondido, o que ela fica das paredes da sala, no mínimo.
const WALL_ROOM: f32 = 0.45;
/// Uma sala mais comprida do que isto tem mais de um plano, e só se troca passando tanto da divisa.
const SPAN: f32 = 7.5;
const PAST: f32 = 0.5;
/// Até este ângulo entre o esconderijo e a porta, os dois cabem no quadro.
const BOTH: f32 = 1.55;
/// A lente fica pelo menos isto do vão de uma porta.
const CLEAR_OF_DOOR: f32 = 1.6;

/// Um plano parado: de onde e para onde. Sem `look`, a câmera gira atrás de quem joga.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Still {
    pub eye: jogo::Vec3,
    pub look: Option<jogo::Vec3>,
    /// Quantos metros do olho o plano precisa deixar ver: a névoa não pode fechar antes.
    pub reach: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Room(usize),
    Hideout(usize),
}

/// Os planos fixos: os das salas fechadas e os de quem está escondido, em qualquer lugar. Calculados uma vez
/// ao entrar, a partir do que há no andar: uma sala nova já nasce com os seus.
#[derive(Default)]
pub struct Fixed {
    held: Option<Held>,
    views: Vec<(jogo::Area, Still)>,
    current: usize,
}

impl Fixed {
    /// O plano que vale agora, ou nenhum: aí a câmera segue atrás.
    pub fn step(&mut self, o: &jogo::Office) -> Option<Still> {
        let p = &o.player;
        let wanted = match p.spot.or_else(|| p.passage.map(|way| way.place)) {
            Some(i) => Some(Held::Hideout(i)),
            None => porta::room_of(p.at).filter(|zone| porta::has_passage(*zone)).map(Held::Room),
        };
        if wanted != self.held {
            self.held = wanted;
            self.views = match wanted {
                Some(Held::Room(zone)) => room_views(o, zone),
                Some(Held::Hideout(i)) => vec![(jogo::ZONES[0].area, hideout_view(o, i))],
                None => Vec::new(),
            };
            self.current = self.views.iter().position(|(area, _)| holds(*area, p.at, 0.0)).unwrap_or(0);
        }
        if matches!(self.held, Some(Held::Room(_)))
            && self.views.get(self.current).is_some_and(|(area, _)| !holds(*area, p.at, PAST))
        {
            self.current = self.views.iter().position(|(area, _)| holds(*area, p.at, 0.0)).unwrap_or(self.current);
        }
        self.views.get(self.current).map(|(_, still)| *still)
    }
}

/// A sala cortada ao comprido, se ele for grande demais para um plano só.
pub fn regions(area: jogo::Area) -> Vec<jogo::Area> {
    let along = area.width >= area.depth;
    let long = if along { area.width } else { area.depth };
    let count = (long / SPAN).ceil().max(1.0);
    let part = long / count;
    (0..count as usize)
        .map(|i| {
            let off = part * i as f32;
            if along {
                jogo::Area { x: area.x + off, width: part, ..area }
            } else {
                jogo::Area { z: area.z + off, depth: part, ..area }
            }
        })
        .collect()
}

/// Pontos encostados nas paredes da sala: os cantos, os meios e os quartos.
fn perimeter(a: jogo::Area, height: f32) -> impl Iterator<Item = jogo::Vec3> {
    let (x0, x1, z0, z1) = (a.x + INSET, a.x + a.width - INSET, a.z + INSET, a.z + a.depth - INSET);
    (0..=4).flat_map(move |i| {
        let t = i as f32 / 4.0;
        let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
        [jogo::v3(x, height, z0), jogo::v3(x, height, z1), jogo::v3(x0, height, z), jogo::v3(x1, height, z)]
    })
}

/// A lente não pode ficar dentro de um móvel nem colada nele.
fn is_free(o: &jogo::Office, at: jogo::Vec3) -> bool {
    let near = 0.2;
    !o.solids.iter().filter(|s| s.layer & WALLS != 0).any(|s| {
        at.x > s.lo.x - near
            && at.x < s.hi.x + near
            && at.y > s.lo.y - near
            && at.y < s.hi.y + near
            && at.z > s.lo.z - near
            && at.z < s.hi.z + near
    })
}

fn sees(o: &jogo::Office, eye: jogo::Vec3, at: jogo::Vec3) -> bool {
    jogo::line_clear(&o.solids, eye, at, WALLS)
}

/// As portas da sala, num ponto um pouco para dentro dela: o próprio batente tapa o meio do vão.
fn doors_of(o: &jogo::Office, zone: usize) -> Vec<jogo::Vec3> {
    let inside = |door: &jogo::Door| {
        [-1.0_f32, 1.0].into_iter().find(|side| porta::room_of(porta::beside(door, 0.0, side * 0.8)) == Some(zone))
    };
    o.doors
        .iter()
        .filter_map(|door| inside(door).map(|side| jogo::Vec3 { y: 1.3, ..porta::beside(door, 0.0, side * 0.35) }))
        .collect()
}

/// Para cada região da sala, o canto ou a parede de onde mais se vê dela.
fn room_views(o: &jogo::Office, zone: usize) -> Vec<(jogo::Area, Still)> {
    let room = jogo::ZONES[zone].area;
    let doors = doors_of(o, zone);
    let view = |area: jogo::Area| {
        let mut spots = Vec::new();
        let mut x = area.x + 0.4;
        while x < area.x + area.width {
            let mut z = area.z + 0.4;
            while z < area.z + area.depth {
                let at = jogo::v3(x, 0.0, z);
                if jogo::flat_distance(o.grid.nearest_point(at), at) < 0.1 {
                    spots.push(at)
                }
                z += 0.6
            }
            x += 0.6
        }
        let middle = jogo::v3(area.x + area.width * 0.5, 0.0, area.z + area.depth * 0.5);
        let score = |eye: jogo::Vec3| {
            let part = |height: f32| {
                let seen = spots.iter().filter(|at| sees(o, eye, jogo::Vec3 { y: height, ..**at })).count();
                seen as f32 / spots.len().max(1) as f32
            };
            // Bem em cima de quem passa, só se vê o alto da cabeça.
            let under = spots.iter().filter(|at| jogo::flat_distance(eye, **at) < 1.6).count() as f32;
            let door = doors.iter().any(|door| sees(o, eye, *door));
            100.0 * part(1.4) + 50.0 * part(0.9) - 40.0 * under / spots.len().max(1) as f32
                + 3.0 * jogo::flat_distance(eye, middle).min(6.0)
                + if door { 8.0 } else { 0.0 }
                - if doors.iter().any(|door| jogo::flat_distance(eye, *door) < CLEAR_OF_DOOR) { 15.0 } else { 0.0 }
        };
        let best =
            perimeter(room, HIGH).filter(|eye| is_free(o, *eye)).map(|eye| (score(eye), eye)).max_by(|a, b| a.0.total_cmp(&b.0));
        let eye = best.map_or(jogo::Vec3 { y: HIGH, ..middle }, |(_, eye)| eye);
        let corners = [
            (area.x, area.z),
            (area.x + area.width, area.z + area.depth),
            (area.x, area.z + area.depth),
            (area.x + area.width, area.z),
        ];
        let reach = corners.iter().map(|(x, z)| jogo::flat_distance(eye, jogo::v3(*x, 0.0, *z))).fold(0.0, f32::max);
        (area, Still { eye, look: None, reach })
    };
    regions(room).into_iter().map(view).collect()
}

/// A boca do esconderijo: o primeiro ponto, de dentro para a entrada, que já está fora do móvel.
fn mouth(o: &jogo::Office, i: usize, height: f32) -> jogo::Vec3 {
    let place = o.hideouts[i].place;
    let inside = jogo::Vec3 { y: height, ..place.view };
    let out = jogo::Vec3 { y: height, ..place.entrance };
    let held = |at: jogo::Vec3| {
        o.solids
            .iter()
            .filter(|s| s.layer & WALLS != 0)
            .any(|s| at.x > s.lo.x && at.x < s.hi.x && at.y > s.lo.y && at.y < s.hi.y && at.z > s.lo.z && at.z < s.hi.z)
    };
    (0..=20).map(|step| inside.lerp(out, step as f32 / 20.0)).find(|at| !held(*at)).unwrap_or(out)
}

/// Quem está escondido: o esconderijo e, numa sala, a porta dela, vistos de fora do móvel.
pub fn hideout_view(o: &jogo::Office, i: usize) -> Still {
    let place = o.hideouts[i].place;
    let inside = jogo::v3(place.view.x, 0.0, place.view.z);
    // Embaixo da mesa é o corpo que se quer ver, pela boca do vão; do armário, a frente dele.
    let body = if place.low { jogo::Vec3 { y: 0.45, ..inside } } else { mouth(o, i, 1.1) };
    let around: [jogo::Vec3; 3] = if place.low { [0.45, 0.6, 0.25] } else { [1.1, 1.5, 0.6] }.map(|height| mouth(o, i, height));
    let room = porta::room_of(place.entrance);
    let doors = room.map_or(Vec::new(), |zone| doors_of(o, zone));
    let from = jogo::Vec3 { y: 1.4, ..place.entrance };
    let flat = |eye: jogo::Vec3, at: jogo::Vec3| jogo::yaw_of(jogo::v3(at.x - eye.x, 0.0, at.z - eye.z));
    let apart = |eye: jogo::Vec3, door: jogo::Vec3| jogo::angle_difference(flat(eye, body), flat(eye, door)).abs();
    let heights = [1.5, 2.1, 2.9];
    let ring = heights.into_iter().flat_map(move |height| {
        [1.8_f32, 2.4, 3.2, 4.0, 5.0, 6.5].into_iter().flat_map(move |far| {
            (0..24).map(move |turn| {
                let ahead = jogo::forward_of(turn as f32 * std::f32::consts::TAU / 24.0);
                jogo::v3(body.x + ahead.x * far, height, body.z + ahead.z * far)
            })
        })
    });
    // Numa sala, também ela inteira: às vezes só de um canto se vê o vão e a porta juntos.
    let across = room.into_iter().flat_map(move |zone| {
        let a = jogo::ZONES[zone].area;
        let steps = |length: f32| (0..).map(|i| WALL_ROOM + i as f32 * 0.35).take_while(move |t| *t <= length - WALL_ROOM);
        heights.into_iter().flat_map(move |height| {
            steps(a.width).flat_map(move |x| steps(a.depth).map(move |z| jogo::v3(a.x + x, height, a.z + z)))
        })
    });
    // Embaixo da mesa se olha mais de baixo, para o tampo não esconder o vão.
    let level = if place.low { 1.6 } else { 2.1 };
    // O alto do móvel: mesmo sem a boca à vista, dá para saber onde se está.
    let top = jogo::Vec3 { y: if place.low { 1.0 } else { 2.15 }, ..inside };
    let score = |eye: jogo::Vec3| {
        let seen = around.iter().filter(|at| sees(o, eye, **at)).count() as f32;
        let door = doors
            .iter()
            .filter(|door| jogo::flat_distance(eye, **door) > CLEAR_OF_DOOR && sees(o, eye, **door))
            .map(|door| if apart(eye, *door) < BOTH { 60.0 } else { 3.0 })
            .fold(0.0, f32::max);
        let far = jogo::flat_distance(eye, body);
        // No vão de uma porta, o batente e a folha tapariam os lados.
        let jamb = doors.iter().any(|door| jogo::flat_distance(eye, *door) < CLEAR_OF_DOOR);
        // De frente para a boca do esconderijo é que se entende o que é.
        let facing = jogo::angle_difference(flat(body, eye), flat(inside, place.entrance)).cos();
        10.0 * seen + door + 6.0 * facing + if sees(o, eye, top) { 12.0 } else { 0.0 }
            - 1.0 * (far - 3.5).abs()
            - 2.0 * (eye.y - level).abs()
            - if jamb { 12.0 } else { 0.0 }
    };
    let best = ring
        .chain(across)
        // Do mesmo lado das paredes que quem se esconde.
        .filter(|eye| porta::room_of(*eye) == room && is_free(o, *eye) && sees(o, from, *eye))
        // Encostada numa parede da sala, a parede tomaria um lado do quadro.
        .filter(|eye| {
            room.is_none_or(|zone| {
                let a = jogo::ZONES[zone].area;
                (eye.x - a.x).min(a.x + a.width - eye.x).min(eye.z - a.z).min(a.z + a.depth - eye.z) >= WALL_ROOM - 0.01
            })
        })
        // Nunca colada no corpo.
        .filter(|eye| jogo::flat_distance(*eye, body) >= 1.7)
        .map(|eye| (score(eye), eye))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let eye = best.map_or(jogo::Vec3 { y: 2.6, ..place.entrance }, |(_, eye)| eye);
    // O rumo no chão e a inclinação se repartem em separado: assim os dois ficam à mesma distância do meio.
    let toward = |at: jogo::Vec3| {
        let flat = jogo::flat_distance(eye, at).max(0.01);
        (jogo::v3((at.x - eye.x) / flat, 0.0, (at.z - eye.z) / flat), (at.y - eye.y) / flat)
    };
    let door = doors
        .iter()
        .find(|door| jogo::flat_distance(eye, **door) > CLEAR_OF_DOOR && sees(o, eye, **door) && apart(eye, **door) < BOTH);
    let (mut ahead, mut slope) = toward(body);
    if let Some(door) = door {
        let (other, rise) = toward(*door);
        let both = ahead.add(other);
        ahead = both.scale(1.0 / jogo::v3(0.0, 0.0, 0.0).distance(both).max(0.01));
        slope = (slope + rise) * 0.5;
    }
    let way = jogo::Vec3 { y: slope, ..ahead };
    let look = jogo::v3(eye.x + way.x, eye.y + way.y, eye.z + way.z);
    let reach = eye.distance(*door.unwrap_or(&body)) + 1.0;
    Still { eye, look: Some(look), reach }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn calm() -> Threat {
        Threat::default()
    }

    fn run(cut: &mut Cut, at: jogo::Vec3, threat: Threat, seconds: f32) {
        for _ in 0..(seconds / STEP).ceil() as usize {
            cut.step(at, threat, false, STEP)
        }
    }

    fn middle(shot: usize) -> jogo::Vec3 {
        let a = SHOTS[shot].area;
        jogo::v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
    }

    /// Um pouco para dentro (ou, negativo, para fora) da borda oeste.
    fn by_the_edge(shot: usize, inside: f32) -> jogo::Vec3 {
        jogo::v3(SHOTS[shot].area.x + inside, 0.0, middle(shot).z)
    }

    fn near() -> Threat {
        Threat { distance: Some(NEAR - 1.0), ..calm() }
    }

    #[test]
    fn each_area_has_its_shot_and_it_comes_in_smoothly() {
        for (shot, its) in SHOTS.iter().enumerate() {
            let mut cut = Cut::default();
            cut.step(middle(shot), calm(), false, STEP);
            cut.step(middle(shot), calm(), false, STEP);
            assert_eq!(cut.shot(), Some(shot), "{}", its.name);
            assert!(cut.blend() < 0.1, "sem corte seco");
            run(&mut cut, middle(shot), calm(), ENTER_SECONDS);
            assert_eq!(cut.blend(), 1.0)
        }
    }

    #[test]
    fn outside_of_every_area_the_camera_follows() {
        let mut cut = Cut::default();
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn the_edge_is_not_enough_to_enter_and_stepping_back_to_it_does_not_leave() {
        let mut cut = Cut::default();
        run(&mut cut, by_the_edge(0, ENTER_MARGIN * 0.5), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, middle(0), calm(), 2.0);
        for inside in [0.1, -LEAVE_MARGIN * 0.5, 0.2, -LEAVE_MARGIN * 0.5] {
            run(&mut cut, by_the_edge(0, inside), calm(), 0.3);
            assert_eq!((cut.shot(), cut.blend()), (Some(0), 1.0), "{inside}")
        }
        run(&mut cut, by_the_edge(0, -LEAVE_MARGIN - 0.1), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn daniel_near_seen_or_chasing_brings_the_following_camera_back_at_once() {
        let seen = Threat { distance: Some(25.0), seen: true, ..calm() };
        let chasing = Threat { distance: Some(40.0), chasing: true, ..calm() };
        for threat in [near(), seen, chasing] {
            let mut cut = Cut::default();
            run(&mut cut, middle(0), calm(), 2.0);
            run(&mut cut, middle(0), threat, ALARM_SECONDS + STEP);
            assert_eq!(cut.blend(), 0.0)
        }
    }

    #[test]
    fn after_daniel_it_takes_a_while_of_calm_and_more_distance() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), near(), 1.0);
        // Entre o alarme e a folga: ainda não.
        let between = Threat { distance: Some((NEAR + FAR) * 0.5), ..calm() };
        run(&mut cut, middle(0), between, 30.0);
        assert_eq!(cut.blend(), 0.0);
        // Ele aparece e some: a espera recomeça.
        for _ in 0..4 {
            run(&mut cut, middle(0), calm(), CALM_SECONDS * 0.8);
            run(&mut cut, middle(0), near(), 0.1);
            assert_eq!(cut.blend(), 0.0)
        }
        run(&mut cut, middle(0), calm(), CALM_SECONDS + ENTER_SECONDS + 0.1);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn recentring_dismisses_the_shot_until_the_area_is_left() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), calm(), 2.0);
        cut.step(middle(0), calm(), true, STEP);
        run(&mut cut, middle(0), calm(), 3.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 0.5);
        run(&mut cut, middle(0), calm(), 2.0);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn from_one_shot_to_another_it_passes_through_the_following_camera() {
        let mut cut = Cut::default();
        run(&mut cut, middle(2), calm(), 2.0);
        let mut last = (cut.shot(), cut.blend());
        for _ in 0..180 {
            cut.step(middle(3), calm(), false, STEP);
            assert!(cut.shot() == last.0 || last.1 == 0.0 || cut.blend() < 0.01, "trocou no meio");
            last = (cut.shot(), cut.blend())
        }
        assert_eq!(last, (Some(3), 1.0))
    }

    fn floor() -> jogo::Office {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        jogo::Office::new(&plan, 7)
    }

    fn closed() -> Vec<usize> {
        (0..jogo::ZONES.len()).filter(|zone| porta::has_passage(*zone)).collect()
    }

    #[test]
    fn a_closed_room_holds_still_shots_that_see_it_and_cuts_past_the_line() {
        let mut o = floor();
        assert!(closed().contains(&jogo::Z_HR));
        for zone in closed() {
            let views = room_views(&o, zone);
            let area = jogo::ZONES[zone].area;
            assert_eq!(views.len(), regions(area).len());
            for (_, still) in &views {
                assert!(porta::room_of(still.eye) == Some(zone) && is_free(&o, still.eye), "{}", jogo::ZONES[zone].name)
            }
        }
        let mut fixed = Fixed::default();
        let halves = regions(jogo::ZONES[jogo::Z_HR].area);
        assert_eq!(halves.len(), 2);
        let line = halves[1].z;
        let mut at = |o: &mut jogo::Office, z: f32| {
            o.player.at = jogo::v3(12.0, 0.0, z);
            fixed.step(o).unwrap().eye
        };
        let first = at(&mut o, line - 2.0);
        assert_eq!(at(&mut o, line + PAST * 0.5), first, "a borda não basta");
        let second = at(&mut o, line + PAST + 0.1);
        assert_ne!(first, second);
        assert_eq!(at(&mut o, line - PAST * 0.5), second);
        o.player.at = jogo::v3(-3.0, 0.0, -27.0);
        assert_eq!(fixed.step(&o), None);
    }

    #[test]
    fn whoever_hides_is_seen_from_outside_and_from_afar_with_the_door_of_the_room() {
        let o = floor();
        let (mut desks, mut with_door, mut in_rooms) = (0, 0, 0);
        for (i, hideout) in o.hideouts.iter().enumerate() {
            let place = hideout.place;
            let still = hideout_view(&o, i);
            let body = jogo::v3(place.view.x, 0.45, place.view.z);
            assert!(is_free(&o, still.eye), "{i}");
            assert!(jogo::flat_distance(still.eye, body) > 1.5, "{i}: colada");
            assert_eq!(porta::room_of(still.eye), porta::room_of(place.entrance), "{i}");
            if place.low {
                desks += usize::from(![0.45, 0.6, 0.25].iter().any(|y| sees(&o, still.eye, mouth(&o, i, *y))));
            }
            if let Some(zone) = porta::room_of(place.entrance).filter(|zone| porta::has_passage(*zone)) {
                in_rooms += 1;
                let look = still.look.unwrap();
                let flat = |at: jogo::Vec3| jogo::yaw_of(jogo::v3(at.x - still.eye.x, 0.0, at.z - still.eye.z));
                // Meio quadro para cada lado, numa tela larga.
                let framed = |at: jogo::Vec3| jogo::angle_difference(flat(look), flat(at)).abs() < 0.78;
                let shown = framed(if place.low { body } else { mouth(&o, i, 1.1) })
                    && doors_of(&o, zone).iter().any(|door| sees(&o, still.eye, *door) && framed(*door));
                with_door += usize::from(shown);
            }
        }
        assert_eq!(desks, 0, "mesas de onde não se vê o corpo");
        assert!(with_door * 10 >= in_rooms * 8, "porta à vista em {with_door} de {in_rooms}")
    }

    /// No andar de verdade, de quase todo lugar onde se anda na área a câmera enxerga a cabeça de quem joga.
    #[test]
    fn every_shot_sees_almost_all_of_its_area() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let office = jogo::Office::new(&plan, 7);
        for shot in SHOTS {
            let (mut all, mut seen) = (0, 0);
            let a = shot.area;
            let mut x = a.x + ENTER_MARGIN;
            while x <= a.x + a.width - ENTER_MARGIN {
                let mut z = a.z + ENTER_MARGIN;
                while z <= a.z + a.depth - ENTER_MARGIN {
                    let at = jogo::v3(x, 0.0, z);
                    if jogo::flat_distance(office.grid.nearest_point(at), at) < 0.1 {
                        all += 1;
                        let head = jogo::v3(x, 1.55, z);
                        seen += usize::from(jogo::line_clear(&office.solids, head, shot.eye, WALLS));
                    }
                    z += 0.5
                }
                x += 0.5
            }
            eprintln!("{}: {seen}/{all}", shot.name);
            assert!(all > 0 && seen * 100 >= all * 80, "{}: {seen}/{all}", shot.name)
        }
    }
}
