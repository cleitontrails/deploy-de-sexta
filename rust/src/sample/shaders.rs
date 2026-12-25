//! The programs of the samples. One text for all of them: each look turns parts of it on.

use super::Style;
use crate::prelude::*;
use std::ffi::CString;

const HEAD: &str = "#version 330 core\n";

/// The lamps of the floor, with the formula of the game.
const LAMPS: &str = "
uniform vec4 u_light_at[8];
uniform vec4 u_light_color[8];
uniform float u_light_count;
float falloff(float d, float reach, float decay) {
    float n = d / reach;
    n *= n;
    n *= n;
    n = max(1.0 - n, 0.0);
    return n * n * pow(max(d, 0.0001), -decay);
}
";

/// The powers of 2.2 and of 1/2.2, within 2%.
const COLOURS: &str = "
vec3 to_light(vec3 c) {
    return c * (c * (c * 0.305306 + 0.682171) + 0.012523);
}
vec3 to_screen(vec3 c) {
    vec3 root = sqrt(c);
    return 1.038 * root + 0.0587 * sqrt(root) - 0.0967 * c;
}
";

/// The cone of the flashlight, without the dark ring of the game in the smooth looks.
const TORCH: &str = "
uniform vec4 u_torch_at;
uniform vec3 u_torch_axis;
uniform vec2 u_torch_shape;
uniform float u_lit;
uniform vec4 u_shadow_view[4];
uniform sampler2D u_shadow;
const vec3 TORCH = vec3(1.0, 0.82, 0.56);
float torch_cone(float edge) {
    float rim = (1.0 - edge) / (1.0 - u_torch_shape.y);
    float ring = (rim - 0.4) * 9.0;
    return 0.75 * exp(-rim * 6.0) + 0.42 * (1.0 - smoothstep(mix(0.3, 0.42, u_lit), 1.0, rim)) - 0.045 * exp(-ring * ring);
}
float torch_fall(float d) {
    return pow(max(1.0 - d / u_torch_shape.x, 0.0), 1.4) * mix(1.5 / (0.62 + d * 0.3), 3.0 / (1.0 + d * 0.2), u_lit);
}
vec3 in_torch(vec3 p) {
    vec4 clip = mat4(u_shadow_view[0], u_shadow_view[1], u_shadow_view[2], u_shadow_view[3]) * vec4(p, 1.0);
    return clip.xyz / clip.w * 0.5 + 0.5;
}
";

const SURFACE_VERTEX: &str = "
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec4 a_albedo;
layout(location = 4) in vec3 a_glow;
uniform vec4 u_view[4];
uniform vec4 u_model[4];
uniform vec3 u_eye;
out vec2 v_uv;
out vec3 v_pos;
out vec3 v_normal;
out vec3 v_albedo;
out vec3 v_glow;
flat out int v_kind;
#ifdef LAMPS_AT_CORNERS
out vec3 v_lamps;
#endif
void main() {
    vec4 world = mat4(u_model[0], u_model[1], u_model[2], u_model[3]) * vec4(a_pos, 1.0);
    // Letters and screens count as a little nearer than the wall they are on.
    float gap = a_albedo.w > 299.5 && a_albedo.w < 399.5 ? 0.02 : (a_albedo.w > 199.5 && a_albedo.w < 299.5 ? 0.01 : 0.0);
    gl_Position = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * vec4(world.xyz + normalize(u_eye - world.xyz) * gap, 1.0);
    v_uv = a_uv;
    v_pos = world.xyz;
    v_normal = mat3(u_model[0].xyz, u_model[1].xyz, u_model[2].xyz) * a_normal;
    v_albedo = a_albedo.rgb;
    v_glow = a_glow;
    v_kind = int(a_albedo.w + 0.5);
#ifdef LAMPS_AT_CORNERS
    vec3 normal = normalize(v_normal);
    v_lamps = vec3(0.0);
    int count = v_kind < 200 ? int(u_light_count) : 0;
    for (int i = 0; i < count; i++) {
        vec3 to = u_light_at[i].xyz - v_pos;
        float d = length(to);
        if (d < u_light_at[i].w) {
            // What leans away from the lamp still gets a little: there is light coming back from the walls.
            float facing = max(dot(normal, to / d) * 0.86 + 0.14, 0.0);
            v_lamps += u_light_color[i].rgb * facing * falloff(d, u_light_at[i].w, u_light_color[i].a);
        }
    }
#endif
}
";

