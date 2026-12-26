//! A câmera em terceira pessoa, à moda do Silent Hill 3: atrás de quem joga, um pouco acima, que vira com
//! atraso e encosta quando há uma parede no caminho. Só muda o que se vê: mira, lanterna e o que o gerente
//! enxerga continuam saindo dos olhos de quem joga.
//!
//! `V` troca entre esta e a primeira pessoa.

use crate::materiais::vec;
use crate::partida::Match;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use std::ops::Add;

const BACK: f32 = 2.3;
/// Acima dos olhos.
const RISE: f32 = 0.38;
/// Um pouco ao lado do ombro, para a cabeça não tapar o que está à frente.
const ASIDE: f32 = 0.42;
/// Com que pressa ela alcança o giro de quem joga e a distância pedida.
const TURN: f32 = 5.0;
const PULL: f32 = 4.0;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Behind,
    First,
}

#[derive(Resource)]
pub struct Chase {
    pub mode: Mode,
    /// Falso na primeira pessoa, no título e dentro de um esconderijo.
    pub active: bool,
    pub eye: Vec3,
    pub ahead: Vec3,
    yaw: f32,
    reach: f32,
}

impl Default for Chase {
    fn default() -> Chase {
        Chase { mode: Mode::Behind, active: false, eye: Vec3::ZERO, ahead: Vec3::NEG_Z, yaw: 0.0, reach: 1.0 }
    }
}

pub fn follow(mut chase: ResMut<Chase>, mut now: ResMut<Match>, keys: Option<Res<ButtonInput<KeyCode>>>, time: Res<Time<Real>>) {
    if keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyV)) {
        chase.mode = match chase.mode {
            Mode::Behind => Mode::First,
            Mode::First => Mode::Behind,
        }
    }
    let wanted_third = chase.mode != Mode::First;
    now.session.office.assisted = wanted_third;
    let o = now.office();
    let playing = matches!(now.session.screen, jogo::Screen::Playing | jogo::Screen::Paused);
    let was = chase.active;
    chase.active = wanted_third && playing && o.player.spot.is_none() && o.player.passage.is_none();
    if !chase.active {
        return;
    }
    let delta = time.delta_secs();
    let yaw = now.camera.yaw;
    if !was {
        chase.yaw = yaw;
        chase.reach = 1.0
    }
    // Pelo caminho mais curto.
    let gap = (yaw - chase.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    chase.yaw += gap * (1.0 - (-TURN * delta).exp());

    // Agachado, a câmera desce só um pouco: descendo junto, o corpo pareceria do mesmo tamanho.
    let t = o.player.tuning;
    let head = vec(now.camera.eye) + Vec3::Y * (t.stand_height - o.player.height) * 0.75;
    let mut flat = jogo::Camera { yaw: chase.yaw, pitch: 0.0, ..now.camera };
    let (ahead, right) = (vec(flat.ahead()), vec(flat.right()));
    flat.pitch = now.camera.pitch;
    let wanted = head - ahead * BACK + right * ASIDE + Vec3::Y * (RISE - flat.pitch * 0.9);
    // O quanto do caminho até lá está livre.
    let to = jogo::v3(wanted.x, wanted.y, wanted.z);
    let free = o
        .solids
        .iter()
        .filter(|s| s.layer & jogo::BLOCKS_SIGHT != 0)
        .filter_map(|s| s.hit(now.camera.eye, to))
        .fold(1.0_f32, f32::min);
    let free = if free < 1.0 { (free - 0.12).max(0.0) } else { 1.0 };
    // Encosta na hora, para não atravessar; afasta aos poucos.
    chase.reach = if free < chase.reach { free } else { chase.reach + (free - chase.reach) * (1.0 - (-PULL * delta).exp()) };
    chase.eye = head.lerp(wanted, chase.reach);
    let at = head + ahead * 1.6 - Vec3::Y * (0.25 - flat.pitch * 1.2);
    chase.ahead = (at - chase.eye).normalize_or(ahead)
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
    if !chase.active || o.login.is_open {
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
