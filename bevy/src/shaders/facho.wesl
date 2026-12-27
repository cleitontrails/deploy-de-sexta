// A névoa da câmera está aberta até onde a lanterna leva. Aqui o que está fora do cone volta à névoa de quem
// está sem ela: um quadrado na tela toda, da cor da névoa, pela profundidade de cada ponto.

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::{position_ndc_to_world, frag_coord_to_ndc};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct Cone {
    /// A ponta, e o cosseno de onde começa a borda.
    apex: vec4<f32>,
    /// Para onde aponta, e o cosseno de onde ela acaba.
    axis: vec4<f32>,
    /// Começo e fim da névoa sem a lanterna, e com ela.
    reach: vec4<f32>,
    color: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cone: Cone;

@vertex
fn vertex(@location(0) corner: vec3<f32>) -> @builtin(position) vec4<f32> {
    return vec4(corner.xy, 1.0, 1.0);
}

/// Quanto passa de uma névoa que cresce em linha reta.
fn through(away: f32, start: f32, end: f32) -> f32 {
    return clamp((end - away) / (end - start), 0.0, 1.0);
}

@fragment
fn fragment(@builtin(position) clip: vec4<f32>) -> @location(0) vec4<f32> {
    var alpha = 0.0;
    @if(DEPTH_PREPASS)
    {
        let ndc = frag_coord_to_ndc(clip);
        // Sem nada no ponto, a profundidade é zero: muito longe.
        let at = position_ndc_to_world(vec3(ndc.xy, max(prepass_depth(clip, 0u), 0.00001)));
        let away = distance(at, view.world_position);
        let dark = through(away, cone.reach.x, cone.reach.y);
        let lit = through(away, cone.reach.z, cone.reach.w);
        let inside = smoothstep(cone.axis.w, cone.apex.w, dot(normalize(at - cone.apex.xyz), cone.axis.xyz));
        alpha = (1.0 - dark / max(lit, 0.0001)) * (1.0 - inside) * step(dark, lit);
    }
    return vec4(cone.color.rgb, clamp(alpha, 0.0, 1.0));
}
