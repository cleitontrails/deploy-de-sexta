//! A câmera em terceira pessoa, à moda do Silent Hill: longe, atrás e acima de quem joga, olhando para baixo,
//! que o segue com atraso e encosta quando há uma parede no caminho. No esconderijo, ela o mostra de fora. Só muda o que se vê: mira, lanterna e o que o gerente
//! enxerga continuam saindo dos olhos de quem joga.
//!
//! Em certas áreas, um plano encenado toma o lugar dela (`planos.rs`); `X` a traz de volta para as costas.
//!
//! `V` troca entre esta e a primeira pessoa.

use crate::materiais::vec;
use crate::partida::Match;
use crate::planos::{Cut, SHOTS, Threat, WALLS};
use bevy::prelude::*;
use nucleo::prelude as jogo;
use std::ops::Add;

const BACK: f32 = 3.9;
/// Acima dos olhos.
const RISE: f32 = 1.3;
/// Um pouco ao lado do ombro, para a cabeça não tapar o que está à frente.
const ASIDE: f32 = 0.3;
/// A altura a que ela desce quando a verga de uma porta está no caminho.
const UNDER_DOORS: f32 = 2.3;
/// Quanto ela fica longe do que não atravessa, e a largura da lente, que também não pode atravessar.
const GAP: f32 = 0.25;
const LENS: f32 = 0.22;
/// Encostada numa parede, sobe isto para olhar por cima da cabeça.
const OVER: f32 = 0.7;
/// Com que pressa o ponto seguido alcança quem joga. Além de `JUMP`, foi um salto, e não um passo.
const FOLLOW: f32 = 9.0;
const JUMP: f32 = 2.0;
/// Quanto ela gira em torno do esconderijo com o olhar de quem está dentro.
const PEEK: f32 = 0.7;
/// Com que pressa ela alcança o giro de quem joga e a distância pedida.
const TURN: f32 = 3.5;
const PULL: f32 = 3.0;
/// A pressa de virar logo depois de recentrar, e por quanto tempo.
const SNAP: f32 = 14.0;
const SNAP_SECONDS: f32 = 0.5;
/// Longe disto, à vista ou não, Daniel não se distingue na névoa.
const SIGHT: f32 = 30.0;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Behind,
    First,
}

#[derive(Resource)]
pub struct Chase {
    pub mode: Mode,
    /// Falso na primeira pessoa e no título.
    pub active: bool,
    pub eye: Vec3,
    pub ahead: Vec3,
    /// Nas fotos, o plano entra de uma vez.
    pub instant: bool,
    /// Dentro de um esconderijo, ou entrando e saindo dele.
    pub hiding: bool,
    yaw: f32,
    reach: f32,
    anchor: Vec3,
    height: f32,
    cut: Cut,
    /// Como `reach`, para o plano encenado.
    staged: f32,
    snap_left: f32,
}

impl Default for Chase {
    fn default() -> Chase {
        Chase {
            mode: Mode::Behind,
            active: false,
            eye: Vec3::ZERO,
            ahead: Vec3::NEG_Z,
            instant: false,
            hiding: false,
            yaw: 0.0,
            reach: 1.0,
            anchor: Vec3::ZERO,
            height: 0.0,
            cut: Cut::default(),
            staged: 1.0,
            snap_left: 0.0,
        }
    }
}

