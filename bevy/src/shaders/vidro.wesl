// O vidro se desenha depois do quadrado de `facho.wesl`, e apareceria a qualquer distância. Aqui ele some pela
// mesma regra: é o material de sempre, mais transparente longe de quem joga e fora do cone.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

/// Como em `facho.wesl`.
struct Cone {
    apex: vec4<f32>,
    axis: vec4<f32>,
    eyes: vec4<f32>,
    reach: vec4<f32>,
    color: vec4<f32>,
    room: vec4<f32>,
    inside: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> cone: Cone;

fn through(away: f32, start: f32, end: f32) -> f32 {
    return clamp((end - away) / (end - start), 0.0, 1.0);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var input = pbr_input_from_standard_material(in, is_front);
    input.material.base_color = alpha_discard(input.material.flags, input.material.alpha_cutoff, input.material.base_color);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(input, apply_pbr_lighting(input));
    let at = in.world_position.xyz;
    var dark = through(distance(at, cone.eyes.xyz), cone.reach.x, cone.reach.y);
    if all(at.xz >= cone.room.xy) && all(at.xz <= cone.room.zw) && at.y <= cone.inside.y {
        dark = max(dark, cone.inside.x);
    }
    let lit = through(distance(at, view.world_position), cone.reach.z, cone.reach.w);
    let aimed = smoothstep(cone.axis.w, cone.apex.w, dot(normalize(at - cone.apex.xyz), cone.axis.xyz));
    let cover = (1.0 - min(dark, lit) / max(lit, 0.0001)) * (1.0 - aimed * cone.eyes.w);
    out.color.a *= 1.0 - clamp(cover, 0.0, 1.0);
    return out;
}
