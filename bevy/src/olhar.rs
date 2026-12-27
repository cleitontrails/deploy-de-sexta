//! A cabeça de quem joga vira para o que há por perto (`interest.rs`), por cima do clipe que estiver tocando.
//! Só desenho.
use crate::Match;
use crate::terceira::Chase;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Os ossos que viram, de baixo para cima, e a parte do giro que cabe a cada um.
pub const BONES: [(&str, f32); 3] = [("spine_03", 0.2), ("neck_01", 0.3), ("head", 0.5)];
/// Para cada lado, para baixo e para cima.
const TURN: f32 = 70.0 * FRAC_PI_2 / 90.0;
const DOWN: f32 = -35.0 * FRAC_PI_2 / 90.0;
const UP: f32 = 20.0 * FRAC_PI_2 / 90.0;
/// Com que pressa a cabeça vai, e quantas poses por segundo: dura como o resto.
const HASTE: f32 = 7.0;
const POSES: f32 = 12.0;

#[derive(Resource, Default)]
pub struct Look {
    pub bones: [Option<Entity>; 3],
    before: Option<jogo::Interest>,
    /// Para o lado e para cima: onde a cabeça está e o que se desenha.
    at: Vec2,
    drawn: Vec2,
    tick: u64,
    /// O giro de cada osso antes de a cabeça entrar.
    kept: [Option<Quat>; 3],
}

/// Antes de tudo, os ossos voltam a como o clipe os deixou.
pub fn restore(mut look: ResMut<Look>, mut places: Query<&mut Transform>) {
    for i in 0..BONES.len() {
        let bone = look.bones[i];
        if let Some(rotation) = look.kept[i].take()
            && let Some(mut place) = bone.and_then(|bone| places.get_mut(bone).ok())
        {
            place.rotation = rotation;
        }
    }
}

/// Depois da animação: a cabeça, o pescoço e o alto do tronco viram.
pub fn turn(
    mut look: ResMut<Look>,
    now: Res<Match>,
    chase: Res<Chase>,
    time: Res<Time>,
    mut places: Query<&mut Transform>,
    parents: Query<&ChildOf>,
    around: Query<&GlobalTransform>,
) {
    let o = now.office();
    // Com as mãos ocupadas ele olha para elas, ou para onde a animação mandar.
    let looks = chase.active && o.doing().is_none();
    let found = if looks { o.interest(look.before) } else { None };
    look.before = found.map(|(interest, _)| interest);
    let ahead = jogo::forward_of(o.player.yaw);
    let ahead = Vec3::new(ahead.x, ahead.y, ahead.z);
    let want = found.map_or(Vec2::ZERO, |(_, at)| {
        let head = o.player_head();
        let to = Vec3::new(at.x - head.x, at.y - head.y, at.z - head.z);
        let flat = Vec3::new(to.x, 0.0, to.z);
        let side = ahead.cross(flat).y.atan2(ahead.dot(flat));
        Vec2::new(side.clamp(-TURN, TURN), to.y.atan2(flat.length()).clamp(DOWN, UP))
    });
    let step = if chase.instant { 1.0 } else { 1.0 - (-HASTE * time.delta_secs()).exp() };
    look.at = look.at.lerp(want, step);
    let tick = (time.elapsed_secs() * POSES).rem_euclid(TAU * 1e6) as u64;
    if chase.instant || tick != look.tick {
        (look.tick, look.drawn) = (tick, look.at);
    }
    let drawn = look.drawn;
    if drawn.length() < 0.01 {
        return;
    }
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    for (i, (_, share)) in BONES.into_iter().enumerate() {
        let Some(bone) = look.bones[i] else { continue };
        let Ok(parent) = parents.get(bone).and_then(|parent| around.get(parent.parent())) else { continue };
        let Ok(mut place) = places.get_mut(bone) else { continue };
        look.kept[i] = Some(place.rotation);
        let parent = parent.rotation();
        let turn = Quat::from_rotation_y(drawn.x * share) * Quat::from_axis_angle(side, drawn.y * share);
        place.rotation = parent.inverse() * turn * parent * place.rotation;
    }
}
