//! O Daniel e os colegas.
//!
//! Cada um pode ter um arquivo `modelos/<nome>.glb` ao lado do programa, com esqueleto e animações, em metros,
//! com os pés na origem e olhando para -Z. Quem não
//! tem aparece feito por código, como no jogo da raylib. Os nomes estão em `FILES`; as animações, em
//! `clip_of` e `friend_clip`.

use crate::andar::{Floor, Piece, part_of};
use crate::estoque::Body;
use crate::materiais::{Paint, placed, tangents, vec, with_mips};
use crate::partida::Match;
use bevy::animation::RepeatAnimation;
use bevy::animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex};
use bevy::animation::transition::AnimationTransitions;
use bevy::asset::{LoadState, RenderAssetUsages};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot, WorldInstanceReady};
use nucleo::prelude as jogo;
use nucleo::prelude::{Foe, Stance, Who};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    Manager,
    Friend(Who2),
    /// Quem joga, que só aparece na terceira pessoa.
    Player,
}

/// `Who` sem depender de o jogo saber se comparar em um mapa.
type Who2 = usize;

impl Role {
    fn of(who: Who) -> Role {
        Role::Friend(who.index())
    }
}

/// O arquivo de cada um. Os nomes que aparecem no jogo mudam com o `nomes.cfg`; estes não.
pub fn file_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "monstro.glb",
        Role::Player => "leo.glb",
        Role::Friend(i) if i == Who::Expenses.index() => "gabriel.glb",
        Role::Friend(i) if i == Who::Meeting.index() => "michel.glb",
        Role::Friend(i) if i == Who::Contract.index() => "benhur.glb",
        Role::Friend(_) => "brian.glb",
    }
}

/// O nome da animação de cada postura do gerente. `parado` serve para a que faltar.
pub fn clip_of(stance: Stance, moving: bool) -> &'static str {
    match stance {
        Stance::Walk if !moving => IDLE,
        Stance::Walk => "andando",
        Stance::Chase => "correndo",
        Stance::Reach => "agarrando",
        Stance::Stoop => "abaixando",
        Stance::Talk => "conversando",
        Stance::Hurt => "ferido",
        Stance::Kneel => "ajoelhando",
        Stance::Fallen => FALL,
    }
}

const IDLE: &str = "parado";
const FALL: &str = "caindo";
/// Sem ela, um colega preso usa `parado`.
const STUCK: &str = "preso";

fn friend_clip(friend: &jogo::Friend) -> &'static str {
    let m = friend.manner;
    let strongest = [(m.hush, "encolhido"), (m.fright, "assustado"), (m.tell, "apontando")];
    let (much, shown) = strongest.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, IDLE));
    if much > 0.5 {
        return shown;
    }
    match friend.pose {
        None => STUCK,
        Some(pose) if pose.moving => "andando",
        Some(_) => IDLE,
    }
}

/// Em que ponto da animação ele está, de 0 a 1. `None` deixa ela correr sozinha. Os passos seguem o chão, e
/// não o relógio: assim o pé não escorrega.
fn phase_of(clip: &str, stride: f32) -> Option<f32> {
    match clip {
        "andando" | "correndo" | "agachado_andando" => Some((stride * 0.5).rem_euclid(1.0)),
        FALL => Some(stride.clamp(0.0, 0.999)),
        _ => None,
    }
}

/// Um modelo com esqueleto que já foi lido.
struct Rig {
    scene: Handle<bevy::world_serialization::WorldAsset>,
    graph: Handle<AnimationGraph>,
    clips: HashMap<String, (AnimationNodeIndex, f32)>,
}

/// Quem tem arquivo próprio, e em que pé ele está.
#[derive(Resource, Default)]
pub struct Cast {
    waiting: Vec<(Role, Handle<Gltf>)>,
    ready: HashMap<Role, Rig>,
}

impl Cast {
    pub fn has(&self, who: Who) -> bool {
        self.ready.contains_key(&Role::of(who))
    }

    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }
}