const SURFACE_FRAGMENT: &str = "
in vec2 v_uv;
in vec3 v_pos;
in vec3 v_normal;
in vec3 v_albedo;
in vec3 v_glow;
flat in int v_kind;
#ifdef LAMPS_AT_CORNERS
in vec3 v_lamps;
#endif
out vec4 o_color;
uniform sampler2DArray u_atlas;
uniform vec3 u_eye;
uniform float u_glow;
uniform float u_smoke;
uniform vec4 u_him;
uniform vec4 u_size;       // Of the picture, and 1 while the mirror of the floor is drawn.
#ifdef MIRROR
uniform sampler2D u_mirror;
#endif
#ifdef LAMP_SHADOW
uniform vec4 u_caster;     // The lamp that casts a shadow; 0 when there is none.
uniform vec4 u_caster_view[4];
uniform sampler2D u_caster_depth;
#endif
vec3 in_fog(vec3 color, float distance_) {
    float smoke = u_smoke * smoothstep(0.6, 3.0, v_pos.y);
    float near = mix(1.2, 2.0, u_lit) - smoke * 0.6;
    float far = mix(13.0, 17.0, u_lit) - smoke * 5.0;
    float fog = pow(smoothstep(near, far, distance_), 0.8) * 0.94;
    return mix(color, mix(FOG, vec3(0.030, 0.011, 0.005), u_smoke), fog);
}
#ifdef BUMP
// The dark of the paint is deep and the light is high: the slope between neighbours leans the surface.
vec3 in_relief(vec3 normal, float height, float distance_) {
    vec3 across = dFdx(v_pos);
    vec3 down = dFdy(v_pos);
    vec3 r1 = cross(down, normal);
    vec3 r2 = cross(normal, across);
    float det = dot(across, r1);
    vec3 slope = sign(det) * (dFdx(height) * r1 + dFdy(height) * r2);
    return normalize(max(abs(det), 1e-9) * normal - slope * BUMP / (1.0 + distance_ * 0.35));
}
#endif
// Soft edges: the depth is read in several places around the point.
float torch_reaches(vec3 normal, vec3 to) {
    vec3 at = in_torch(v_pos + normal * 0.02 + to * 0.03);
#if SOFT == 0
    return at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0;
#else
    float open = 0.0;
    float turn = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) * 6.2832;
    float wide = SPREAD;
#ifdef WIDENING
    // The farther from what is in the way, the softer the edge.
    float blocker = 0.0;
    float count = 0.0;
    for (int i = 0; i < 7; i++) {
        float a = turn + float(i) * 2.399963;
        float z = texture(u_shadow, at.xy + vec2(cos(a), sin(a)) * sqrt((float(i) + 0.5) / 7.0) * 0.012).r;
        if (z < at.z) { blocker += z; count += 1.0; }
    }
    if (count == 0.0) return 1.0;
    // Depths grow as 1 / distance: back to metres.
    float metres = 1.0 / (1.0001 - at.z);
    float hidden = 1.0 / (1.0001 - blocker / count);
    wide = clamp(SPREAD * 0.35 + (metres - hidden) / metres * 0.022, SPREAD * 0.35, 0.013);
#endif
    for (int i = 0; i < SOFT; i++) {
        float a = turn + float(i) * 2.399963;
        vec2 off = vec2(cos(a), sin(a)) * sqrt((float(i) + 0.5) / float(SOFT)) * wide;
        open += at.z > texture(u_shadow, at.xy + off).r ? 0.0 : 1.0;
    }
    return open / float(SOFT);