pub fn follow(mut chase: ResMut<Chase>, mut now: ResMut<Match>, keys: Option<Res<ButtonInput<KeyCode>>>, time: Res<Time<Real>>) {
    if keys.as_ref().is_some_and(|keys| keys.just_pressed(KeyCode::KeyV)) {
        chase.mode = match chase.mode {
            Mode::Behind => Mode::First,
            Mode::First => Mode::Behind,
        }
    }
    let wanted_third = chase.mode != Mode::First;
    now.session.office.assisted = wanted_third;
    let o = now.office();
    let playing = matches!(now.session.screen, jogo::Screen::Playing | jogo::Screen::Paused);
    let was = chase.active && !chase.hiding;
    chase.active = wanted_third && playing;
    let place = o.player.spot.or_else(|| o.player.passage.map(|way| way.place)).map(|i| o.hideouts[i].place);
    chase.hiding = chase.active && place.is_some();
    if !chase.active {
        chase.cut.rest();
        return;
    }
    let delta = time.delta_secs();
    if let Some(place) = place {
        chase.cut.rest();
        let (eye, at) = peek(o, place, now.camera.yaw);
        // Na entrada, ela vai até lá sem saltar.
        let near = chase.eye.distance(eye) < 6.0 && !chase.instant;
        chase.eye = if near { chase.eye.lerp(eye, 1.0 - (-FOLLOW * 0.6 * delta).exp()) } else { eye };
        chase.ahead = (at - chase.eye).normalize_or(chase.ahead);
        return;
    }
    let recentre = keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyX));
    let yaw = now.camera.yaw;

    // Agachado, a câmera desce só um pouco: descendo junto, o corpo pareceria do mesmo tamanho.
    let t = o.player.tuning;
    let head = vec(now.camera.eye) + Vec3::Y * (t.stand_height - o.player.height) * 0.75;
    if !was || chase.instant || chase.anchor.distance(head) > JUMP {
        chase.yaw = yaw;
        chase.reach = 1.0;
        chase.anchor = head;
        chase.height = head.y + RISE;
    }
    chase.anchor = chase.anchor.lerp(head, 1.0 - (-FOLLOW * delta).exp());
    // Pelo caminho mais curto.
    let gap = (yaw - chase.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    if recentre {
        chase.snap_left = SNAP_SECONDS
    }
    chase.snap_left = (chase.snap_left - delta).max(0.0);
    let turn = if chase.snap_left > 0.0 { SNAP } else { TURN };
    chase.yaw += gap * (1.0 - (-turn * delta).exp());

    let mut flat = jogo::Camera { yaw: chase.yaw, pitch: 0.0, ..now.camera };
    let (ahead, right) = (vec(flat.ahead()), vec(flat.right()));
    flat.pitch = now.camera.pitch;
    let mut wanted = chase.anchor - ahead * BACK + right * ASIDE;
    // Alta quando dá; por baixo da verga quando é por uma porta que se olha.
    let high = (head.y + RISE - flat.pitch * 1.6).clamp(1.0, jogo::HEIGHT - 0.4);
    let low = high.min(UNDER_DOORS);
    let room = |y: f32| clear(o, head, wanted.with_y(y));
    let best = if room(high) >= room(low) - 0.05 { high } else { low };
    chase.height += (best - chase.height) * (1.0 - (-PULL * delta).exp());
    wanted.y = chase.height;
    let free = clear(o, head, wanted);
    // Encosta na hora, para não atravessar; afasta aos poucos.
    chase.reach = if free < chase.reach { free } else { chase.reach + (free - chase.reach) * (1.0 - (-PULL * delta).exp()) };
    chase.eye = head.lerp(wanted, chase.reach) + Vec3::Y * OVER * (1.0 - chase.reach);
    let at = chase.anchor + ahead * 1.2 - Vec3::Y * (0.5 - flat.pitch * 1.2);

    let step = if chase.instant { 10.0 } else { delta };
    chase.cut.step(o.player.at, threat(o), recentre, step);
    let blend = chase.cut.blend();
    let Some(shot) = chase.cut.shot().filter(|_| blend > 0.0) else {
        chase.staged = 1.0;
        chase.ahead = (at - chase.eye).normalize_or(ahead);
        return;
    };
    // O plano só gira: olha para o peito de quem joga.
    let chest = head - Vec3::Y * 0.4;
    let eye = chase.eye.lerp(vec(SHOTS[shot].eye), blend);
    let look = at.lerp(chest, blend);
    let from = jogo::v3(head.x, head.y, head.z);
    let to = jogo::v3(eye.x, eye.y, eye.z);
    let free = o.solids.iter().filter(|s| s.layer & WALLS != 0).filter_map(|s| s.hit(from, to)).fold(1.0_f32, f32::min);
    let free = if free < 1.0 { (free - 0.12).max(0.0) } else { 1.0 };
    chase.staged = if free < chase.staged { free } else { chase.staged + (free - chase.staged) * (1.0 - (-PULL * step).exp()) };
    chase.eye = head.lerp(eye, chase.staged);
    chase.ahead = (look - chase.eye).normalize_or(ahead)
}