/// Pede só os arquivos que existem: os outros são o caso comum, e não um erro.
pub fn ask_for_files(folder: &Path, server: &AssetServer) -> Cast {
    let friends = jogo::EVERYBODY.into_iter().map(Role::of);
    let all = [Role::Manager, Role::Player].into_iter().chain(friends);
    let waiting = all.filter(|role| folder.join(file_of(*role)).is_file()).map(|role| (role, server.load(file_of(role))));
    Cast { waiting: waiting.collect(), ready: HashMap::default() }
}

pub fn receive_files(
    mut cast: ResMut<Cast>,
    files: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    if cast.waiting.is_empty() {
        return;
    }
    let cast = &mut *cast;
    cast.waiting.retain(|(role, handle)| {
        if let LoadState::Failed(why) = server.load_state(handle) {
            eprintln!("deploy: não consegui ler {}: {why}", file_of(*role));
            return false;
        }
        if !server.is_loaded_with_dependencies(handle) {
            return true;
        }
        let Some(file) = files.get(handle) else { return true };
        let Some(scene) = file.default_scene.clone().or_else(|| file.scenes.first().cloned()) else {
            eprintln!("deploy: {} não tem nenhuma cena", file_of(*role));
            return false;
        };
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let known = file.named_animations.iter().filter_map(|(name, clip)| {
            let seconds = clips.get(clip)?.duration();
            Some((name.to_lowercase(), (graph.add_clip(clip.clone(), 1.0, root), seconds)))
        });
        let known = known.collect();
        cast.ready.insert(*role, Rig { scene, graph: graphs.add(graph), clips: known });
        false
    })
}

/// Um corpo com esqueleto no mundo.
#[derive(Component)]
pub struct Actor {
    role: Role,
    /// Qual deles, quando há mais de um com o mesmo papel.
    id: usize,
    player: Option<Entity>,
    playing: String,
    stride: f32,
    gait: crate::passos::Gait,
}

/// O que um corpo com esqueleto tem de fazer agora.
struct Cue {
    role: Role,
    id: usize,
    root: Transform,
    clip: &'static str,
    stride: f32,
}

const BLEND: Duration = Duration::from_millis(250);

fn cues(o: &jogo::Office) -> Vec<Cue> {
    let foes = jogo::foes(o).into_iter().map(|foe| {
        let clip = clip_of(foe.pose.stance, foe.pose.moving);
        // Quem tem a animação da queda cai por ela, e não como uma tábua.
        let root = placed(jogo::placed_yaw(foe.pose.at, foe.pose.yaw.to_degrees()));
        Cue { role: Role::Manager, id: foe.id, root, clip, stride: foe.pose.stride }
    });
    let friends = jogo::friends(o).into_iter().map(|friend| Cue {
        role: Role::of(friend.who),
        id: 0,
        root: placed(friend.root),
        clip: friend_clip(&friend),
        stride: friend.pose.map_or(0.0, |pose| pose.stride),
    });
    foes.chain(friends).collect()
}

fn player_cue(o: &jogo::Office) -> Cue {
    let p = &o.player;
    let speed = jogo::v3(p.velocity.x, 0.0, p.velocity.z).length();
    let clip = match () {
        () if p.crouching && speed < 0.15 => "agachado",
        () if p.crouching => "agachado_andando",
        () if speed < 0.15 => IDLE,
        () if p.running => "correndo",
        () => "andando",
    };
    let at = Vec3::new(p.at.x, p.at.y, p.at.z);
    // O jogo olha para -Z com o giro zero, e os arquivos também.
    let ahead = jogo::forward_of(p.yaw);
    let root = Transform::from_translation(at).looking_to(Vec3::new(ahead.x, 0.0, ahead.z), Vec3::Y);
    Cue { role: Role::Player, id: 0, root, clip, stride: 0.0 }
}

