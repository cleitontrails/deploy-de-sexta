//! The GLSL programs: the PS1-style surfaces, the shadow of the flashlight and the full-screen pass.

use std::ffi::CStr;

pub const LIGHTS_PER_MESH: usize = 8;

/// Vertex snapping and partial affine mapping, as in `assets/shaders/psx.gdshaderinc`.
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
const vec2 GRID = vec2(120.0, 90.0);
void main() {
    mat4 model = mat4(u_model[0], u_model[1], u_model[2], u_model[3]);
    vec4 world = model * vec4(a_pos, 1.0);
    vec4 clip = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * world;
    float w = 1.0;
    // Vertices behind the camera cannot be snapped or mapped affinely.
    if (clip.w > 0.05) {
        clip.xy = floor(clip.xy / clip.w * GRID + 0.5) / GRID * clip.w;
        w = mix(1.0, clip.w, 0.35);
        // Snapping moves a wall and the letters on it apart in depth: letters count as 8 cm nearer.
        if (a_albedo.w > 299.5) {
            vec4 nearer = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * vec4(world.xyz + normalize(u_eye - world.xyz) * 0.08, 1.0);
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

/// Light and fog follow Godot's formulas, in linear space.
pub const SURFACE_FRAGMENT: &CStr = c"#version 330 core
in vec3 v_uvw;
in vec3 v_pos;
in vec3 v_normal;
in vec3 v_albedo;
in vec3 v_glow;
flat in int v_kind;
out vec4 o_color;
uniform sampler2D u_atlas;
uniform vec4 u_tiles[33];
uniform vec4 u_light_at[8];
uniform vec4 u_light_color[8];
uniform float u_light_count;
uniform vec3 u_eye;
uniform vec4 u_torch_at;
uniform vec3 u_torch_axis;
uniform float u_glow;
uniform float u_smoke;
uniform vec2 u_torch_shape;
uniform vec4 u_shadow_view[4];
uniform sampler2D u_shadow;
const vec3 FOG = vec3(0.000627, 0.001088, 0.002049);
// Enough for shapes against each other, not to find anything: that takes the flashlight.
const vec3 AMBIENT = vec3(0.0060, 0.0092, 0.0175);
const vec3 TORCH = vec3(1.0, 0.8127, 0.4855);
float falloff(float d, float reach, float decay) {
    float n = d / reach;
    n *= n;
    n *= n;
    n = max(1.0 - n, 0.0);
    return n * n * pow(max(d, 0.0001), -decay);
}
// Hard edges, as in the original.
float torch_reaches(vec3 normal, vec3 to) {
    vec4 clip = mat4(u_shadow_view[0], u_shadow_view[1], u_shadow_view[2], u_shadow_view[3]) * vec4(v_pos + normal * 0.03 + to * 0.05, 1.0);
    vec3 at = clip.xyz / clip.w * 0.5 + 0.5;
    return at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0;
}
void main() {
    int finish = v_kind / 100;
    vec4 tile = u_tiles[v_kind - finish * 100];
    vec2 uv = fract(v_uvw.xy / v_uvw.z);
    vec4 pixel = texelFetch(u_atlas, ivec2(tile.xy + floor(uv * tile.zw)), 0);
    if (finish == 3 && pixel.a < 0.5) discard;
    vec3 texel = pow(pixel.rgb, vec3(2.2));
    float distance_ = length(v_pos - u_eye);
    if (finish == 2) {
        float fade = clamp(1.0 - distance_ / 60.0, 0.12, 1.0);
        o_color = vec4(pow(texel * v_glow * fade * fade, vec3(1.0 / 2.2)), 1.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 light = AMBIENT;
    int count = int(u_light_count);
    for (int i = 0; i < count; i++) {
        vec3 to = u_light_at[i].xyz - v_pos;
        float d = length(to);
        if (d < u_light_at[i].w) {
            light += u_light_color[i].rgb * max(dot(normal, to / d), 0.0) * falloff(d, u_light_at[i].w, u_light_color[i].a);
        }
    }
    if (u_torch_at.w > 0.0) {
        vec3 to = u_torch_at.xyz - v_pos;
        float d = length(to);
        to /= d;
        float edge = dot(-to, u_torch_axis);
        if (d < u_torch_shape.x && edge > u_torch_shape.y) {
            float rim = max(0.0001, (1.0 - edge) / (1.0 - u_torch_shape.y));
            light += TORCH * u_torch_at.w * max(dot(normal, to), 0.0) * falloff(d, u_torch_shape.x, 0.9) * (1.0 - pow(rim, 0.8)) * torch_reaches(normal, to);
        }
    }
    vec3 surface = finish == 1 ? v_albedo : texel * v_albedo;
    vec3 color = surface * light + texel * v_glow * u_glow;
    // The smoke of the fire comes down from the ceiling, lit from below.
    float smoke = u_smoke * smoothstep(0.6, 3.0, v_pos.y);
    float fog = pow(smoothstep(2.0 - smoke, 16.0 - smoke * 8.0, distance_), 0.8) * 0.92;
    color = mix(color, mix(FOG, vec3(0.030, 0.011, 0.005), u_smoke), fog);
    float alpha = finish == 1 ? texel.r * 0.8 : 1.0;
    o_color = vec4(pow(color, vec3(1.0 / 2.2)), alpha);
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

/// Ordered dithering, fewer colours, vignette and the red of danger; `assets/shaders/psx_post.gdshader`.
pub const POST_FRAGMENT: &CStr = c"#version 330 core
in vec2 fragTexCoord;
out vec4 o_color;
uniform sampler2D texture0;
uniform float u_danger;
const float LEVELS = 28.0;
const float BAYER[16] = float[](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
void main() {
    vec3 color = texture(texture0, fragTexCoord).rgb;
    float edge = smoothstep(0.35, 0.8, distance(fragTexCoord, vec2(0.5)));
    color *= 1.0 - edge * 0.35;
    float grey = dot(color, vec3(0.3, 0.59, 0.11));
    color = mix(color, vec3(grey * 1.15, grey * 0.8, grey * 0.8), u_danger * (0.35 + 0.65 * edge));
    ivec2 cell = ivec2(gl_FragCoord.xy) % 4;
    float threshold = (BAYER[cell.y * 4 + cell.x] + 0.5) / 16.0 - 0.5;
    o_color = vec4(clamp(floor(color * LEVELS + 0.5 + threshold) / LEVELS, 0.0, 1.0), 1.0);
}
";
