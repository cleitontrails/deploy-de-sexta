//! Draws the sample with the resolution and the camera of the game.

use super::forms::*;
use super::monster::*;
use super::paint::*;
use super::room::*;
use crate::gfx::rl::{self, Color, GpuMesh, Part, RenderTexture, Texture};
use crate::gfx::shaders::POST_VERTEX;
use crate::prelude::*;
use std::ffi::CStr;
use std::time::Instant;

/// The corners go to whole pixels, and the textures bend as if there was no depth.
const VERTEX: &CStr = c"#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec4 a_color;
layout(location = 4) in vec4 a_glow;
uniform vec4 u_view[4];
uniform vec4 u_model[4];
out vec3 v_uvw;
out vec3 v_pos;
out vec3 v_normal;
out vec3 v_color;
out vec4 v_glow;
flat out int v_tile;
const vec2 GRID = vec2(160.0, 120.0);
void main() {
    mat4 model = mat4(u_model[0], u_model[1], u_model[2], u_model[3]);
    vec4 world = model * vec4(a_pos, 1.0);
    vec4 clip = mat4(u_view[0], u_view[1], u_view[2], u_view[3]) * world;
    float w = 1.0;
    if (clip.w > 0.05) {
        clip.xy = floor(clip.xy / clip.w * GRID + 0.5) / GRID * clip.w;
        w = mix(1.0, clip.w, 0.7);
    }
    v_uvw = vec3(a_uv * w, w);
    v_pos = world.xyz;
    v_normal = mat3(model) * a_normal;
    v_color = a_color.rgb;
    v_glow = a_glow;
    v_tile = int(a_color.w + 0.5);
    gl_Position = clip;
}
";

const FRAGMENT: &CStr = c"#version 330 core
in vec3 v_uvw;
in vec3 v_pos;
in vec3 v_normal;
in vec3 v_color;
in vec4 v_glow;
flat in int v_tile;
out vec4 o_color;
uniform sampler2D u_sheet;
uniform sampler2D u_shadow;
uniform vec3 u_eye;
uniform vec4 u_lamp;       // Where it is and how strong.
uniform vec4 u_torch_at;   // Where it is and how strong.
uniform vec3 u_torch_axis;
uniform vec2 u_torch_shape;
uniform vec4 u_shadow_view[4];
uniform vec4 u_phone;      // Where it is and how strong.
uniform vec4 u_him;        // Where his feet are; 1 when the surface is not his.
uniform float u_glow;
const vec3 FOG = vec3(0.0009, 0.0014, 0.0016);
const vec3 AMBIENT = vec3(0.0085, 0.0125, 0.0170);
const vec3 LAMP = vec3(0.80, 1.0, 0.62);
const vec3 TORCH = vec3(1.0, 0.80, 0.50);
const vec3 PHONE = vec3(0.35, 0.68, 1.0);
float lit_by_torch(vec3 normal, vec3 to) {
    vec4 clip = mat4(u_shadow_view[0], u_shadow_view[1], u_shadow_view[2], u_shadow_view[3]) * vec4(v_pos + normal * 0.02 + to * 0.03, 1.0);
    vec3 at = clip.xyz / clip.w * 0.5 + 0.5;
    return at.z > texture(u_shadow, at.xy).r ? 0.0 : 1.0;
}
void main() {
    vec2 uv = fract(v_uvw.xy / v_uvw.z);
    ivec2 corner = ivec2(v_tile % 8, v_tile / 8) * 128;
    vec3 texel = pow(texelFetch(u_sheet, corner + ivec2(uv * 128.0), 0).rgb, vec3(2.2));
    vec3 normal = normalize(v_normal);
    vec3 view = u_eye - v_pos;
    float far = length(view);
    view /= far;
    vec3 light = AMBIENT * (0.65 + 0.35 * normal.y);
    float under = 1.0;
    if (u_him.w > 0.5) {
        vec2 off = v_pos.xz - u_him.xz;
        under = 1.0 - 0.8 * exp(-dot(off, off) * 7.0) * step(v_pos.y, 0.05);
    }
    if (u_lamp.w > 0.0) {
        vec3 to = u_lamp.xyz - v_pos;
        float d = length(to);
        to /= d;
        float down = 0.3 + 0.7 * max(to.y, 0.0);
        float reach = max(1.0 - d / 11.0, 0.0);
        light += LAMP * u_lamp.w * v_glow.a * under * (max(dot(normal, to), 0.0) * down + 0.03) * reach * reach / (0.35 + d * 0.55);
    }
    vec3 shine = vec3(0.0);
    if (u_torch_at.w > 0.0) {
        vec3 to = u_torch_at.xyz - v_pos;
        float d = length(to);
        to /= d;
        float edge = dot(-to, u_torch_axis);
        if (d < u_torch_shape.x && edge > u_torch_shape.y) {
            float rim = (1.0 - edge) / (1.0 - u_torch_shape.y);
            // A cheap lens: a hot middle, a dark ring and a weak edge.
            float cone = 0.75 * exp(-rim * 6.0) + 0.42 * (1.0 - smoothstep(0.35, 1.0, rim)) - 0.1 * exp(-pow((rim - 0.4) * 9.0, 2.0));
            float fall = pow(max(1.0 - d / u_torch_shape.x, 0.0), 1.4) / (0.62 + d * 0.3);
            vec3 beam = TORCH * 1.3 * u_torch_at.w * cone * fall * lit_by_torch(normal, to);
            light += beam * (max(dot(normal, to), 0.0) * 0.96 + 0.015);
            float wet = pow(max(dot(normal, normalize(to + view)), 0.0), 26.0);
            shine += beam * wet * 0.07;
        }
    }
    if (u_phone.w > 0.0) {
        vec3 to = u_phone.xyz - v_pos;
        float d = length(to);
        float reach = max(1.0 - d / 1.7, 0.0);
        light += PHONE * u_phone.w * max(dot(normal, to / d), 0.0) * reach * reach / (0.12 + d);
    }
    vec3 color = texel * (v_color * light + v_glow.rgb * u_glow) + shine * (0.3 + texel) * smoothstep(0.0, 0.2, v_color.g);
    color = mix(color, FOG, pow(smoothstep(1.2, 13.0, far), 0.8) * 0.94);
    o_color = vec4(pow(color, vec3(1.0 / 2.2)), 1.0);
}
";