/// Que parte do caminho de `from` até `to` a lente percorre sem tocar em nada.
fn clear(o: &jogo::Office, from: Vec3, to: Vec3) -> f32 {
    let way = to - from;
    let side = way.cross(Vec3::Y).normalize_or_zero() * LENS;
    let free = [Vec3::ZERO, side, -side, Vec3::Y * LENS]
        .into_iter()
        .map(|off| {
            let end = to + off;
            let end = jogo::v3(end.x, end.y, end.z);
            let start = jogo::v3(from.x, from.y, from.z);
            let hits = o.solids.iter().filter(|s| s.layer & WALLS != 0).filter_map(|s| s.hit(start, end));
            hits.fold(1.0_f32, f32::min)
        })
        .fold(1.0_f32, f32::min);
    if free < 1.0 { (free - GAP / way.length().max(GAP)).max(0.0) } else { 1.0 }
}

/// De onde se vê um esconderijo, e para onde: da frente dele, um pouco de lado, do lado com mais espaço.
fn peek(o: &jogo::Office, place: jogo::HidingPlace, yaw: f32) -> (Vec3, Vec3) {
    let at = vec(place.view).with_y(0.0);
    let front = (vec(place.entrance).with_y(0.0) - at).normalize_or(Vec3::Z);
    let turned = jogo::angle_difference(jogo::radians(place.yaw + 180.0), yaw).clamp(-PEEK, PEEK);
    // Embaixo da mesa só se vê de baixo.
    let (back, rise) = if place.low { (2.8, 1.5) } else { (3.4, 2.5) };
    let from = vec(place.entrance).with_y(1.2);
    let target = at + Vec3::Y * if place.low { 0.5 } else { 1.0 };
    let views = [0.5_f32, -0.5].map(|side| {
        let way = Quat::from_rotation_y(side + turned) * front;
        let wanted = at + way * back + Vec3::Y * rise;
        let eye = from.lerp(wanted, clear(o, from, wanted));
        // Com ele ali, o outro lado: de colado nele, não se veria o esconderijo.
        let crowded = o.daniel.active && eye.with_y(0.0).distance(vec(o.daniel.at)) < 1.6;
        (eye, eye.distance(target) - if crowded { 10.0 } else { 0.0 })
    });
    let [one, other] = views;
    (if one.1 >= other.1 { one.0 } else { other.0 }, target)
}

/// O que a escolha do plano precisa saber de Daniel.
fn threat(o: &jogo::Office) -> Threat {
    let d = &o.daniel;
    // Caído, não ameaça mais ninguém.
    if !d.active || o.showdown.has_fallen() {
        return Threat::default();
    }
    let distance = jogo::flat_distance(o.player.at, d.at);
    let chest = d.at.add(jogo::v3(0.0, 1.25, 0.0));
    let seen = d.sees_player || distance < SIGHT && jogo::line_clear(&o.solids, o.eye(), chest, jogo::BLOCKS_SIGHT);
    Threat { distance: Some(distance), seen, chasing: d.brain.mood == jogo::Mood::Chase }
}

/// Com que pressa o corpo vira para onde se vai.
const STEER: f32 = 14.0;

/// Sem mouse, como no modo "2D" do Silent Hill: `WASD` valem em relação à tela, e o corpo vira para onde vai.
/// Enquanto as mesmas teclas seguem apertadas, um corte de câmera não muda o rumo.
pub fn steer(
    chase: Res<Chase>,
    now: Res<Match>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut entered: ResMut<crate::entrada::Entered>,
    mut held: Local<Option<(Vec2, f32)>>,
) {
    let o = now.office();
    if !chase.active || chase.hiding {
        *held = None;
        return;
    }
    let c = &mut entered.0.controls;
    // Espaço atira, para não precisar do mouse.
    c.fire_pressed |= keys.just_pressed(KeyCode::Space);
    c.fire_held |= keys.pressed(KeyCode::Space);
    (c.turn, c.tilt) = (0.0, -o.player.pitch);
    let push = Vec2::new(c.right, c.ahead);
    if push == Vec2::ZERO || o.pack.is_open {
        *held = None;
        return;
    }
    let seen = jogo::yaw_of(jogo::v3(chase.ahead.x, 0.0, chase.ahead.z));
    let base = held.filter(|(same, _)| *same == push).map_or(seen, |(_, base)| base);
    *held = Some((push, base));
    let ahead = jogo::forward_of(base);
    let way = ahead.scale(push.y).add(jogo::v3(-ahead.z, 0.0, ahead.x).scale(push.x));
    let gap = jogo::angle_difference(o.player.yaw, jogo::yaw_of(way));
    c.turn = gap * (1.0 - (-STEER * time.delta_secs()).exp());
    c.right = 0.0;
    c.ahead = push.length().min(1.0);
}
