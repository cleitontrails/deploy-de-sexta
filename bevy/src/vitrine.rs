//! Tudo o que se mexe, aparece ou some: a lista do núcleo, comparada com o que já está no mundo.

use crate::andar::{Floor, Models, Piece, part_of};
use crate::camera::{Eyes, View};
use crate::materiais::{Paint, placed, vec};
use crate::partida::Match;
use crate::personagens::{Cast, Sculpted, stains};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Shape, Shown};

/// Um modelo no mundo.
struct Placed {
    at: jogo::Transform,
    glow: f32,
    shaded: bool,
    root: Entity,
    parts: Vec<Entity>,
}

#[derive(Resource, Default)]
pub struct Showcase {
    /// Pelo modelo e pela vez em que ele aparece na lista.
    placed: HashMap<(Shape, usize), Placed>,
    held: HashMap<(Shape, usize), Placed>,
    /// A pistola na mão de quem joga, na terceira pessoa.
    armed: HashMap<(Shape, usize), Placed>,
    scene: jogo::Scene,
}

/// Compara a lista com o mundo, sob uma entidade.
struct Dresser<'a, 'w, 's> {
    /// O que está na mão, com a lanterna acesa.
    shaded: bool,
    commands: &'a mut Commands<'w, 's>,
    models: &'a Models,
    paint: &'a mut Paint,
    materials: &'a mut Assets<StandardMaterial>,
}

impl Dresser<'_, '_, '_> {
    fn show(&mut self, before: &mut HashMap<(Shape, usize), Placed>, parent: Entity, all: &[Shown], in_hand: bool) {
        let mut times: HashMap<Shape, usize> = HashMap::default();
        let mut now = HashMap::default();
        for one in all {
            let turn = times.entry(one.shape).or_default();
            let key = (one.shape, *turn);
            *turn += 1;
            let Some(model) = self.models.0.get(&one.shape) else { continue };
            let placed = match before.remove(&key) {
                Some(known) => self.change(known, one, model),
                None => self.spawn(parent, one, model, in_hand),
            };
            now.insert(key, placed);
        }
        for gone in before.drain().map(|(_, gone)| gone) {
            self.commands.entity(gone.root).despawn()
        }
        *before = now
    }

    fn change(&mut self, mut known: Placed, one: &Shown, model: &[Piece]) -> Placed {
        if known.at != one.at {
            self.commands.entity(known.root).insert(placed(one.at));
            known.at = one.at
        }
        if known.glow != one.glow || known.shaded != self.shaded {
            for (part, piece) in known.parts.iter().zip(model) {
                let look = self.paint.material(piece.look.times(one.glow).shaded(self.shaded), self.materials);
                self.commands.entity(*part).insert(MeshMaterial3d(look));
            }
            known.glow = one.glow;
            known.shaded = self.shaded
        }
        known
    }

    fn spawn(&mut self, parent: Entity, one: &Shown, model: &[Piece], in_hand: bool) -> Placed {
        let root = self.commands.spawn((placed(one.at), Visibility::default(), ChildOf(parent))).id();
        let parts: Vec<Entity> =
            model.iter().map(|piece| part_of(self.commands, root, piece, one.glow, self.paint, self.materials)).collect();
        if in_hand {
            // A lanterna está ao lado da mão: a sombra dela taparia metade da imagem.
            for part in &parts {
                self.commands.entity(*part).insert((NotShadowCaster, NoFrustumCulling));
            }
        }
        Placed { at: one.at, glow: one.glow, shaded: false, root, parts }
    }
}

/// Os papéis do chão, que quem passa correndo levanta. Não mudam nenhuma regra.
#[derive(Resource)]
pub struct Papers {
    pub all: Vec<jogo::Paper>,
    /// Do último quadro: a hora, e onde estavam o jogador e os inimigos.
    last: (f32, Vec<jogo::Vec3>),
}

impl Default for Papers {
    fn default() -> Papers {
        Papers { all: jogo::scattered_papers(), last: (0.0, Vec::new()) }
    }
}