/// Dust of the film, sick shadows, few colours and dark edges.
const POST: &CStr = c"#version 330 core
in vec2 fragTexCoord;
out vec4 o_color;
uniform sampler2D texture0;
uniform float u_time;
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
    color *= 1.0 - edge * 0.6;
    ivec2 cell = ivec2(gl_FragCoord.xy) % 4;
    float threshold = (BAYER[cell.y * 4 + cell.x] + 0.5) / 16.0 - 0.5;
    o_color = vec4(clamp(floor(color * LEVELS + 0.5 + threshold) / LEVELS, 0.0, 1.0), 1.0);
}
";

/// As in the game: 40 bytes for each corner.
#[repr(C)]
#[derive(Clone, Copy)]
struct Packed {
    at: [f32; 3],
    normal: [i8; 4],
    uv: [f32; 2],
    color: [u16; 4],
    glow: [u16; 4],
}

fn upload(f: &Form) -> GpuMesh {
    let packed: Vec<Packed> = f
        .corners
        .iter()
        .map(|c| Packed {
            at: [c.at.x, c.at.y, c.at.z],
            normal: [c.normal.x, c.normal.y, c.normal.z, 0.0].map(|n| (n * 127.0).round() as i8),
            uv: [c.uv.x, c.uv.y],
            color: [half(c.color.x), half(c.color.y), half(c.color.z), half(c.tile as f32)],
            glow: [half(c.glow.x), half(c.glow.y), half(c.glow.z), half(c.lamp)],
        })
        .collect();
    rl::upload(&packed, &f.indices, &[Part::Floats(3), Part::Bytes(4), Part::Floats(2), Part::Halves(4), Part::Halves(4)])
}

/// From here on, what is small is smaller than a pixel.
const DETAIL_REACH: f32 = 5.5;

struct Piece {
    mesh: GpuMesh,
    middle: Vec3,
    radius: f32,
    is_detail: bool,
}

/// Where Daniel is and which of his poses shows.
#[derive(Clone, Copy)]
pub struct Presence {
    pub at: Vec3,
    pub yaw: f32,
    pub pose: usize,
}

pub const STANDING: usize = 0;
pub const REACHING: usize = 1;
pub const WALK: std::ops::Range<usize> = 2..10;

struct Slots {
    view: i32,
    model: i32,
    eye: i32,
    lamp: i32,
    torch_at: i32,
    torch_axis: i32,
    torch_shape: i32,
    shadow_view: i32,
    phone: i32,
    him: i32,
    glow: i32,
}

/// What the sample takes: triangles, bytes of video memory and time to prepare.
pub struct Size {
    pub room: usize,
    pub room_bytes: usize,
    /// Of one pose.
    pub him: usize,
    pub him_bytes: usize,
    pub poses: usize,
    pub took: String,
}

