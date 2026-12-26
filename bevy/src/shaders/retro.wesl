// A imagem de 240 linhas ampliada até a janela: sem suavizar, com a cor do cômodo, poucos tons com
// pontilhado e as linhas de um tubo, sem curvar a tela.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> tint: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var small: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> hurt: vec4<f32>;

/// Tons por canal, menos um: 5 bits.
const STEPS: f32 = 31.0;

fn encoded(c: vec3<f32>) -> vec3<f32> {
    let low = c * 12.92;
    let high = 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055;
    return select(high, low, c <= vec3(0.0031308));
}

fn decoded(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((c + 0.055) / 1.055, vec3(2.4));
    return select(high, low, c <= vec3(0.04045));
}

/// A matriz de Bayer 4×4, feita da de 2×2: de 0 a 15.
fn bayer(at: vec2<u32>) -> f32 {
    let fine = at & vec2(1u);
    let coarse = (at >> vec2(1u)) & vec2(1u);
    let two = vec2(2u * (fine.x ^ fine.y) + fine.y, 2u * (coarse.x ^ coarse.y) + coarse.y);
    return f32(4u * two.x + two.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let size = textureDimensions(small);
    let at = min(vec2<u32>(in.uv * vec2<f32>(size)), size - 1u);
    var color = encoded(textureLoad(small, at, 0).rgb);
    // Uma cor forte: tinge o que há e levanta o preto com ela.
    let light = dot(color, vec3(0.299, 0.587, 0.114));
    color *= mix(vec3(1.0), tint.rgb, tint.a);
    color += tint.rgb * 0.035 * (1.0 - light);
    // Ferido, a imagem perde parte da cor.
    color = mix(color, vec3(dot(color, vec3(0.299, 0.587, 0.114))), hurt.x);
    // E as bordas escurecem em vermelho.
    let edge = smoothstep(0.3, 0.72, distance(in.uv, vec2(0.5)));
    color = mix(color, color * vec3(0.9, 0.12, 0.1) + vec3(0.16, 0.0, 0.0), edge * hurt.x);
    let threshold = (bayer(at) + 0.5) / 16.0;
    color = floor(clamp(color, vec3(0.0), vec3(1.0)) * STEPS + threshold) / STEPS;
    // A parte de baixo de cada linha, um pouco mais escura.
    let phase = fract(in.uv.y * f32(size.y));
    color *= 1.0 - 0.16 * smoothstep(0.55, 0.8, phase);
    return vec4(decoded(color), 1.0);
}