pub fn blow_papers(now: Res<Match>, mut papers: ResMut<Papers>) {
    let o = now.office();
    let places: Vec<jogo::Vec3> = std::iter::once(o.player.at).chain(jogo::foes(o).iter().map(|foe| foe.pose.at)).collect();
    let delta = o.elapsed - papers.last.0;
    if delta == 0.0 {
        return;
    }
    let is_new = !(0.0..1.0).contains(&delta);
    if is_new {
        papers.all = jogo::scattered_papers()
    }
    let walkers: Vec<(jogo::Vec3, jogo::Vec3)> = places
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let speed = papers.last.1.get(i).map_or(Vec3::ZERO, |before| (vec(*at) - vec(*before)) / delta.max(0.001));
            // Quem foi posto em outro lugar não correu até lá.
            let speed = if is_new || speed.length() > 9.0 { Vec3::ZERO } else { speed };
            (*at, jogo::v3(speed.x, speed.y, speed.z))
        })
        .collect();
    for paper in &mut papers.all {
        paper.tick(&walkers, o.elapsed, delta.clamp(0.0, 0.05))
    }
    papers.last = (o.elapsed, places)
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    chase: Res<crate::terceira::Chase>,
    mut commands: Commands,
    now: Res<Match>,
    papers: Res<Papers>,
    models: Res<Models>,
    cast: Res<Cast>,
    him: Res<Sculpted>,
    view: Res<View>,
    mut paint: ResMut<Paint>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut showcase: ResMut<Showcase>,
    floor: Single<Entity, With<Floor>>,
    eyes: Single<Entity, With<Eyes>>,
    hands: Query<(&Name, &GlobalTransform)>,
) {
    let showcase = &mut *showcase;
    let o = now.office();
    let mut all = jogo::shown(o, &mut showcase.scene, &papers.all);
    // A espuma do extintor é desenhada com a fumaça.
    all.retain(|one| one.shape != Shape::Puff);
    all.extend(stains(&him, &cast, o));
    let mut armed = Vec::new();
    // Em terceira pessoa a pistola vai na mão direita de quem joga: erguida ao mirar, baixa ao lado.
    if chase.active
        && o.showdown.holds_gun()
        && let Some((_, hand)) = hands.iter().find(|(name, _)| name.as_str() == "hand_r" && o.player.spot.is_none())
    {
        let ahead = jogo::forward_of(o.player.yaw);
        let reach = if o.player.aiming { 0.09 } else { 0.03 };
        let at = hand.translation() + Vec3::new(ahead.x, 0.0, ahead.z) * reach;
        let turn = jogo::v3(if o.player.aiming { 0.0 } else { -70.0 }, o.player.yaw.to_degrees(), 0.0);
        armed.push(jogo::Shown { shape: Shape::Gun, at: jogo::placed(jogo::v3(at.x, at.y, at.z), turn), glow: 1.0 });
    }
    let mut dresser =
        Dresser { shaded: false, commands: &mut commands, models: &models, paint: &mut paint, materials: &mut materials };
    dresser.show(&mut showcase.placed, *floor, &all, false);
    let held = if now.session.screen == jogo::Screen::Title { Vec::new() } else { jogo::held(o, view.0) };
    // O fogo a um passo queima a imagem do mesmo jeito que a lanterna ao lado.
    let near_fire = o
        .fire
        .as_ref()
        .is_some_and(|fire| fire.nearest_flames(o.player.at).is_some_and(|at| jogo::flat_distance(at, o.player.at) < 3.5));
    dresser.shaded = now.camera.torch > 0.15 || near_fire;
    let held = if chase.active { Vec::new() } else { held };
    // Sempre sombreada: ela está quase encostada na lanterna.
    let shaded = std::mem::replace(&mut dresser.shaded, true);
    dresser.show(&mut showcase.armed, *floor, &armed, true);
    dresser.shaded = shaded;
    dresser.show(&mut showcase.held, *eyes, &held, true)
}

/// Os textos dos quadros, monitores e telas.
#[derive(Resource, Default)]
pub struct Boards {
    state: Option<[usize; 4]>,
    /// O texto de cada quadro e a entidade que o mostra.
    shown: Vec<(String, Option<Entity>)>,
}

pub fn write_boards(
    mut commands: Commands,
    now: Res<Match>,
    fonts: Res<crate::interface::Letters>,
    mut boards: ResMut<Boards>,
    mut paint: ResMut<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    floor: Single<Entity, With<Floor>>,
) {
    let o = now.office();
    let state = o.board_state();
    if boards.state == Some(state) {
        return;
    }
    boards.state = Some(state);
    for (i, board) in o.boards().into_iter().enumerate() {
        if boards.shown.len() <= i {
            boards.shown.push((String::new(), None))
        }
        let (text, entity) = &mut boards.shown[i];
        if *text == board.text {
            continue;
        }
        if let Some(old) = entity.take() {
            commands.entity(old).despawn()
        }
        text.clone_from(&board.text);
        if board.text.is_empty() {
            continue;
        }
        let mut written = jogo::Mesh::default();
        written.write(&fonts.font, &board.text, board.how);
        if written.indices.is_empty() {
            continue;
        }
        let root = commands.spawn((Transform::IDENTITY, Visibility::default(), ChildOf(*floor))).id();
        for part in crate::materiais::cut(&written) {
            let piece = Piece { look: part.look, mesh: meshes.add(part.mesh) };
            part_of(&mut commands, root, &piece, 1.0, &mut paint, &mut materials);
        }
        *entity = Some(root)
    }
}