pub struct Viewer {
    surface: u32,
    post: u32,
    time: i32,
    slots: Slots,
    shadow: Shadow,
    sheet: Texture,
    scene: RenderTexture,
    pub screen: RenderTexture,
    pieces: Vec<Piece>,
    tube: GpuMesh,
    poses: Vec<(GpuMesh, Vec3)>,
    pub size: Size,
}

/// The poses, in the order of the constants above.
fn postures() -> Vec<Posture> {
    let mut all = vec![Posture { stride: 0.0, pace: 0.0, reach: 0.0 }, Posture { stride: 0.1, pace: 0.4, reach: 1.0 }];
    all.extend((0..WALK.len()).map(|i| Posture { stride: i as f32 / WALK.len() as f32, pace: 1.0, reach: 0.0 }));
    all
}

impl Viewer {
    /// None when the video card refuses the shaders.
    pub fn new(solids: &[Solid]) -> Option<Viewer> {
        let surface = rl::program(VERTEX, FRAGMENT)?;
        let post = rl::program(POST_VERTEX, POST)?;
        let slot = |name| rl::uniform(surface, name);
        rl::enable_program(surface);
        rl::set_uniform_int(slot(c"u_shadow"), 1);
        rl::disable_program();
        let start = Instant::now();
        let room = Room::build(solids);
        let after_room = Instant::now();
        let bodies: Vec<Body> = postures().into_iter().map(Body::build).collect();
        let after_bodies = Instant::now();
        let sheet = paint_sheet();
        let took = format!(
            "sala {} ms, poses {} ms, texturas {} ms",
            (after_room - start).as_millis(),
            (after_bodies - after_room).as_millis(),
            after_bodies.elapsed().as_millis()
        );
        let bytes = |f: &Form| f.corners.len() * size_of::<Packed>() + f.indices.len() * 2;
        let of_room = || room.pieces.iter().chain(&room.details).chain([&room.tube]);
        let size = Size {
            room: of_room().map(Form::triangle_count).sum(),
            room_bytes: of_room().map(bytes).sum(),
            him: bodies[0].form.triangle_count(),
            him_bytes: bodies.iter().map(|b| bytes(&b.form)).sum(),
            poses: bodies.len(),
            took,
        };
        let pieces = room
            .pieces
            .iter()
            .map(|f| (f, false))
            .chain(room.details.iter().map(|f| (f, true)))
            .map(|(f, is_detail)| {
                let middle = f.corners.iter().fold(Vec3::ZERO, |sum, c| sum.add(c.at)).scale(1.0 / f.corners.len() as f32);
                let radius = f.corners.iter().map(|c| c.at.distance(middle)).fold(0.0, f32::max);
                Piece { mesh: upload(f), middle, radius, is_detail }
            })
            .collect();
        let viewer = Viewer {
            surface,
            post,
            time: rl::uniform(post, c"u_time"),
            slots: Slots {
                view: slot(c"u_view"),
                model: slot(c"u_model"),
                eye: slot(c"u_eye"),
                lamp: slot(c"u_lamp"),
                torch_at: slot(c"u_torch_at"),
                torch_axis: slot(c"u_torch_axis"),
                torch_shape: slot(c"u_torch_shape"),
                shadow_view: slot(c"u_shadow_view"),
                phone: slot(c"u_phone"),
                him: slot(c"u_him"),
                glow: slot(c"u_glow"),
            },
            shadow: build_shadow()?,
            sheet,
            scene: rl::render_texture(VIEW_WIDTH, VIEW_HEIGHT),
            screen: rl::render_texture(VIEW_WIDTH, VIEW_HEIGHT),
            pieces,
            tube: upload(&room.tube),
            poses: bodies.iter().map(|b| (upload(&b.form), b.phone)).collect(),
            size,
        };
        drop((room, bodies));
        rl::return_memory();
        Some(viewer)
    }

    fn draw_all(&self, model: i32, from: View, him: Option<Presence>, casting: bool) {
        rl::set_uniform(model, &columns(Transform::IDENTITY));
        if !casting {
            rl::set_uniform(self.slots.him, &[him.map_or([0.0, 0.0, 0.0, 0.0], |h| [h.at.x, h.at.y, h.at.z, 1.0])]);
        }
        for p in self.pieces.iter().filter(|p| from.holds(p.middle, p.radius)) {
            if !p.is_detail || !casting && from.eye.distance(p.middle) < DETAIL_REACH {
                rl::draw_mesh(p.mesh)
            }
        }
        if let Some(h) = him {
            if !casting {
                rl::set_uniform(self.slots.him, &[[0.0; 4]]);
            }
            rl::set_uniform(model, &columns(placed_yaw(h.at, h.yaw * 180.0 / PI)));
            rl::draw_mesh(self.poses[h.pose].0)
        }
    }