pub fn direct(
    mut commands: Commands,
    now: Res<Match>,
    cast: Res<Cast>,
    chase: Res<crate::terceira::Chase>,
    time: Res<Time<Real>>,
    floor: Single<Entity, With<Floor>>,
    mut actors: Query<(Entity, &mut Actor, &mut Transform)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let mut cues = cues(now.office());
    if chase.active {
        cues.push(player_cue(now.office()));
    }
    cues.retain(|cue| cast.ready.contains_key(&cue.role));
    for (entity, mut actor, mut at) in &mut actors {
        let Some(i) = cues.iter().position(|cue| cue.role == actor.role && cue.id == actor.id) else {
            commands.entity(entity).despawn();
            continue;
        };
        let cue = cues.swap_remove(i);
        let rig = &cast.ready[&cue.role];
        let walked = at.translation.distance(cue.root.translation);
        *at = cue.root;
        if cue.clip == FALL && !rig.clips.contains_key(FALL) {
            // Sem a animação, cai de costas como uma tábua.
            at.rotate_local_x(cue.stride.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2)
        }
        // O jogo muda o passo poucas vezes por segundo; aqui ele desliza.
        let gap = cue.stride - actor.stride;
        if actor.role != Role::Player {
            actor.stride += if gap.abs() > 2.0 { gap } else { gap * (1.0 - (-time.delta_secs() * 16.0).exp()) };
        }
        let Some((mut player, mut transitions)) = actor.player.and_then(|p| players.get_mut(p).ok()) else { continue };
        if actor.role == Role::Player {
            // Com a câmera encostada numa parede, o corpo taparia a tela inteira.
            let close = chase.eye.distance(crate::materiais::vec(now.camera.eye)) < 0.9;
            commands.entity(entity).insert(if close { Visibility::Hidden } else { Visibility::Inherited });
            let p = &now.office().player;
            let speed = jogo::v3(p.velocity.x, 0.0, p.velocity.z).length();
            let mix = crate::passos::wanted(speed, p.tuning.walk_speed, p.tuning.run_speed, p.crouching);
            let mut gait = actor.gait;
            gait.step(mix, walked, time.delta_secs());
            actor.gait = gait;
            for (i, name) in crate::passos::CLIPS.into_iter().enumerate() {
                let Some((node, seconds)) = rig.clips.get(name).copied() else { continue };
                let animation = player.play(node);
                animation.set_repeat(RepeatAnimation::Forever).set_weight(gait.weights[i]);
                if crate::passos::Gait::is_step(i) {
                    animation.pause().seek_to(gait.phase * seconds);
                } else if i == crate::passos::LOWERING {
                    // No fim exato ela voltaria ao começo.
                    animation.pause().seek_to(gait.crouch.min(0.999) * seconds);
                }
            }
            continue;
        }
        let (name, clip) = match rig.clips.get(cue.clip) {
            Some(clip) => (cue.clip, clip),
            None => match rig.clips.get(IDLE) {
                Some(clip) => (IDLE, clip),
                None => continue,
            },
        };
        let (node, seconds) = *clip;
        if actor.playing != name {
            actor.playing = name.to_string();
            transitions.play(&mut player, node, BLEND).set_repeat(RepeatAnimation::Forever);
        }
        if let (Some(phase), Some(animation)) = (phase_of(name, actor.stride), player.animation_mut(node)) {
            animation.pause().seek_to(phase * seconds);
        }
    }
    for cue in cues {
        let rig = &cast.ready[&cue.role];
        let actor =
            Actor { role: cue.role, id: cue.id, player: None, playing: String::new(), stride: cue.stride, gait: default() };
        let actor = commands.spawn((actor, cue.root, Visibility::default(), ChildOf(*floor))).id();
        // Os arquivos olham para -Z, como tudo no jogo.
        commands.spawn((WorldAssetRoot(rig.scene.clone()), ChildOf(actor))).observe(find_player);
    }
}

