//! Os olhos: câmera, névoa, cor e os efeitos da imagem inteira.

use crate::materiais::vec;
use crate::partida::Match;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::asset::embedded_asset;
use bevy::camera::{Exposure, Hdr, PerspectiveProjection, RenderTarget, ShadowLodOrigin};
use bevy::core_pipeline::Core3dSystems;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::tonemapping::{Tonemapping, tonemapping};
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::light::{FogVolume, ShadowFilteringMethod, VolumetricFog};
use bevy::pbr::{ContactShadows, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceReflections};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, Vignette};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::render::view::{ColorGrading, ColorGradingGlobal};
use bevy::shader::ShaderRef;

/// Com esta exposição, uma vela vale um na conta da cor: as forças das luzes são as do jogo, convertidas.
pub const PLAIN_EXPOSURE: f32 = -0.263_034_4;
pub const FIELD_OF_VIEW: f32 = 72.0;
/// Tamanho da caixa de poeira em volta de quem olha.
const DUST_BOX: Vec3 = Vec3::new(20.0, 3.0, 20.0);
pub const COLD: LinearRgba = LinearRgba::rgb(0.0014, 0.0021, 0.0025);
pub const SMOKY: LinearRgba = LinearRgba::rgb(0.030, 0.011, 0.005);

/// A câmera de quem joga.
#[derive(Component)]
pub struct Eyes;

/// Para onde vai a imagem. `None` é a janela.
#[derive(Resource, Default, Clone)]
pub struct Onto(pub Option<Handle<Image>>);

/// O último passo da imagem: grão de filme, o vermelho do perigo e o ar quente que treme.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Film {
    pub danger: f32,
    pub smoke: f32,
    pub time: f32,
    /// Quanto a lanterna clareia as bordas.
    pub lit: f32,
}

impl FullscreenMaterial for Film {
    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/filme.wesl".into()
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }
}

pub struct EyesPlugin;

impl Plugin for EyesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/filme.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Film>::default()).init_resource::<Onto>().add_systems(Startup, raise);
    }
}

/// `DEPLOY_SEM=ssr,ssao,taa,nevoa,contato,final,adiado` desliga partes, para ver o que cada uma faz e custa.
pub fn is_off(part: &str) -> bool {
    std::env::var("DEPLOY_SEM").is_ok_and(|all| all.split(',').any(|name| name == part))
}

pub fn raise(mut commands: Commands, mut images: ResMut<Assets<Image>>, onto: Res<Onto>) {
    let projection = PerspectiveProjection { fov: FIELD_OF_VIEW.to_radians(), near: 0.04, far: 60.0, ..default() };
    let mut eyes = commands.spawn((
        Eyes,
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Projection::Perspective(projection),
        Exposure { ev100: PLAIN_EXPOSURE },
        Tonemapping::TonyMcMapface,
        ColorGrading { global: ColorGradingGlobal { exposure: 1.0, post_saturation: 1.12, ..default() }, ..default() },
        ShadowFilteringMethod::Temporal,
        ShadowLodOrigin,
        DistanceFog::default(),
        Visibility::default(),
    ));
    if !is_off("taa") {
        eyes.insert(TemporalAntiAliasing::default());
    }
    if !is_off("ssao") {
        eyes.insert(ScreenSpaceAmbientOcclusion::default());
    }
    if !is_off("ssr") && !is_off("adiado") {
        eyes.insert(ScreenSpaceReflections {
            max_perceptual_roughness: 0.62..0.75,
            linear_steps: 24,
            edge_fadeout: 0.0..0.12,
            ..default()
        });
    }
    if !is_off("contato") {
        eyes.insert(ContactShadows::default());
    }
    if !is_off("nevoa") {
        eyes.insert(VolumetricFog { ambient_intensity: 0.0, step_count: 48, jitter: 0.25, ..default() });
    }
    if !is_off("final") {
        eyes.insert((
            Bloom { intensity: 0.12, ..Bloom::NATURAL },
            Vignette { intensity: 0.55, ..default() },
            ChromaticAberration { intensity: 0.006, ..default() },
            Film::default(),
        ));
    }
    if let Some(target) = &onto.0 {
        eyes.insert(RenderTarget::Image(target.clone().into()));
    }
    commands.spawn((
        FogVolume {
            density_texture: Some(images.add(crate::ar::cloud_picture())),
            scattering_asymmetry: 0.3,
            absorption: 0.05,
            scattering: 0.3,
            ..default()
        },
        Transform::from_scale(DUST_BOX),
    ));
}

#[allow(clippy::type_complexity)]
pub fn look(
    now: Res<Match>,
    eyes: Single<(&mut Transform, &mut DistanceFog, Option<&mut Film>, Option<&mut TemporalAntiAliasing>), With<Eyes>>,
    air: Single<(&mut Transform, &mut FogVolume), Without<Eyes>>,
) {
    let (mut at, mut fog, film, taa) = eyes.into_inner();
    let (eye, ahead, smoke) = (vec(now.camera.eye), vec(now.camera.ahead()), now.smoke());
    // Depois de um corte, o quadro anterior não diz nada sobre este.
    if at.translation.distance(eye) > 1.0
        && let Some(mut taa) = taa
    {
        taa.reset = true
    }
    *at = Transform::from_translation(eye).looking_to(ahead, Vec3::Y);
    fog.color = COLD.mix(&SMOKY, smoke).into();
    fog.falloff = FogFalloff::ExponentialSquared { density: 0.105 + 0.08 * smoke };
    if let Some(mut film) = film {
        *film = Film { danger: now.danger, smoke, time: now.time().rem_euclid(997.0), lit: (now.camera.torch).clamp(0.0, 1.0) }
    }
    let (mut place, mut dust) = air.into_inner();
    // A caixa anda com quem olha; a poeira fica onde estava, fora o vento.
    let middle = Vec3::new(eye.x, 1.4, eye.z);
    *place = Transform::from_translation(middle).with_scale(DUST_BOX);
    let wind = Vec3::new(0.013, -0.006, 0.009) * now.time();
    dust.density_texture_offset = (middle + wind * 4.0) / DUST_BOX;
    dust.density_factor = 0.05 + 0.25 * smoke
}