#endif
}
#ifdef LAMP_SHADOW
float lamp_reaches(vec3 normal, vec3 to) {
    vec4 clip = mat4(u_caster_view[0], u_caster_view[1], u_caster_view[2], u_caster_view[3]) * vec4(v_pos + normal * 0.03 + to * 0.04, 1.0);
    if (clip.w < 0.1) return 1.0;
    vec3 at = clip.xyz / clip.w * 0.5 + 0.5;
    vec2 edge = abs(at.xy - 0.5);
    float outside = smoothstep(0.42, 0.5, max(edge.x, edge.y));
    float open = 0.0;
    float turn = fract(sin(dot(gl_FragCoord.xy, vec2(39.346, 11.135))) * 43758.5453) * 6.2832;
    for (int i = 0; i < 5; i++) {
        float a = turn + float(i) * 2.399963;
        vec2 off = vec2(cos(a), sin(a)) * sqrt((float(i) + 0.5) / 5.0) * 0.007;
        open += at.z > texture(u_caster_depth, at.xy + off).r ? 0.0 : 1.0;
    }
    return mix(open / 5.0, 1.0, max(outside, 1.0 - u_caster.w));
}
#endif
void main() {
    int finish = v_kind / 100;
    int tile = v_kind - finish * 100;
    vec4 pixel = texture(u_atlas, vec3(v_uv, float(tile)));
    if (finish == 3) {
        if (pixel.r < 0.5) discard;
        pixel = vec4(1.0);
    }
    vec3 texel = to_light(pixel.rgb);
    float distance_ = length(v_pos - u_eye);
    if (finish == 4) {
        if (pixel.r < 0.2) discard;
        o_color = vec4(to_screen(in_fog(texel * v_glow, distance_)), 1.0);
        return;
    }
    if (finish == 2) {
        float fade = clamp(1.0 - distance_ / 60.0, 0.12, 1.0);
        o_color = vec4(to_screen(texel * v_glow * fade * fade), 1.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 view = (u_eye - v_pos) / distance_;
    float gloss = GLOSS[tile];
    vec3 smooth_ = normal;
#ifdef BUMP
    if (u_size.z < 0.5) normal = in_relief(normal, dot(pixel.rgb, vec3(0.3, 0.59, 0.11)), distance_);
#endif
#ifdef SKIN
    // Light goes a little way through skin, and comes back red.
    vec3 through = SKINS[tile] * vec3(0.34, 0.10, 0.06);
#else
    const vec3 through = vec3(0.0);
#endif
    vec3 light = AMBIENT * (0.65 + 0.35 * normal.y);
    float under = 1.0;
    if (u_him.w > 0.5) {
        vec2 off = v_pos.xz - u_him.xz;
        under = 1.0 - 0.8 * exp(-dot(off, off) * 7.0) * step(v_pos.y, 0.05);
    }
    vec3 shine = vec3(0.0);
#ifdef LAMPS_AT_CORNERS
    light += v_lamps * under;
#else
    int count = int(u_light_count);
    for (int i = 0; i < count; i++) {
        vec3 to = u_light_at[i].xyz - v_pos;
        float d = length(to);
        if (d < u_light_at[i].w) {
            to /= d;
            vec3 lamp = u_light_color[i].rgb * under * falloff(d, u_light_at[i].w, u_light_color[i].a);
            float open = 1.0;
#ifdef LAMP_SHADOW
            vec3 apart = u_light_at[i].xyz - u_caster.xyz;
            if (dot(apart, apart) < 0.0001 && u_caster.w > 0.0) open = lamp_reaches(normal, to);
#endif
            light += lamp * (max(dot(normal, to), 0.0) * 0.86 * open + 0.08 * (dot(normal, to) * 0.5 + 0.5));
            float s2 = max(dot(normal, normalize(to + view)), 0.0);
            s2 *= s2;
            float s8 = s2 * s2 * s2 * s2;
            shine += lamp * open * gloss * (s8 * 0.08 + s8 * s8 * s8 * s8 * 0.5);
        }
    }
#endif
    if (u_torch_at.w > 0.0) {
        vec3 to = u_torch_at.xyz - v_pos;
        float d = length(to);
        to /= d;
        float edge = dot(-to, u_torch_axis);
        if (d < u_torch_shape.x && edge > u_torch_shape.y) {
            // The eye gets used to what is near.
            vec3 beam = TORCH * u_torch_at.w * mix(0.5, 1.0, smoothstep(0.7, 3.2, d)) * torch_cone(edge) * torch_fall(d) * torch_reaches(normal, to);
            float facing = dot(normal, to);
            light += beam * (max((vec3(facing) + through) / (1.0 + through), 0.0) * 0.96 + 0.015);
            float s2 = max(dot(normal, normalize(to + view)), 0.0);
            s2 *= s2;
            float s8 = s2 * s2 * s2 * s2;
            shine += beam * gloss * (s8 * 0.05 + s8 * s8 * s8 * s2 * 0.3);
        }
        // What comes back from wherever the flashlight points at.
        light += TORCH * u_torch_at.w * BOUNCE * exp(-d * 0.42);
    }
    vec3 surface = finish == 1 ? v_albedo : texel * v_albedo;
    vec3 color = surface * light + texel * v_glow * u_glow + shine * (0.25 + texel) * smoothstep(0.0, 0.2, v_albedo.g);
#ifdef MIRROR
    // The varnish and the glaze give back the room, less where they are worn.
    if (smooth_.y > 0.9 && v_pos.y < 0.02 && gloss > 0.4 && u_size.z < 0.5) {
        float flat_ = 1.0 - max(dot(view, smooth_), 0.0);
        float worn = smoothstep(0.02, 0.22, texel.g);
        vec2 at = gl_FragCoord.xy / u_size.xy + (texel.rg - 0.12) * vec2(0.012, 0.03);
        float tall = 0.006 + 0.05 / (1.0 + distance_);
        vec3 seen = to_light(texture(u_mirror, at).rgb) * 0.4 + to_light(texture(u_mirror, at - vec2(0.002, tall)).rgb) * 0.3
            + to_light(texture(u_mirror, at + vec2(0.002, tall)).rgb) * 0.3;
        color += seen * MIRROR * gloss * mix(0.10, 0.85, flat_ * flat_ * flat_) * (0.35 + 0.65 * worn);
    }
#endif
    float alpha = finish == 1 ? pixel.r * 0.8 : 1.0;
    o_color = vec4(to_screen(in_fog(color, distance_)), alpha);
}
";

const POST_VERTEX: &str = "
out vec2 v_at;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
    v_at = at;
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}
";

/// The dust in the air: how much of the flashlight and of the lamps it gives back on the way to each point.
const MIST: &str = "
in vec2 v_at;
out vec4 o_color;
uniform sampler2D u_depth;
uniform sampler2DArray u_clouds;
uniform vec3 u_eye;
uniform vec3 u_ahead;
uniform vec3 u_right;
uniform vec3 u_up;
uniform float u_time;
uniform vec4 u_lamp_at[6];
uniform vec4 u_lamp_color[6];
uniform float u_lamps;
#ifdef LAMP_SHADOW
uniform vec4 u_caster;
uniform vec3 u_caster_color;
uniform vec4 u_caster_view[4];
uniform sampler2D u_caster_depth;
#endif
float dust(vec3 p) {
    vec3 q = p * 0.21 + vec3(u_time * 0.013, -u_time * 0.006, u_time * 0.009);
    float a = texture(u_clouds, vec3(q.xz + q.y * 0.7, CLOUDS)).r;
    float b = texture(u_clouds, vec3(q.xy * 1.9 + q.z * 1.3, CLOUDS)).r;
    return 0.25 + a * b * 2.4;
}
void main() {
    vec2 flat_ = (v_at * 2.0 - 1.0) * vec2(0.968723, 0.726542);
    vec3 ray = u_ahead + u_right * flat_.x + u_up * flat_.y;
    float long_ = length(ray);
    float z = texture(u_depth, v_at).r * 2.0 - 1.0;
    float far = min(2.0 * 0.04 * 60.0 / (60.04 - z * 59.96) * long_, 15.0);
    ray /= long_;
    float shade = 1.0;
#ifdef CORNER_SHADE
    // The corners, where little light arrives: how much of what is around is nearer than it should be.
    vec3 here = u_eye + ray * far;
    vec3 flat_way = normalize(cross(dFdx(here), dFdy(here)));
    float spin = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) * 6.2832;
    float hidden = 0.0;
    if (far < 14.0) {
        for (int i = 0; i < 12; i++) {
            float a = spin + float(i) * 2.399963;
            vec2 off = vec2(cos(a), sin(a) * 1.333) * sqrt((float(i) + 0.5) / 12.0) * min(0.32 / far, 0.12);
            vec2 at = v_at + off;
            vec2 f = (at * 2.0 - 1.0) * vec2(0.968723, 0.726542);
            vec3 other = u_ahead + u_right * f.x + u_up * f.y;
            float zz = texture(u_depth, at).r * 2.0 - 1.0;
            vec3 to = u_eye + other * (2.0 * 0.04 * 60.0 / (60.04 - zz * 59.96)) - here;
            float d = length(to);
            hidden += max(abs(dot(to / max(d, 0.001), flat_way)) - 0.18, 0.0) * step(dot(to, -ray), 1.0) * step(0.0, dot(to, -ray)) * (1.0 - smoothstep(0.2, 0.7, d));
        }
    }
    shade = 1.0 - min(hidden / 12.0 * 1.9, 0.8);
#endif
    vec3 sum = vec3(0.0);
    float start = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))) + u_time * 0.618);
    if (u_torch_at.w > 0.0) {
        float reach = min(far, 9.0);
        float step_ = reach / float(STEPS);
        for (int i = 0; i < STEPS; i++) {
            vec3 p = u_eye + ray * step_ * (float(i) + start);
            vec3 from = p - u_torch_at.xyz;
            float d = length(from);
            float edge = dot(from / d, u_torch_axis);
            if (edge > u_torch_shape.y) {
                vec3 at = in_torch(p);
                float open = at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0;
                // Next to the lens there would be only white.
                sum += TORCH * (open * torch_cone(edge) * torch_fall(d) * u_torch_at.w * dust(p) * step_ * smoothstep(0.1, 1.5, d));
            }
        }
        sum *= TORCH_MIST;
    }