/// Liga o esqueleto recém-nascido às animações do arquivo dele.
fn find_player(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    cast: Res<Cast>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    mut actors: Query<&mut Actor>,
    players: Query<(), With<AnimationPlayer>>,
    dressed: Query<&MeshMaterial3d<StandardMaterial>>,
    materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for part in children.iter_descendants(ready.entity) {
        let Ok(material) = dressed.get(part) else { continue };
        // A caixa da malha é a da pose de repouso: um braço esticado sairia dela.
        commands.entity(part).insert(NoFrustumCulling);
        // A lanterna sai da cabeça de quem joga: o próprio corpo taparia o facho.
        let is_player = parents
            .get(ready.entity)
            .ok()
            .and_then(|parent| actors.get(parent.parent()).ok())
            .is_some_and(|actor| actor.role == Role::Player);
        if is_player {
            commands.entity(part).insert(NotShadowCaster);
        }
        let Some(material) = materials.get(&material.0) else { continue };
        // As pontas dos fios são finas demais para a sombra.
        if matches!(material.alpha_mode, AlphaMode::Blend) {
            commands.entity(part).insert(NotShadowCaster);
        }
        let pictures = [
            &material.base_color_texture,
            &material.normal_map_texture,
            &material.metallic_roughness_texture,
            &material.emissive_texture,
        ];
        // A figura de quem joga é de 256 px e fica sem suavização, como o arquivo pede.
        if !is_player {
            pictures.into_iter().flatten().for_each(|picture| shrink(picture, &mut images))
        }
    }
    let Ok(parent) = parents.get(ready.entity) else { return };
    let Ok(mut actor) = actors.get_mut(parent.parent()) else { return };
    let Some(rig) = cast.ready.get(&actor.role) else { return };
    let Some(player) = children.iter_descendants(ready.entity).find(|child| players.contains(*child)) else { return };
    commands.entity(player).insert((AnimationGraphHandle(rig.graph.clone()), AnimationTransitions::new()));
    actor.player = Some(player)
}

/// As cópias menores de uma figura, que os arquivos não trazem.
fn shrink(handle: &Handle<Image>, images: &mut Assets<Image>) {
    let Some(image) = images.get(handle).filter(|image| image.texture_descriptor.mip_level_count == 1) else { return };
    let (side, format) = (image.width() as usize, image.texture_descriptor.format);
    let is_square = side == image.height() as usize && side.is_power_of_two();
    let Some(pixels) = image.data.as_ref().filter(|data| is_square && data.len() == side * side * 4) else { return };
    let made = with_mips(pixels.as_chunks::<4>().0.to_vec(), side, format);
    // A figura acabou de ser lida: continua lá.
    let _ = images.insert(handle, made);
}

/// O corpo do gerente feito por código, para quando não há arquivo.
#[derive(Resource)]
pub struct Sculpted {
    body: Body,
    pieces: Vec<Piece>,
    /// O que não muda de uma pose para a outra: a textura e a cor de cada ponto.
    skins: Vec<(Vec<[f32; 2]>, Vec<[f32; 4]>)>,
    shown: Option<Entity>,
    last: f32,
}

impl Sculpted {
    pub fn new(mut body: Body, meshes: &mut Assets<Mesh>) -> Sculpted {
        let mut skins = Vec::new();
        let mut pieces = Vec::new();
        for part in &mut body.parts {
            let mesh =
                std::mem::replace(&mut part.mesh, Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD));
            let uv = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv.clone(),
                _ => Vec::new(),
            };
            let color = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(bevy::mesh::VertexAttributeValues::Float32x4(color)) => color.clone(),
                _ => Vec::new(),
            };
            skins.push((uv, color));
            pieces.push(Piece { look: part.look, mesh: meshes.add(mesh) })
        }
        Sculpted { body, pieces, skins, shown: None, last: 0.0 }
    }

    /// As manchas dos tiros que já o acertaram.
    pub fn stains(&self, foe: &Foe) -> Vec<jogo::Shown> {
        use std::ops::Mul;
        let root = foe.root();
        let wounds = self.body.wounds[jogo::body_of(foe.pose)].into_iter().zip(jogo::STAINS).take(foe.wounds);
        wounds
            .map(|(at, size)| jogo::Shown {
                shape: jogo::Shape::BloodDrop,
                at: root.mul(at).mul(jogo::stretched(jogo::Vec3::ZERO, jogo::v3(size, size * 1.4, 0.03))),
                glow: 1.0,
            })
            .collect()
    }
}

