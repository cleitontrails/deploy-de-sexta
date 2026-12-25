//! The GLSL programs: the surfaces of the time of the first PlayStation, the shadow of the flashlight and the full-screen pass.

use std::ffi::CStr;

pub const LIGHTS_PER_MESH: usize = 8;

/// The corners go to whole pixels, and the textures bend as if there was almost no depth.
pub const SURFACE_VERTEX: &CStr = c"#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec4 a_albedo;
layout(location = 4) in vec3 a_glow;
uniform vec4 u_view[4];
uniform vec4 u_model[4];
uniform vec3 u_eye;
out vec3 v_uvw;
out vec3 v_pos;
out vec3 v_normal;
out vec3 v_albedo;
out vec3 v_glow;
flat out int v_kind;
uniform vec2 u_grid;       // Half of the pixels of the picture.
void main() {
    mat4 model = mat4(u_model[0], u_model[1], u_model[2], u_model[3]);
    vec4 world = model * vec4(a_pos, 1.0);
    vec4 clip = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * world;
    float w = 1.0;
    // Vertices behind the camera cannot be snapped or mapped affinely.
    if (clip.w > 0.05) {
        clip.xy = floor(clip.xy / clip.w * u_grid + 0.5) / u_grid * clip.w;
        w = mix(1.0, clip.w, 0.7);
        // Snapping moves a wall and what is drawn on it apart in depth: letters count as 8 cm nearer,
        // and screens as 4.
        if (a_albedo.w > 199.5 && a_albedo.w < 399.5) {
            float gap = a_albedo.w > 299.5 ? 0.08 : 0.04;
            vec4 nearer = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * vec4(world.xyz + normalize(u_eye - world.xyz) * gap, 1.0);
            if (nearer.w > 0.05) clip.z = nearer.z / nearer.w * clip.w;
        }
    }
    v_uvw = vec3(a_uv * w, w);
    v_pos = world.xyz;
    v_normal = mat3(model) * a_normal;
    v_albedo = a_albedo.rgb;
    v_glow = a_glow;
    v_kind = int(a_albedo.w + 0.5);
    gl_Position = clip;
}
";

/// What the flashlight reaches: only the depth counts.
pub const SHADOW_VERTEX: &CStr = c"#version 330 core
layout(location = 0) in vec3 a_pos;
uniform vec4 u_view[4];
uniform vec4 u_model[4];
void main() {
    gl_Position = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * mat4(u_model[0], u_model[1], u_model[2], u_model[3]) * vec4(a_pos, 1.0);
}
";

pub const SHADOW_FRAGMENT: &CStr = c"#version 330 core
void main() {}
";