#ifdef LAMP_SHADOW
    // The lamp that casts shadows casts them on the dust too.
    if (u_caster.w > 0.0) {
        float reach = min(far, 8.0);
        float step_ = reach / float(STEPS);
        vec3 shafts = vec3(0.0);
        for (int i = 0; i < STEPS; i++) {
            vec3 p = u_eye + ray * step_ * (float(i) + start);
            vec4 clip = mat4(u_caster_view[0], u_caster_view[1], u_caster_view[2], u_caster_view[3]) * vec4(p, 1.0);
            if (clip.w > 0.1) {
                vec3 at = clip.xyz / clip.w * 0.5 + 0.5;
                if (max(abs(at.x - 0.5), abs(at.y - 0.5)) < 0.5) {
                    float open = at.z > texture(u_caster_depth, at.xy).r ? 0.0 : 1.0;
                    vec3 from = p - u_caster.xyz;
                    float down = -from.y / length(from);
                    shafts += u_caster_color * (open * dust(p) * smoothstep(0.25, 0.9, down) / (0.6 + dot(from, from)) * step_);
                }
            }
        }
        sum += shafts * u_caster.w * LAMP_MIST * 5.0;
    }
#endif
    int count = int(u_lamps);
    float cloud = count > 0 ? dust(u_eye + ray * min(far, 4.0)) : 0.0;
    for (int i = 0; i < count; i++) {
        vec3 q = u_eye - u_lamp_at[i].xyz;
        float b = dot(ray, q);
        float s = inversesqrt(max(dot(q, q) - b * b, 0.01));
        float glow = s * (atan((far + b) * s) - atan(b * s));
        sum += u_lamp_color[i].rgb * glow * cloud * LAMP_MIST;
    }
    o_color = vec4(to_screen(min(sum, vec3(1.0))), shade);
}
";