/// Hoje as regras têm um inimigo só; o corpo por código também é um só. Os com arquivo podem ser vários.
pub fn sculpt(
    mut commands: Commands,
    now: Res<Match>,
    cast: Res<Cast>,
    mut him: ResMut<Sculpted>,
    mut paint: ResMut<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    floor: Single<Entity, With<Floor>>,
) {
    let him = &mut *him;
    let foe = jogo::foes(now.office()).into_iter().next().filter(|_| !cast.ready.contains_key(&Role::Manager));
    let Some(foe) = foe else {
        if let Some(gone) = him.shown.take() {
            commands.entity(gone).despawn()
        }
        return;
    };
    let elapsed = now.time();
    let delta = elapsed - him.last;
    let is_new = him.shown.is_none();
    if delta != 0.0 || is_new {
        // Depois de um corte, a pose já vem pronta.
        let steps = if is_new || !(0.0..1.0).contains(&delta) { 20 } else { 1 };
        for _ in 0..steps {
            him.body.living.tick(foe.pose, elapsed, if steps > 1 { 0.05 } else { delta.min(0.05) })
        }
        him.last = elapsed;
        let posed: Vec<(jogo::Vec3, jogo::Vec3)> = jogo::posed(&him.body.living).collect();
        for ((part, piece), (uv, color)) in him.body.parts.iter().zip(&him.pieces).zip(&him.skins) {
            let at: Vec<Vec3> = part.from.iter().map(|i| vec(posed[usize::from(*i)].0)).collect();
            let normal: Vec<Vec3> = part.from.iter().map(|i| vec(posed[usize::from(*i)].1).normalize_or(Vec3::Y)).collect();
            let tangents = tangents(&at, &normal, uv, &part.indices);
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv.clone())
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color.clone())
                .with_inserted_indices(Indices::U32(part.indices.clone()));
            // A mesma malha com outros pontos. Só falha se ela tiver sido jogada fora, e aqui ela é guardada.
            let _ = meshes.insert(&piece.mesh, mesh);
        }
    }
    let root = placed(foe.root());
    match him.shown {
        Some(shown) => {
            commands.entity(shown).insert(root);
        }
        None => {
            let shown = commands.spawn((root, Visibility::default(), ChildOf(*floor))).id();
            for piece in &him.pieces {
                let part = part_of(&mut commands, shown, piece, 1.0, &mut paint, &mut materials);
                commands.entity(part).insert(NoFrustumCulling);
            }
            him.shown = Some(shown)
        }
    }
}

/// Para as manchas aparecerem junto com o resto do que se mexe.
pub fn stains(him: &Sculpted, cast: &Cast, o: &jogo::Office) -> Vec<jogo::Shown> {
    if cast.ready.contains_key(&Role::Manager) {
        return Vec::new();
    }
    jogo::foes(o).iter().flat_map(|foe| him.stains(foe)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_a_file_of_their_own() {
        let roles = std::iter::once(Role::Manager).chain(jogo::EVERYBODY.into_iter().map(Role::of));
        let mut files: Vec<&str> = roles.map(file_of).collect();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), 5)
    }

    #[test]
    fn what_a_friend_shows_about_him_comes_before_what_they_were_doing() {
        let friend = |manner| jogo::Friend { who: Who::Meeting, pose: None, root: jogo::Transform::IDENTITY, manner };
        assert_eq!(friend_clip(&friend(jogo::Manner::default())), STUCK);
        assert_eq!(friend_clip(&friend(jogo::Manner { hush: 0.9, tell: 0.2, ..default() })), "encolhido");
        assert_eq!(friend_clip(&friend(jogo::Manner { hush: 0.3, ..default() })), STUCK);
        assert_eq!(friend_clip(&friend(jogo::Manner { fright: 1.0, ..default() })), "assustado")
    }

    #[test]
    fn a_step_goes_around_and_a_fall_only_goes_down() {
        assert_eq!(phase_of("andando", 2.5), Some(0.25));
        assert_eq!(phase_of("andando", 4.5), Some(0.25));
        assert!(phase_of(FALL, 1.0).is_some_and(|p| p < 1.0));
        assert_eq!(phase_of("parado", 3.0), None)
    }
}