    /// `lamp` is how much of the ceiling lamp is on, from 0 to 1; `time` moves the dust.
    pub fn draw(&self, camera: Camera, lamp: f32, him: Option<Presence>, time: f32) {
        let flat = forward_of(camera.yaw);
        let ahead = v3(flat.x * camera.pitch.cos(), camera.pitch.sin(), flat.z * camera.pitch.cos());
        let right = v3(-flat.z, 0.0, flat.x);
        let torch = camera.eye.add(right.scale(0.18)).sub(right.cross(ahead).scale(0.16));
        let view = Mat4::perspective(radians(72.0), 4.0 / 3.0, 0.04, 60.0).mul(Mat4::look_to(camera.eye, ahead, Vec3::Y));
        let torch_view = Mat4::perspective(radians(camera.torch_angle * 2.0 + 2.0), 1.0, 0.05, camera.torch_reach)
            .mul(Mat4::look_to(torch, ahead, Vec3::Y));
        rl::flush();
        if camera.torch > 0.0 {
            rl::enable_framebuffer(self.shadow.buffer);
            rl::viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
            rl::enable_depth_test();
            rl::enable_depth_mask();
            rl::clear_buffers();
            rl::enable_program(self.shadow.program);
            rl::set_uniform(self.shadow.view, &torch_view.0);
            let from = View::of_light(torch, ahead, camera.torch_reach, radians(camera.torch_angle));
            self.draw_all(self.shadow.model, from, him, true);
            rl::disable_vertex_array();
            rl::disable_program();
            rl::disable_framebuffer();
        }
        rl::begin_texture(self.scene);
        rl::clear(Color { r: 4, g: 6, b: 6, a: 255 });
        rl::flush();
        rl::enable_depth_test();
        rl::disable_blend();
        rl::enable_program(self.surface);
        let s = &self.slots;
        rl::set_uniform(s.view, &view.0);
        rl::set_uniform(s.eye, &[[camera.eye.x, camera.eye.y, camera.eye.z]]);
        rl::set_uniform(s.lamp, &[[LAMP_AT.x, LAMP_AT.y - 0.05, LAMP_AT.z, lamp * 6.0]]);
        rl::set_uniform(s.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
        rl::set_uniform(s.torch_axis, &[[ahead.x, ahead.y, ahead.z]]);
        rl::set_uniform(s.torch_shape, &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
        rl::set_uniform(s.shadow_view, &torch_view.0);
        let phone = him.map_or([0.0; 4], |h| {
            let at = placed_yaw(h.at, h.yaw * 180.0 / PI).transform_point3(self.poses[h.pose].1);
            [at.x, at.y, at.z, 0.42]
        });
        rl::set_uniform(s.phone, &[phone]);
        rl::set_uniform(s.glow, &[[1.0]]);
        rl::texture_slot(1);
        rl::enable_texture(self.shadow.depth);
        rl::texture_slot(0);
        rl::enable_texture(self.sheet.id);
        self.draw_all(s.model, View::of_player(camera.eye, ahead), him, false);
        rl::set_uniform(s.model, &columns(Transform::IDENTITY));
        rl::set_uniform(s.glow, &[[0.02 + lamp]]);
        rl::draw_mesh(self.tube);
        rl::disable_vertex_array();
        rl::disable_texture();
        rl::disable_program();
        rl::disable_depth_test();
        rl::end_texture();
        rl::begin_texture(self.screen);
        rl::disable_blend();
        rl::enable_program(self.post);
        rl::set_uniform(self.time, &[[(time * 24.0).floor().rem_euclid(997.0)]]);
        rl::enable_texture(self.scene.texture.id);
        rl::draw_triangle();
        rl::disable_texture();
        rl::disable_program();
        rl::enable_blend();
        rl::end_texture();
    }
}

fn columns(at: Transform) -> [[f32; 4]; 4] {
    [
        [at.x.x, at.x.y, at.x.z, 0.0],
        [at.y.x, at.y.y, at.y.z, 0.0],
        [at.z.x, at.z.y, at.z.z, 0.0],
        [at.translation.x, at.translation.y, at.translation.z, 1.0],
    ]
}