/// What is bright, in a quarter of the size; then blurred, one direction at a time.
const HALO: &str = "
in vec2 v_at;
out vec4 o_color;
uniform sampler2D u_from;
uniform vec2 u_way;        // 0 takes only what is bright.
uniform vec2 u_pixel;
void main() {
    if (u_way == vec2(0.0)) {
        vec3 a = to_light(texture(u_from, v_at + u_pixel * vec2(-1.0, -1.0)).rgb) + to_light(texture(u_from, v_at + u_pixel * vec2(1.0, -1.0)).rgb)
            + to_light(texture(u_from, v_at + u_pixel * vec2(-1.0, 1.0)).rgb) + to_light(texture(u_from, v_at + u_pixel).rgb);
        a *= 0.25;
        float top = max(a.r, max(a.g, a.b));
        o_color = vec4(to_screen(a * smoothstep(0.12, 0.7, top)), 1.0);
        return;
    }
    vec3 sum = to_light(texture(u_from, v_at).rgb) * 0.227;
    sum += (to_light(texture(u_from, v_at + u_way * 1.385).rgb) + to_light(texture(u_from, v_at - u_way * 1.385).rgb)) * 0.316;
    sum += (to_light(texture(u_from, v_at + u_way * 3.231).rgb) + to_light(texture(u_from, v_at - u_way * 3.231).rgb)) * 0.0703;
    o_color = vec4(to_screen(sum), 1.0);
}
";

