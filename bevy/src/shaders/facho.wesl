// A névoa da câmera se conta da lente, que anda atrás de quem joga e acima: perto dela ainda se veria forro e
// móvel longe dele. Aqui o que está fora do cone, ou tudo sem a lanterna, fecha a poucos metros de quem joga:
// um quadrado na tela toda, da cor da névoa, pela profundidade de cada ponto. O que dá luz continua um ponto
// fraco, sem mostrar o que está em volta.

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::{position_ndc_to_world, frag_coord_to_ndc};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;
@if(DEFERRED_PREPASS)
import bevy_pbr::render::mesh_view_bindings::deferred_prepass_texture;
@if(DEFERRED_PREPASS)
import bevy_pbr::render::rgb9e5::rgb9e5_to_vec3_;

struct Cone {
    /// A ponta, e o cosseno de onde começa a borda.
    apex: vec4<f32>,
    /// Para onde aponta, e o cosseno de onde ela acaba.
    axis: vec4<f32>,
    /// Os olhos de quem joga, e 1 com a lanterna acesa.
    eyes: vec4<f32>,
    /// Começo e fim do escuro, contados dos olhos, e da névoa que a câmera já pôs, contados da lente.
    reach: vec4<f32>,
    color: vec4<f32>,
    /// A sala do plano fixo: de x e z até x e z.
    room: vec4<f32>,
    /// Quanto se vê dentro dela, e até que altura vai. Zero: não há sala.
    inside: vec4<f32>,
    /// A placa da saída e o botão do elevador: onde, e até onde a parede em volta aparece.
    guides: array<vec4<f32>, 2>,
    guide_colors: array<vec4<f32>, 2>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cone: Cone;

/// Quanto um ponto precisa emitir para se ver no escuro, e quanto dele sobra. A noite nas janelas fica abaixo.
const GLOWS: vec2<f32> = vec2(0.35, 0.9);
const LEFT: f32 = 0.45;
/// A claridade de olhos acostumados, em volta de quem joga: a cor de cada coisa vezes isto, sem direção nem
/// brilho. Nada preso ao corpo ilumina.
const ADAPTED: f32 = 0.028;
/// No escuro os olhos quase não veem cor: o quanto dela fica.
const HUE: f32 = 0.5;
/// Para baixo, a borda desce mais: o que está abaixo do facho conta como se estivesse mais perto dele. Só para
/// baixo, e o cone não alarga. Sem isso, o chão acenderia num corte reto a uns metros.
const BELOW: f32 = 0.6;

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
    var seen = 0.0;
    // A luz das guias, no que a névoa da câmera e o escuro tapariam: de perto vale só a de verdade.
    var guided = vec3(0.0);
    @if(DEPTH_PREPASS)
    {
        let ndc = frag_coord_to_ndc(clip);
        // Sem nada no ponto, a profundidade é zero: muito longe.
        let at = position_ndc_to_world(vec3(ndc.xy, max(prepass_depth(clip, 0u), 0.00001)));
        var dark = through(distance(at, cone.eyes.xyz), cone.reach.x, cone.reach.y);
        // No plano fixo vê-se a sala até as paredes, bem escura; nada além delas.
        if all(at.xz >= cone.room.xy) && all(at.xz <= cone.room.zw) && at.y <= cone.inside.y {
            dark = max(dark, cone.inside.x);
        }
        let lit = through(distance(at, view.world_position), cone.reach.z, cone.reach.w);
        seen = through(distance(at, cone.eyes.xyz), cone.reach.x, cone.reach.y);
        if all(at.xz >= cone.room.xy) && all(at.xz <= cone.room.zw) && at.y <= cone.inside.y {
            seen = max(seen, cone.inside.x);
        }
        let toward = at - cone.apex.xyz;
        let up = normalize(vec3(0.0, 1.0, 0.0) - cone.axis.xyz * cone.axis.y);
        let rise = dot(toward, up);
        let way = normalize(toward - up * min(rise, 0.0) * (1.0 - BELOW));
        let aimed = smoothstep(cone.axis.w, cone.apex.w, dot(way, cone.axis.xyz));
        // Nunca abre mais do que a câmera já abriu.
        alpha = (1.0 - min(dark, lit) / max(lit, 0.0001)) * (1.0 - aimed * cone.eyes.w);
        // Onde não há nada desenhado apareceria o fundo, que não leva névoa: uma chapa azulada ao longe.
        if prepass_depth(clip, 0u) == 0.0 {
            alpha = 1.0;
        }
        let hidden = 1.0 - lit * (1.0 - alpha);
        for (var i = 0; i < 2; i++) {
            let from_guide = at - cone.guides[i].xyz;
            let fall = max(1.0 - length(from_guide) / cone.guides[i].w, 0.0);
            // Só do lado de cá da parede.
            guided += cone.guide_colors[i].rgb * fall * fall * step(-0.3, from_guide.x) * hidden;
        }
    }
    var adapted = vec3(0.0);
    @if(DEFERRED_PREPASS)
    {
        let stored = textureLoad(deferred_prepass_texture, vec2<i32>(clip.xy), 0);
        // A cor da coisa, como o passe adiado a guarda.
        let paint = vec3(f32(stored.r & 0xFFu), f32((stored.r >> 8u) & 0xFFu), f32((stored.r >> 16u) & 0xFFu)) / 255.0;
        let own = pow(paint, vec3(2.2));
        adapted = mix(vec3(dot(own, vec3(0.3, 0.59, 0.11))), own, HUE) * ADAPTED * seen;
        let emitted = rgb9e5_to_vec3_(stored.g);
        adapted += own * guided + min(emitted, vec3(1.0)) * guided;
        alpha *= 1.0 - LEFT * smoothstep(GLOWS.x, GLOWS.y, max(emitted.r, max(emitted.g, emitted.b)));
    }
    alpha = clamp(alpha, 0.0, 1.0);
    // Cor já multiplicada: o escuro cobre, e a claridade se soma.
    return vec4(cone.color.rgb * alpha + adapted, alpha);
}