/// The lights of the floor follow Godot's formula, in linear space; the flashlight is a cheap lens.
pub const SURFACE_FRAGMENT: &CStr = c"#version 330 core
in vec3 v_uvw;
in vec3 v_pos;
in vec3 v_normal;
in vec3 v_albedo;
in vec3 v_glow;
flat in int v_kind;
out vec4 o_color;
uniform sampler2D u_atlas;
uniform vec4 u_light_at[8];
uniform vec4 u_light_color[8];
uniform float u_light_count;
uniform vec3 u_eye;
uniform vec4 u_torch_at;
uniform vec3 u_torch_axis;
uniform float u_glow;
uniform float u_smoke;
uniform float u_lit;       // 1 with the flashlight on, and not the phone.
uniform vec4 u_him;        // Where his feet are; 1 when he is there and the surface is not his.
uniform vec2 u_torch_shape;
uniform vec4 u_shadow_view[4];
uniform sampler2D u_shadow;
const vec3 FOG = vec3(0.0009, 0.0014, 0.0016);
// Next to nothing: a wall an arm away is a little less black than the rest.
const vec3 AMBIENT = vec3(0.0007, 0.0011, 0.0021);
const vec3 TORCH = vec3(1.0, 0.80, 0.50);
// With the flashlight on, where the fog begins and ends.
const vec2 FOG_LIT = vec2(2.0, 17.0);
float falloff(float d, float reach, float decay) {
    float n = d / reach;
    n *= n;
    n *= n;
    n = max(1.0 - n, 0.0);
    return n * n * pow(max(d, 0.0001), -decay);
}
// Without a video card each power weighs: these are the powers of 2.2 and of 1/2.2, within 2%.
vec3 to_light(vec3 c) {
    return c * (c * (c * 0.305306 + 0.682171) + 0.012523);
}
vec3 to_screen(vec3 c) {
    vec3 root = sqrt(c);
    return 1.038 * root + 0.0587 * sqrt(root) - 0.0967 * c;
}
// The smoke of the fire comes down from the ceiling, lit from below. With the flashlight on, the dark
// begins farther away.
vec3 in_fog(vec3 color, float distance_) {
    float smoke = u_smoke * smoothstep(0.6, 3.0, v_pos.y);
    float near = mix(1.2, FOG_LIT.x, u_lit) - smoke * 0.6;
    float far = mix(13.0, FOG_LIT.y, u_lit) - smoke * 5.0;
    float fog = pow(smoothstep(near, far, distance_), 0.8) * 0.94;
    return mix(color, mix(FOG, vec3(0.030, 0.011, 0.005), u_smoke), fog);
}
// Hard edges, as in the original.
float torch_reaches(vec3 normal, vec3 to) {
    vec4 clip = mat4(u_shadow_view[0], u_shadow_view[1], u_shadow_view[2], u_shadow_view[3]) * vec4(v_pos + normal * 0.02 + to * 0.03, 1.0);
    vec3 at = clip.xyz / clip.w * 0.5 + 0.5;
    return at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0;
}
void main() {
    int finish = v_kind / 100;
    int tile = v_kind - finish * 100;
    vec2 uv = fract(v_uvw.xy / v_uvw.z);
    // `fract` of next to nothing below zero is 1.0: without the limit, that is the next texture.
    vec4 pixel = texelFetch(u_atlas, ivec2(tile % 8, tile / 8) * 128 + min(ivec2(uv * 128.0), 127), 0);
    if (finish == 3 && pixel.a < 0.5) discard;
    vec3 texel = to_light(pixel.rgb);
    float distance_ = length(v_pos - u_eye);
    // Flames: black is where there is none, and no light falls on them.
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
    vec3 light = AMBIENT * (0.65 + 0.35 * normal.y);
    // The lamps are above him: it is dark between his feet.
    float under = 1.0;
    if (u_him.w > 0.5) {
        vec2 off = v_pos.xz - u_him.xz;
        under = 1.0 - 0.8 * exp(-dot(off, off) * 7.0) * step(v_pos.y, 0.05);
    }
    int count = int(u_light_count);
    for (int i = 0; i < count; i++) {
        vec3 to = u_light_at[i].xyz - v_pos;
        float d = length(to);
        if (d < u_light_at[i].w) {
            light += u_light_color[i].rgb * under * max(dot(normal, to / d), 0.0) * falloff(d, u_light_at[i].w, u_light_color[i].a);
        }
    }
    vec3 shine = vec3(0.0);
    if (u_torch_at.w > 0.0) {
        vec3 to = u_torch_at.xyz - v_pos;
        float d = length(to);
        to /= d;
        float edge = dot(-to, u_torch_axis);
        if (d < u_torch_shape.x && edge > u_torch_shape.y) {
            float rim = (1.0 - edge) / (1.0 - u_torch_shape.y);
            // A hot middle, a dark ring and a weak edge. Never `pow` of what may be negative: some cards give NaN.
            float ring = (rim - 0.4) * 9.0;
            float cone = 0.75 * exp(-rim * 6.0) + 0.42 * (1.0 - smoothstep(mix(0.35, 0.5, u_lit), 1.0, rim)) - 0.1 * exp(-ring * ring);
            // The flashlight reaches farther than the phone and than what is left of a dead battery.
            float fall = pow(max(1.0 - d / u_torch_shape.x, 0.0), 1.4) * mix(1.5 / (0.62 + d * 0.3), 3.0 / (1.0 + d * 0.2), u_lit);
            vec3 beam = TORCH * u_torch_at.w * cone * fall * torch_reaches(normal, to);
            light += beam * (max(dot(normal, to), 0.0) * 0.96 + 0.015);
            float s2 = max(dot(normal, normalize(to + view)), 0.0);
            s2 *= s2;
            float s8 = s2 * s2 * s2 * s2;
            shine = beam * s8 * s8 * s8 * s2 * 0.07;
        }
    }
    vec3 surface = finish == 1 ? v_albedo : texel * v_albedo;
    vec3 color = surface * light + texel * v_glow * u_glow + shine * (0.3 + texel) * smoothstep(0.0, 0.2, v_albedo.g);
    float alpha = finish == 1 ? pixel.r * 0.8 : 1.0;
    o_color = vec4(to_screen(in_fog(color, distance_)), alpha);
}
";

/// One triangle that covers the whole picture, without any mesh.
pub const POST_VERTEX: &CStr = c"#version 330 core
out vec2 fragTexCoord;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
    fragTexCoord = at;
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}
";

/// Film dust, ordered dithering, fewer colours, dark corners and the red of danger.
pub const POST_FRAGMENT: &CStr = c"#version 330 core
in vec2 fragTexCoord;
out vec4 o_color;
uniform sampler2D texture0;
uniform float u_danger;
uniform float u_time;
uniform float u_lit;
const float LEVELS = 31.0;
const float BAYER[16] = float[](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
float hash(vec3 p) {
    p = fract(p * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}
void main() {
    vec3 color = texture(texture0, fragTexCoord).rgb;
    float grey = dot(color, vec3(0.3, 0.59, 0.11));
    color = mix(vec3(grey), color, 0.86);
    color += vec3(-0.004, 0.006, 0.004) * (1.0 - smoothstep(0.0, 0.4, grey));
    float dust = hash(vec3(gl_FragCoord.xy, u_time)) - 0.5;
    color += dust * mix(0.035, 0.07, smoothstep(0.0, 0.35, grey));
    float edge = smoothstep(0.28, 0.82, distance(fragTexCoord, vec2(0.5)));
    color *= 1.0 - edge * mix(0.6, 0.35, u_lit);
    color = mix(color, vec3(grey * 1.15, grey * 0.8, grey * 0.8), u_danger * (0.35 + 0.65 * edge));
    ivec2 cell = ivec2(gl_FragCoord.xy) % 4;
    float threshold = (BAYER[cell.y * 4 + cell.x] + 0.5) / 16.0 - 0.5;
    o_color = vec4(clamp(floor(color * LEVELS + 0.5 + threshold) / LEVELS, 0.0, 1.0), 1.0);
}
";