const POST: &str = "
in vec2 v_at;
out vec4 o_color;
uniform sampler2D u_scene;
uniform sampler2D u_mist;
uniform sampler2D u_halo;
uniform vec4 u_size;
uniform float u_danger;
uniform float u_time;
uniform float u_lit;
uniform float u_smoke;
float hash(vec3 p) {
    p = fract(p * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}
vec3 scene(vec2 v_at) {
    vec2 px = 1.0 / u_size.xy;
#if EDGES == 1
    // The filter of the televisions: each line takes some of the ones above and below.
    return texture(u_scene, v_at).rgb * 0.56 + texture(u_scene, v_at + vec2(px.x * 0.5, px.y)).rgb * 0.22
        + texture(u_scene, v_at - vec2(px.x * 0.5, px.y)).rgb * 0.22;
#elif EDGES == 2
    // Smooths only where there is a step.
    const vec3 GREY = vec3(0.3, 0.59, 0.11);
    vec3 m = texture(u_scene, v_at).rgb;
    float a = dot(texture(u_scene, v_at + px * vec2(-0.5, -0.5)).rgb, GREY);
    float b = dot(texture(u_scene, v_at + px * vec2(0.5, -0.5)).rgb, GREY);
    float c = dot(texture(u_scene, v_at + px * vec2(-0.5, 0.5)).rgb, GREY);
    float d = dot(texture(u_scene, v_at + px * vec2(0.5, 0.5)).rgb, GREY);
    float low = min(min(a, b), min(c, d));
    float high = max(max(a, b), max(c, d));
    if (high - low < max(0.03, high * 0.14)) return m;
    vec2 way = vec2(-((a + b) - (c + d)), (a + c) - (b + d));
    way = clamp(way / (min(abs(way.x), abs(way.y)) + 0.02), -4.0, 4.0) * px;
    return (texture(u_scene, v_at + way * -0.1667).rgb + texture(u_scene, v_at + way * 0.1667).rgb) * 0.35
        + (texture(u_scene, v_at + way * 0.5).rgb + texture(u_scene, v_at - way * 0.5).rgb) * 0.15;
#else
    return texture(u_scene, v_at).rgb;
#endif
}
void main() {
    vec2 at = v_at;
#ifdef HEAT
    // Hot air bends what is behind it.
    float t = u_time / 24.0;
    at += u_smoke * smoothstep(0.1, 0.6, v_at.y) * 0.0035
        * vec2(sin(v_at.y * 61.0 - t * 7.0) + sin(v_at.y * 23.0 + v_at.x * 31.0 - t * 4.3), cos(v_at.x * 47.0 - t * 5.0) * 0.5);
#endif
    vec3 color = to_light(scene(at));
#ifdef LENS
    // The glass of the camera splits the colours a little, near the edges.
    vec2 off = (v_at - 0.5) * dot(v_at - 0.5, v_at - 0.5) * LENS;
    color.r = to_light(texture(u_scene, at + off).rgb).r;
    color.b = to_light(texture(u_scene, at - off).rgb).b;
#endif
#ifdef MISTY
    // Four at a time: between two of them there are no steps.
    vec2 gap = 1.0 / vec2(textureSize(u_mist, 0));
    vec3 mist = (to_light(texture(u_mist, v_at + gap * vec2(0.5, 1.5)).rgb) + to_light(texture(u_mist, v_at + gap * vec2(-1.5, 0.5)).rgb)
        + to_light(texture(u_mist, v_at + gap * vec2(-0.5, -1.5)).rgb) + to_light(texture(u_mist, v_at + gap * vec2(1.5, -0.5)).rgb)) * 0.25;
#ifdef CORNER_SHADE
    float shade = (texture(u_mist, v_at + gap * vec2(0.5, 1.5)).a + texture(u_mist, v_at + gap * vec2(-1.5, 0.5)).a
        + texture(u_mist, v_at + gap * vec2(-0.5, -1.5)).a + texture(u_mist, v_at + gap * vec2(1.5, -0.5)).a) * 0.25;
    // What gives light by itself has no corners.
    color *= mix(shade, 1.0, smoothstep(0.35, 0.9, max(color.r, max(color.g, color.b))));
#endif
    color = color * (1.0 - min(dot(mist, vec3(0.33)) * 1.2, 0.5)) + mist;
#endif
#ifdef HALO
    color += to_light(texture(u_halo, v_at).rgb) * HALO;
#endif
    // The strong lights bend instead of breaking into white.
    color *= EXPOSURE;
    color = color * (1.0 + color * 0.08) / (1.0 + color * 0.85);
    color = clamp(to_screen(color), 0.0, 1.0);
    float grey = dot(color, vec3(0.3, 0.59, 0.11));
    color = mix(vec3(grey), color, SATURATION);
    color = mix(color * SHADE, color * BRIGHT, smoothstep(0.0, 0.55, grey));
    float edge = smoothstep(0.28, 0.82, distance(v_at, vec2(0.5)));
    color *= 1.0 - edge * mix(0.55, 0.3, u_lit) * CORNERS;
    color = mix(color, vec3(grey * 1.15, grey * 0.8, grey * 0.8), u_danger * (0.35 + 0.65 * edge));
    vec2 cell = floor(v_at * u_size.xy);
    float dust = hash(vec3(cell, u_time)) - 0.5;
#if GRAIN_SIZE == 2
    dust = dust * 0.6 + (hash(vec3(floor(cell * 0.5), u_time + 31.0)) - 0.5) * 0.7;
#endif
    // At least one step of colour, so that the dark has no rings.
    color += dust * max(GRAIN * mix(0.55, 1.0, smoothstep(0.0, 0.3, grey)) * (1.0 - 0.5 * grey), 0.006);
    o_color = vec4(clamp(color, 0.0, 1.0), 1.0);
}
";

/// How much each texture shines, from 0 to 1. Over 0.4, a floor is also a mirror.
fn gloss_of(tile: u32) -> f32 {
    match tile {
        T_PLANKS => 0.62,
        T_TILE => 0.75,
        T_TILE_WALL => 0.6,
        T_SCREEN_OFF | T_VENDING => 0.8,
        T_METAL | T_LAMINATE => 0.38,
        T_PLASTIC | T_WOOD | T_DOOR | T_PANELLING => 0.28,
        T_SKIN | T_ALIVE | T_FACE | T_FACE_HOODED | T_FACE_STUBBLE | T_FACE_LONGBEARD | T_FACE_YOUNG => 0.3,
        T_HAIR => 0.22,
        T_BLOOD => 0.9,
        T_PLAIN | T_WHITEBOARD => 0.2,
        _ => 0.03,
    }
}

fn is_skin(tile: u32) -> bool {
    matches!(tile, T_SKIN | T_ALIVE | T_FACE | T_FACE_HOODED | T_FACE_STUBBLE | T_FACE_LONGBEARD | T_FACE_YOUNG)
}

fn joined(parts: &[&str]) -> CString {
    CString::new(parts.concat()).expect("no zeros in the programs")
}

/// Vertices and fragments of the surfaces.
pub fn surface(s: &Style) -> (CString, CString) {
    let count = T_ALIVE + 1;
    let gloss: Vec<String> = (0..count).map(|tile| format!("{:?}", gloss_of(tile))).collect();
    let skins: Vec<&str> = (0..count).map(|tile| if is_skin(tile) { "1.0" } else { "0.0" }).collect();
    let table = format!(
        "const float SKINS[{count}] = float[]({});\nconst float GLOSS[{count}] = float[]({});\n",
        skins.join(", "),
        gloss.join(", ")
    );
    (
        joined(&[HEAD, s.switches, LAMPS, SURFACE_VERTEX]),
        joined(&[HEAD, s.switches, &table, LAMPS, COLOURS, TORCH, SURFACE_FRAGMENT]),
    )
}

pub fn post(s: &Style) -> (CString, CString) {
    (joined(&[HEAD, POST_VERTEX]), joined(&[HEAD, s.switches, COLOURS, POST]))
}

pub fn mist(s: &Style) -> (CString, CString) {
    let layer = format!("const float CLOUDS = {}.0;\n", T_CLOUDS);
    (joined(&[HEAD, POST_VERTEX]), joined(&[HEAD, s.switches, &layer, COLOURS, TORCH, MIST]))
}

pub fn halo() -> (CString, CString) {
    (joined(&[HEAD, POST_VERTEX]), joined(&[HEAD, COLOURS, HALO]))
}

/// What floats: motes of dust, smoke and embers. The program places each one by its number and by the time.
const AIR_VERTEX: &str = "
uniform vec4 u_view[4];
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform float u_time;
uniform float u_kind;      // 0 for dust, 1 for smoke, 2 for embers.
uniform vec4 u_fires[6];   // Where it burns, and how strongly.
uniform float u_burning;
out vec2 v_uv;
out vec3 v_pos;
out float v_age;
out float v_seed;
float h(float n) { return fract(sin(n * 127.1) * 43758.5453); }
void main() {
    float i = float(gl_VertexID / 6);
    int c = gl_VertexID % 6;
    vec2 corner = vec2(c == 1 || c == 2 || c == 4 ? 1.0 : -1.0, c == 2 || c == 4 || c == 5 ? 1.0 : -1.0);
    vec3 at;
    float size;
    v_seed = h(i + 0.5);
    v_age = 0.0;
    if (u_kind < 0.5) {
        // A box around who looks: what leaves by one side comes in by the other.
        vec3 box = vec3(7.0, 2.8, 7.0);
        vec3 own = vec3(h(i), h(i + 311.0), h(i + 617.0)) * box;
        own += vec3(sin(u_time * 0.31 + i) * 0.35 + u_time * 0.05, sin(u_time * 0.23 + i * 1.7) * 0.2 - u_time * 0.025, cos(u_time * 0.27 + i * 2.3) * 0.35);
        at = u_eye + mod(own - u_eye, box) - box * 0.5;
        size = 0.0022 + 0.004 * h(i + 41.0) * h(i + 43.0);
    } else {
        vec4 fire = u_fires[int(mod(i, max(u_burning, 1.0)))];
        float speed = u_kind < 1.5 ? 0.16 + 0.1 * v_seed : 0.35 + 0.4 * v_seed;
        float turns = u_time * speed + h(i + 5.0);
        v_age = fract(turns);
        float life = floor(turns) * 17.0 + i;
        vec2 spot = vec2(h(life + 1.0), h(life + 2.0)) - 0.5;
        if (u_kind < 1.5) {
            // Up to the ceiling, and then along it.
            float up = 1.0 - pow(1.0 - v_age, 2.2);
            float wide = smoothstep(0.35, 1.0, v_age);
            at = fire.xyz + vec3(spot.x * (1.2 + wide * 5.0), 0.9 + up * 1.65, spot.y * (1.2 + wide * 5.0));
            size = (0.45 + v_age * 1.1) * fire.w;
        } else {
            at = fire.xyz + vec3(spot.x * 1.6 + sin(u_time * 2.1 + i) * 0.3 * v_age, 0.3 + v_age * 2.3, spot.y * 1.6 + cos(u_time * 1.7 + i * 3.0) * 0.3 * v_age);
            size = 0.009 * (1.0 - v_age * 0.6) * fire.w;
        }
    }
    float turn = u_kind > 0.5 && u_kind < 1.5 ? v_seed * 6.28 + u_time * (v_seed - 0.5) * 0.5 : 0.0;
    vec2 turned = vec2(corner.x * cos(turn) - corner.y * sin(turn), corner.x * sin(turn) + corner.y * cos(turn));
    v_uv = corner;
    v_pos = at + (u_right * turned.x + u_up * turned.y) * size;
    gl_Position = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * vec4(v_pos, 1.0);
}
";

const AIR_FRAGMENT: &str = "
in vec2 v_uv;
in vec3 v_pos;
in float v_age;
in float v_seed;
out vec4 o_color;
uniform sampler2D u_depth;
uniform sampler2DArray u_clouds;
uniform vec3 u_eye;
uniform vec4 u_size;
uniform float u_kind;
uniform float u_time;
float metres(float depth) { return 2.0 * 0.04 * 60.0 / (60.04 - (depth * 2.0 - 1.0) * 59.96); }
void main() {
    // Soft against what is solid.
    float gap = metres(texture(u_depth, gl_FragCoord.xy / u_size.xy).r) - metres(gl_FragCoord.z);
    if (gap < 0.0) discard;
    float round_ = max(1.0 - dot(v_uv, v_uv), 0.0);
    float away = length(v_pos - u_eye);
    vec3 light = vec3(0.0);
    int count = int(u_light_count);
    for (int i = 0; i < count; i++) {
        float d = length(u_light_at[i].xyz - v_pos);
        if (d < u_light_at[i].w) light += u_light_color[i].rgb * falloff(max(d, 0.35), u_light_at[i].w, u_light_color[i].a);
    }
    if (u_torch_at.w > 0.0) {
        vec3 from = v_pos - u_torch_at.xyz;
        float d = length(from);
        float edge = dot(from / d, u_torch_axis);
        if (edge > u_torch_shape.y && d < u_torch_shape.x) {
            vec3 at = in_torch(v_pos);
            light += TORCH * u_torch_at.w * torch_cone(edge) * torch_fall(d) * (at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0);
        }
    }
    if (u_kind < 0.5) {
        float near = smoothstep(0.6, 1.3, away) * (1.0 - smoothstep(2.6, 3.5, away));
        float strong = round_ * round_ * near * (0.45 + 0.55 * sin(u_time * (0.6 + v_seed) + v_seed * 40.0)) * MOTES;
        o_color = vec4(to_screen(min(light * 0.5, vec3(1.0))), clamp(strong * dot(light, vec3(0.6)), 0.0, 0.9));
    } else if (u_kind < 1.5) {
        float puff = texture(u_clouds, vec3(v_uv * 0.32 + v_seed * 7.0 + u_time * 0.02, CLOUDS)).r;
        float alpha = round_ * smoothstep(0.15, 0.75, puff + round_ * 0.35) * smoothstep(0.0, 0.12, v_age) * (1.0 - smoothstep(0.55, 1.0, v_age));
        alpha *= smoothstep(0.0, 0.5, gap) * smoothstep(0.3, 1.3, away) * 0.8;
        // Young smoke still has the fire under it.
        vec3 color = vec3(0.012, 0.011, 0.011) + light * 0.075 + vec3(0.30, 0.09, 0.02) * pow(1.0 - v_age, 5.0);
        o_color = vec4(to_screen(min(color, vec3(1.0))), alpha);
    } else {
        o_color = vec4(to_screen(mix(vec3(1.0, 0.62, 0.2), vec3(0.8, 0.12, 0.02), v_age)), round_ * (1.0 - v_age));
    }
}
";

pub fn air(s: &Style) -> (CString, CString) {
    let layer = format!("const float CLOUDS = {}.0;\n", T_CLOUDS);
    (joined(&[HEAD, AIR_VERTEX]), joined(&[HEAD, s.switches, &layer, LAMPS, COLOURS, TORCH, AIR_FRAGMENT]))
}
