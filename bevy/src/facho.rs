//! A névoa só abre para onde a lanterna aponta. A do Bevy é a mesma para todos os lados: ela vai até onde o
//! facho leva, e um quadrado na tela toda fecha de novo o que ficou fora do cone.

use crate::camera::{Eyes, sight};
use crate::materiais::vec;
use crate::partida::Match;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::PrimitiveTopology;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// O quanto o cone da névoa começa e acaba, em relação ao da luz: a borda é macia.
const SOFT: (f32, f32) = (0.85, 1.25);
/// A ponta dele fica um pouco atrás dos olhos, para o chão ao pé de quem olha contar como dentro.
const BEHIND: f32 = 0.6;

#[derive(Clone, Copy, ShaderType, Default)]
struct Cone {
    apex: Vec4,
    axis: Vec4,
    reach: Vec4,
    color: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Mask {
    #[uniform(0)]
    cone: Cone,
}

impl Material for Mask {
    fn vertex_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/facho.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/facho.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Antes de tudo o que é transparente: a poeira e o vidro vêm por cima.
    fn depth_bias(&self) -> f32 {
        -1.0e6
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub struct FachoPlugin;

impl Plugin for FachoPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/facho.wesl");
        app.add_plugins(MaterialPlugin::<Mask>::default()).add_systems(Startup, raise);
    }
}

fn raise(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut masks: ResMut<Assets<Mask>>) {
    if crate::camera::is_off("facho") {
        return;
    }
    // Um triângulo que cobre a tela.
    let corners = vec![[-1.0_f32, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]];
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(masks.add(Mask { cone: Cone::default() })),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// Depois de `camera::look`, que diz até onde a névoa vai.
pub fn aim(
    now: Res<Match>,
    fog: Single<(&Transform, &DistanceFog), With<Eyes>>,
    mut quad: Single<(&MeshMaterial3d<Mask>, &mut Visibility)>,
    mut masks: ResMut<Assets<Mask>>,
) {
    let camera = &now.camera;
    let (lens, fog) = *fog;
    let is_lit = camera.torch > 0.0;
    *quad.1 = if is_lit { Visibility::Inherited } else { Visibility::Hidden };
    let FogFalloff::Linear { start, end } = fog.falloff else { return };
    let Some(mut mask) = masks.get_mut(&quad.0.0) else { return };
    let office = now.office();
    let (eye, ahead) = (vec(camera.eye), vec(camera.ahead()));
    let behind = lens.translation.distance(eye);
    let (clear, blind) = sight(false, office.player.battery.is_empty(), office.fire.is_some());
    let thick = 1.0 - 0.35 * now.smoke();
    let half = crate::luzes::half_angle(camera);
    mask.cone = Cone {
        apex: (eye - ahead * BEHIND).extend((half * SOFT.0).cos()),
        axis: ahead.extend((half * SOFT.1).cos()),
        reach: Vec4::new(behind + clear, behind + blind * thick, start, end),
        color: fog.color.to_linear().to_vec4(),
    }
}
