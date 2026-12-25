//! Draws the floor and what moves on it into a 320x240 picture.

use super::rl::{self, Color, GpuMesh, Image, RenderTexture, Texture};
use super::shaders::*;
use crate::prelude::*;

pub const VIEW_WIDTH: i32 = 320;
pub const VIEW_HEIGHT: i32 = 240;
const ATLAS: usize = 512;
const TILE: usize = 64;

/// The atlas in the order of the `T_` constants; the font comes below them.
const TILE_FILES: [&[u8]; 33] = {
    macro_rules! textures {
        ($($name:literal),*) => { [$(include_bytes!(concat!("../../../assets/", $name, ".png"))),*] };
    }
    textures![
        "textures/plain",
        "textures/carpet",
        "textures/planks",
        "textures/ceiling",
        "textures/wall",
        "textures/panelling",
        "textures/tile",
        "textures/wood",
        "textures/metal",
        "textures/fabric",
        "textures/suit",
        "textures/skin",
        "textures/night_window",
        "textures/door",
        "textures/vending",
        "textures/glass",
        "textures/face",
        "textures/shirt",
        "textures/leaf",
        "textures/balloon",
        "textures/monitor",
        "textures/poster",
        "textures/whiteboard",
        "textures/badge",
        "textures/exit_sign",
        "textures/badge",
        "textures/plaid",
        "textures/vest",
        "textures/face_hooded",
        "textures/face_stubble",
        "textures/face_longbeard",
        "textures/face_young",
        "fonts/deploy_pixel"
    ]
};

/// A piece of the floor in video memory, with the box that holds it.
struct GpuChunk {
    mesh: GpuMesh,
    lo: Vec3,
    hi: Vec3,
    layers: u32,
    reach: Reach,
}

/// Where each uniform of the surface program is.
#[derive(Clone, Copy)]
struct Slots {
    view: i32,
    model: i32,
    light_at: i32,
    light_color: i32,
    light_count: i32,
    eye: i32,
    torch_at: i32,
    torch_axis: i32,
    torch_shape: i32,
    shadow_view: i32,
    glow: i32,
    smoke: i32,
}

/// The flashlight as a second camera, which only sees how far things are.
#[derive(Clone, Copy)]
struct Shadow {
    program: u32,
    view: i32,
    model: i32,
    buffer: u32,
    depth: u32,
}

/// The lamps of the ceiling are on their emergency power: a pool of light under each one.
const LAMP_GAIN: f32 = 0.42;
/// The lights that never go out by themselves: vending machine, desk lamp, exit.
const FIXED_GAIN: f32 = 0.6;

const SHADOW_SIZE: i32 = 512;

#[derive(Clone, Copy)]
struct Movers {
    door: GpuMesh,
    exit: GpuMesh,
    elevator: GpuMesh,
    locker_front: GpuMesh,
    badge: GpuMesh,
    mug: GpuMesh,
    stapler: GpuMesh,
    gun: GpuMesh,
    gun_shutter: GpuMesh,
    staple_box: GpuMesh,
    blood_drop: GpuMesh,
    blood_pool: GpuMesh,
    stuck_staple: GpuMesh,
    breaker_on: GpuMesh,
    breaker_off: GpuMesh,
    batteries: GpuMesh,
    panel_tube: GpuMesh,
    strip_tube: GpuMesh,
    left_leg: GpuMesh,
    right_leg: GpuMesh,
    torso: GpuMesh,
    head: GpuMesh,
    left_arm: GpuMesh,
    right_arm: GpuMesh,
}

/// A text of a board already in video memory.
struct Written {
    board: usize,
    text: String,
    mesh: GpuMesh,
}

pub struct Renderer {
    surface: u32,
    post: u32,
    danger: i32,
    slots: Slots,
    atlas: Texture,
    /// The finished picture, where the interface is also drawn.
    pub screen: RenderTexture,
    scene: RenderTexture,
    chunks: Vec<GpuChunk>,
    fixed_lights: Vec<Light>,
    barriers: Vec<Barrier>,
    /// The doors that hide what is behind them in this picture.
    shut: Vec<bool>,
    movers: Movers,
    shadow: Shadow,
    /// Drawing for the flashlight and not for the player.
    casting: bool,
    /// The meshes of the clusters.
    catalogue: Vec<GpuMesh>,
    /// The letters of the boards.
    font: Font,
    /// What the boards have shown so far: the texts repeat, so none is built twice.
    written: Vec<Written>,
    /// Where each board is and which of the above it shows, until the texts change.
    boards: Vec<(Vec3, Option<usize>)>,
    board_state: Option<[usize; 7]>,
    /// The lists of each picture, used again in the next.
    lights: Vec<Light>,
    scenery: Scene,
    /// The chunks of this picture and how far each one is.
    visible: Vec<(f32, usize)>,
    /// How many meshes the last picture took.
    pub drawn: usize,
}

/// Where the player's eyes are.
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub torch: f32,
    pub torch_reach: f32,
    /// Half of the cone, in degrees.
    pub torch_angle: f32,
}

/// A mesh of one unit, with this size.
fn stretched(at: Vec3, size: Vec3) -> Transform {
    Transform { x: Vec3::X.scale(size.x), y: Vec3::Y.scale(size.y), z: Vec3::Z.scale(size.z), translation: at }
}

/// Puts all the textures in one picture; tells where each one is.
fn build_atlas() -> Option<(Texture, [[f32; 4]; 33])> {
    let mut sheet = vec![[0u8; 4]; ATLAS * ATLAS];
    let mut tiles = [[0.0; 4]; 33];
    for (i, file) in TILE_FILES.iter().enumerate() {
        let image = Image::from_png(file)?;
        let (x, y) = if i == T_FONT as usize { (0, 256) } else { (i % 8 * TILE, i / 8 * TILE) };
        for (row, line) in image.pixels().chunks(image.width()).enumerate() {
            let start = (y + row) * ATLAS + x;
            sheet[start..start + line.len()].copy_from_slice(line);
        }
        tiles[i] = [x as f32, y as f32, image.width() as f32, image.height() as f32];
    }
    Some((rl::texture_from(&mut sheet, ATLAS), tiles))
}

fn upload(m: &Mesh) -> GpuMesh {
    let packed: Vec<PackedVertex> = m.vertices.as_chunks().0.iter().map(PackedVertex::new).collect();
    rl::upload(&packed, &m.indices, &PackedVertex::PARTS)
}

/// Builds a mesh and sends it to the video memory.
fn made(build: impl FnOnce(&mut Mesh)) -> GpuMesh {
    let mut m = Mesh::default();
    build(&mut m);
    upload(&m)
}

fn build_movers() -> Movers {
    let origin = Transform::IDENTITY;
    let daniel = DanielMeshes::build();
    Movers {
        door: made(|m| m.door_leaf(origin)),
        exit: made(|m| m.exit_leaf(origin)),
        elevator: made(|m| m.elevator_leaf(origin)),
        locker_front: made(|m| m.locker_front(origin)),
        badge: made(|m| m.badge(origin)),
        mug: made(|m| m.mug(origin)),
        stapler: made(|m| m.stapler(origin)),
        gun: made(|m| m.staple_gun(origin)),
        gun_shutter: made(|m| m.gun_shutter(origin)),
        staple_box: made(|m| m.staple_box(origin)),
        blood_drop: made(|m| m.blood_drop(origin)),
        blood_pool: made(|m| m.blood_pool(origin)),
        stuck_staple: made(|m| m.stuck_staple(origin)),
        breaker_on: made(|m| m.pilot_light(origin, v3(0.35, 1.0, 0.45))),
        breaker_off: made(|m| m.pilot_light(origin, v3(1.0, 0.25, 0.15))),
        batteries: made(|m| m.batteries(origin)),
        panel_tube: made(|m| m.lamp_tube(origin, false)),
        strip_tube: made(|m| m.lamp_tube(origin, true)),
        left_leg: upload(&daniel.left_leg),
        right_leg: upload(&daniel.right_leg),
        torso: upload(&daniel.torso),
        head: upload(&daniel.head),
        left_arm: upload(&daniel.left_arm),
        right_arm: upload(&daniel.right_arm),
    }
}

fn build_shadow() -> Option<Shadow> {
    let program = rl::program(SHADOW_VERTEX, SHADOW_FRAGMENT)?;
    let (buffer, depth) = rl::depth_target(SHADOW_SIZE);
    rl::is_framebuffer_complete(buffer).then(|| Shadow {
        program,
        view: rl::uniform(program, c"u_view"),
        model: rl::uniform(program, c"u_model"),
        buffer,
        depth,
    })
}

impl Renderer {
    /// None when the video card refuses the shaders. Takes the meshes of the floor out of the plan:
    /// from here on they are only in the video memory.
    pub fn new(plan: &mut Plan) -> Option<Renderer> {
        let (atlas, tiles) = build_atlas()?;
        let surface = rl::program(SURFACE_VERTEX, SURFACE_FRAGMENT)?;
        let post = rl::program(POST_VERTEX, POST_FRAGMENT)?;
        let slot = |name| rl::uniform(surface, name);
        let slots = Slots {
            view: slot(c"u_view"),
            model: slot(c"u_model"),
            light_at: slot(c"u_light_at"),
            light_color: slot(c"u_light_color"),
            light_count: slot(c"u_light_count"),
            eye: slot(c"u_eye"),
            torch_at: slot(c"u_torch_at"),
            torch_axis: slot(c"u_torch_axis"),
            torch_shape: slot(c"u_torch_shape"),
            shadow_view: slot(c"u_shadow_view"),
            glow: slot(c"u_glow"),
            smoke: slot(c"u_smoke"),
        };
        rl::enable_program(surface);
        rl::set_uniform(slot(c"u_tiles"), &tiles);
        rl::set_uniform_int(slot(c"u_shadow"), 1);
        rl::disable_program();
        let chunks = std::mem::take(&mut plan.chunks)
            .iter()
            .map(|c| GpuChunk { mesh: upload(&c.mesh), lo: c.mesh.lo, hi: c.mesh.hi, layers: c.layers, reach: c.reach })
            .collect();
        // All of that went to the video memory: gives back what it took to build.
        rl::return_memory();
        Some(Renderer {
            surface,
            post,
            danger: rl::uniform(post, c"u_danger"),
            slots,
            atlas,
            scene: rl::render_texture(VIEW_WIDTH, VIEW_HEIGHT),
            screen: rl::render_texture(VIEW_WIDTH, VIEW_HEIGHT),
            chunks,
            fixed_lights: plan.lights.iter().map(|l| Light { color: l.color.scale(FIXED_GAIN), ..*l }).collect(),
            barriers: plan.barriers.clone(),
            shut: Vec::new(),
            movers: build_movers(),
            shadow: build_shadow()?,
            casting: false,
            catalogue: build_catalogue(plan).iter().map(upload).collect(),
            font: plan.font.clone(),
            written: Vec::new(),
            boards: Vec::new(),
            board_state: None,
            lights: Vec::new(),
            scenery: Scene::default(),
            visible: Vec::new(),
            drawn: 0,
        })
    }

    /// Draws the attempt as seen by the camera. `danger` reddens the edges.
    pub fn draw(&mut self, o: &Office, camera: Camera, danger: f32) {
        let flat = forward_of(camera.yaw);
        let ahead = v3(flat.x * camera.pitch.cos(), camera.pitch.sin(), flat.z * camera.pitch.cos());
        let right = v3(-flat.z, 0.0, flat.x);
        let torch = camera.eye.add(right.scale(0.18)).sub(right.cross(ahead).scale(0.16));
        let view = Mat4::perspective(radians(72.0), 4.0 / 3.0, 0.04, 60.0).mul(Mat4::look_to(camera.eye, ahead, Vec3::Y));
        let from = View::of_player(camera.eye, ahead);
        self.shut.clear();
        self.shut.extend(o.doors.iter().map(|d| d.angle.abs() < 0.5));
        self.set_lights(o);
        self.scenery.view = Some(from);
        o.set_scene(&mut self.scenery);
        self.set_boards(o);
        self.drawn = 0;
        let torch_view = Mat4::perspective(radians(camera.torch_angle * 2.0 + 2.0), 1.0, 0.05, camera.torch_reach)
            .mul(Mat4::look_to(torch, ahead, Vec3::Y));
        if camera.torch > 0.0 {
            self.cast_shadow(o, &torch_view, View::of_light(torch, ahead, camera.torch_reach, radians(camera.torch_angle)));
        }
        rl::begin_texture(self.scene);
        rl::clear(Color { r: 9, g: 11, b: 15, a: 255 });
        rl::flush();
        rl::enable_depth_test();
        rl::disable_blend();
        rl::enable_program(self.surface);
        rl::set_uniform(self.slots.view, &view.0);
        rl::set_uniform(self.slots.smoke, &[[o.fire.as_ref().map_or(0.0, Fire::smoke)]]);
        rl::set_uniform(self.slots.eye, &[[camera.eye.x, camera.eye.y, camera.eye.z]]);
        rl::set_uniform(self.slots.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
        rl::set_uniform(self.slots.torch_axis, &[[ahead.x, ahead.y, ahead.z]]);
        rl::set_uniform(self.slots.torch_shape, &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
        rl::set_uniform(self.slots.shadow_view, &torch_view.0);
        rl::texture_slot(1);
        rl::enable_texture(self.shadow.depth);
        rl::texture_slot(0);
        rl::enable_texture(self.atlas.id);
        self.place(Transform::IDENTITY, 1.0);
        self.draw_chunks(from, false);
        self.draw_movers(o, from);
        self.draw_clusters(from);
        self.draw_boards(from);
        self.draw_gun(o, camera, ahead, right);
        self.place(Transform::IDENTITY, 1.0);
        rl::enable_blend();
        rl::disable_depth_mask();
        self.draw_chunks(from, true);
        rl::enable_depth_mask();
        rl::disable_vertex_array();
        rl::disable_texture();
        rl::disable_program();
        rl::disable_depth_test();
        rl::end_texture();
        self.finish(danger);
    }

    /// The full-screen pass, from the scene to the screen.
    fn finish(&mut self, danger: f32) {
        rl::begin_texture(self.screen);
        rl::disable_blend();
        rl::enable_program(self.post);
        rl::set_uniform(self.danger, &[[danger]]);
        rl::enable_texture(self.scene.texture.id);
        rl::draw_triangle();
        rl::disable_texture();
        rl::disable_program();
        rl::enable_blend();
        rl::end_texture();
    }

    /// The floor and what is on it as the flashlight sees them. Glass and letters cast nothing, and
    /// far furniture stands for the detailed one.
    fn cast_shadow(&mut self, o: &Office, view: &Mat4, torch: View) {
        rl::flush();
        rl::enable_framebuffer(self.shadow.buffer);
        rl::viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
        rl::enable_depth_test();
        rl::enable_depth_mask();
        rl::clear_buffers();
        rl::enable_program(self.shadow.program);
        rl::set_uniform(self.shadow.view, &view.0);
        self.casting = true;
        self.place(Transform::IDENTITY, 1.0);
        self.draw_chunks(torch, false);
        self.draw_movers(o, torch);
        self.draw_clusters(torch);
        self.casting = false;
        rl::disable_vertex_array();
        rl::disable_program();
        rl::disable_depth_test();
        rl::disable_framebuffer();
    }

    /// The lights that are on at this moment.
    fn set_lights(&mut self, o: &Office) {
        let lights = &mut self.lights;
        lights.clear();
        lights.extend(self.fixed_lights.iter().filter(|l| !o.is_light_out(l)));
        o.scenery_lights(lights);
        for lamp in o.lamps.iter().filter(|lamp| lamp.level >= 0.01) {
            lights.push(Light {
                at: lamp.spot.at.sub(v3(0.0, 0.45, 0.0)),
                color: to_linear(v3(0.78, 0.92, 0.9)).scale(lamp.spot.energy * lamp.level * LAMP_GAIN),
                reach: if lamp.spot.strip { 6.0 } else { 5.5 },
                layers: lamp.spot.layers,
                decay: 1.1,
            });
        }
        if o.elevator.ratio > 0.0 {
            lights.push(Light {
                at: ELEVATOR.point(v3(0.0, 2.1, -0.9)),
                color: to_linear(v3(1.0, 0.86, 0.62)).scale(2.2),
                reach: 6.0,
                layers: L_CABIN | L_HALL | L_MOVING,
                decay: 1.0,
            });
        }
        if o.exit.lock != Lock::Unlocking || o.exit.unlock_left.max(0.0).rem_euclid(0.4) > 0.2 {
            let color = match o.exit.lock {
                Lock::Locked => v3(1.0, 0.12, 0.08),
                Lock::Unlocking => v3(1.0, 0.7, 0.2),
                Lock::Open => v3(0.2, 1.0, 0.4),
            };
            lights.push(Light {
                at: EXIT.point(v3(0.9, 1.25, 0.34)),
                color: to_linear(color).scale(0.9),
                reach: 1.6,
                layers: L_OPEN | L_MOVING,
                decay: 1.0,
            });
        }
        if o.is_gun_offered() {
            lights.push(Light {
                at: GUN_CASE.point(v3(0.0, 1.7, 0.6)),
                color: to_linear(v3(1.0, 0.75, 0.3)).scale(1.6),
                reach: 3.0,
                layers: L_OPEN | L_MOVING,
                decay: 1.0,
            });
        }
        for (i, at) in STAPLE_BOXES.into_iter().enumerate().filter(|(i, _)| o.is_box_there(*i)) {
            lights.push(Light {
                at: at.add(v3(0.0, 0.7, 0.0)),
                color: to_linear(v3(1.0, 0.8, 0.2)).scale(if i % 2 == 0 { 1.0 } else { 1.1 }),
                reach: 2.5,
                layers: L_ALL,
                decay: 1.0,
            });
        }
        if o.showdown.recoil() > 0.85 {
            lights.push(Light {
                at: o.eye().add(o.player.gaze().scale(0.7)),
                color: to_linear(v3(1.0, 0.85, 0.5)).scale(2.0),
                reach: 7.0,
                layers: L_ALL,
                decay: 1.0,
            });
        }
        // The phone's cold light on his face is what makes Daniel readable in the dark.
        if o.arrived {
            let pose = o.daniel.pose;
            lights.push(Light {
                at: pose.at.add(turn_y(v3(0.12, 1.74, -0.5), pose.yaw)),
                color: to_linear(v3(0.6, 0.8, 1.0)).scale(0.55),
                reach: 1.6,
                layers: L_ALL,
                decay: 1.2,
            });
        }
    }

    /// Sends the strongest lights that reach the box.
    fn light_up(&self, lo: Vec3, hi: Vec3, layers: u32) {
        if self.casting {
            return;
        }
        let mut chosen = [(0.0, 0); LIGHTS_PER_MESH];
        let mut count = 0;
        for (i, l) in self.lights.iter().enumerate() {
            if l.layers & layers == 0 {
                continue;
            }
            let near = v3(l.at.x.clamp(lo.x, hi.x), l.at.y.clamp(lo.y, hi.y), l.at.z.clamp(lo.z, hi.z));
            let gap = near.distance(l.at);
            if gap >= l.reach {
                continue;
            }
            let score = (l.color.x + l.color.y + l.color.z) * l.reach * (1.0 - gap / l.reach);
            if count < LIGHTS_PER_MESH {
                chosen[count] = (score, i);
                count += 1;
                continue;
            }
            let mut weakest = 0;
            for k in 1..count {
                if chosen[k].0 < chosen[weakest].0 {
                    weakest = k;
                }
            }
            if chosen[weakest].0 < score {
                chosen[weakest] = (score, i);
            }
        }
        rl::set_uniform(self.slots.light_count, &[[count as f32]]);
        if count == 0 {
            return;
        }
        let places = chosen.map(|(_, i)| [self.lights[i].at.x, self.lights[i].at.y, self.lights[i].at.z, self.lights[i].reach]);
        let colors = chosen.map(|(_, i)| {
            let l = self.lights[i];
            [l.color.x, l.color.y, l.color.z, l.decay]
        });
        rl::set_uniform(self.slots.light_at, &places[..count]);
        rl::set_uniform(self.slots.light_color, &colors[..count]);
    }

    fn place(&self, at: Transform, glow: f32) {
        let columns = [
            [at.x.x, at.x.y, at.x.z, 0.0],
            [at.y.x, at.y.y, at.y.z, 0.0],
            [at.z.x, at.z.y, at.z.z, 0.0],
            [at.translation.x, at.translation.y, at.translation.z, 1.0],
        ];
        if self.casting {
            rl::set_uniform(self.shadow.model, &columns);
            return;
        }
        rl::set_uniform(self.slots.model, &columns);
        rl::set_uniform(self.slots.glow, &[[glow]]);
    }

    fn submit(&mut self, mesh: GpuMesh) {
        rl::draw_mesh(mesh);
        self.drawn += 1;
    }

    /// The nearest first, so that what they hide is not even painted. Glass goes the other way.
    fn draw_chunks(&mut self, from: View, glass: bool) {
        let mut visible = std::mem::take(&mut self.visible);
        visible.clear();
        for (i, c) in self.chunks.iter().enumerate() {
            let (lo, hi, eye) = (c.lo, c.hi, from.eye);
            let gap = eye.distance(v3(eye.x.clamp(lo.x, hi.x), eye.y.clamp(lo.y, hi.y), eye.z.clamp(lo.z, hi.z)));
            let shown = match c.reach {
                Reach::Near => !glass && gap < 5.0 && !self.casting,
                Reach::Far => !glass && (gap >= 5.0 || self.casting) && gap < 17.0,
                Reach::Guide => !glass && !self.casting,
                Reach::Always => !glass && gap < 18.0,
                Reach::Glass => glass && gap < 18.0,
            };
            if shown
                && gap < from.reach
                && from.holds(lo.add(hi).scale(0.5), hi.sub(lo).length() * 0.5)
                && !self.is_behind_wall(eye, lo, hi)
            {
                visible.push((if glass { -gap } else { gap }, i));
            }
        }
        visible.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, i) in &visible {
            let c = &self.chunks[i];
            self.light_up(c.lo, c.hi, c.layers);
            self.submit(c.mesh);
        }
        self.visible = visible;
    }

    /// One object that moves, lit by everything around it.
    fn mover(&mut self, mesh: GpuMesh, at: Transform, glow: f32) {
        self.place(at, glow);
        self.submit(mesh);
    }

    fn draw_movers(&mut self, o: &Office, from: View) {
        let m = self.movers;
        let middle = v3(0.0, 1.1, 0.0);
        for d in &o.doors {
            if self.reaches(from, d.spot.at.add(middle), 1.8, 21.0) {
                self.mover(m.door, hinged(d.spot.at, d.spot.yaw, DOOR_WIDTH * -0.5, 0.0, d.angle), 1.0);
            }
        }
        if self.reaches(from, EXIT_AT.add(middle), 1.8, 21.0) {
            self.mover(m.exit, hinged(EXIT_AT, EXIT.yaw, DOOR_WIDTH * -0.5, 0.0, o.exit.angle), 1.0);
        }
        if self.reaches(from, ELEVATOR_AT.add(middle), 1.8, 21.0) {
            let x = 0.35 + 0.62 * o.elevator.ratio;
            for side in [-1.0, 1.0] {
                self.mover(m.elevator, ELEVATOR.place().mul(placed_yaw(v3(side * x, 0.0, 0.0), 0.0)), 1.0);
            }
        }
        for h in &o.hideouts {
            let place = &h.place;
            if place.low || !self.reaches(from, place.at.add(v3(0.0, 1.0, 0.0)), 1.6, 21.0) {
                continue;
            }
            let at = hinged(place.at, place.yaw, LOCKER_WIDTH * -0.5 + 0.02, LOCKER_DEPTH * 0.5 - 0.02, h.front);
            self.mover(m.locker_front, at, 1.0);
        }
        for lamp in &o.lamps {
            if self.reaches(from, lamp.spot.at, 3.2, 40.0) {
                let tube = if lamp.spot.strip { m.strip_tube } else { m.panel_tube };
                self.mover(tube, placed_yaw(lamp.spot.at, 0.0), lamp.level * (0.25 + lamp.spot.energy * 0.6));
            }
        }
        for p in &o.pickups {
            if p.taken || !self.reaches(from, p.spot.at, 0.5, 15.0) {
                continue;
            }
            let mesh = match p.spot.item {
                Item::Receipt => self.catalogue[P_RECEIPT],
                Item::Batteries => m.batteries,
            };
            self.mover(mesh, placed_yaw(p.spot.at, p.spot.yaw), 1.0);
        }
        for l in &o.loose {
            if self.reaches(from, l.at, 0.2, 10.0) {
                self.mover(if l.thing == Thing::Mug { m.mug } else { m.stapler }, placed_yaw(l.at, l.yaw), 1.0);
            }
        }
        if let Some(f) = o.flight
            && self.reaches(from, f.at, 0.2, 18.0)
        {
            let spin = o.elapsed * 700.0;
            self.mover(if f.thing == Thing::Mug { m.mug } else { m.stapler }, placed(f.at, v3(spin, spin * 0.3, 0.0)), 1.0);
        }
        for (s, b) in SECTORS.iter().zip(&o.breakers) {
            if self.reaches(from, s.breaker.at.add(middle), 1.0, 18.0) {
                let ready = b.dark_left + b.rest_left <= 0.0;
                self.mover(if ready { m.breaker_on } else { m.breaker_off }, s.breaker.place(), 1.0);
            }
        }
        self.draw_showdown(o, from);
        if o.arrived && self.reaches(from, o.daniel.pose.at.add(middle), 1.5, 30.0) {
            self.draw_daniel(o.daniel.pose, o.showdown.hits);
        }
    }

    /// The gun in its box, the staples to get, and the blood.
    fn draw_showdown(&mut self, o: &Office, from: View) {
        let m = self.movers;
        let case = GUN_CASE.place();
        if o.showdown.stage == Stage::Peace && self.reaches(from, GUN_CASE.point(v3(0.0, 1.35, 0.1)), 0.4, 18.0) {
            if o.is_gun_offered() {
                self.mover(m.gun, case.mul(placed(v3(0.05, 1.33, 0.13), v3(0.0, 90.0, 0.0))), 1.6);
            } else {
                self.mover(m.gun_shutter, case, 1.0);
            }
        }
        if let Some(at) = o.badge_on_body()
            && self.reaches(from, at, 0.4, 18.0)
        {
            self.mover(m.badge, placed(at, v3(-12.0, 25.0, 6.0)), 3.0);
        }
        for (i, at) in STAPLE_BOXES.into_iter().enumerate() {
            if o.is_box_there(i) && self.reaches(from, at, 0.4, 21.0) {
                self.mover(m.staple_box, placed_yaw(at, i as f32 * 35.0), 1.0);
            }
        }
        // Too small for the flashlight to cast.
        if self.casting {
            return;
        }
        for s in &o.showdown.specks {
            if !self.reaches(from, s.at, 0.1, 14.0) {
                continue;
            }
            let on_floor = s.rests && s.at.y < 0.02;
            let size = match s.stuff {
                Stuff::Staple => v3(s.size, s.size * 0.5, s.size),
                Stuff::Blood if on_floor => v3(s.size * 1.7, 0.01, s.size * 1.7),
                Stuff::Blood => v3(s.size, s.size, s.size),
            };
            let mesh = if s.stuff == Stuff::Blood { m.blood_drop } else { m.stuck_staple };
            self.mover(mesh, stretched(s.at, size), 1.0);
        }
        if let Some((at, spread)) = o.blood_pool()
            && self.reaches(from, at, 0.8, 18.0)
        {
            self.mover(m.blood_pool, stretched(at, v3(spread * 1.25, 1.0, spread * 1.25)), 1.0);
        }
    }

    /// In the player's hand. The flashlight is beside it and would only burn it white.
    fn draw_gun(&mut self, o: &Office, camera: Camera, ahead: Vec3, right: Vec3) {
        if !o.showdown.is_on() || o.player.spot.is_some() {
            return;
        }
        let kick = o.showdown.recoil();
        let up = right.cross(ahead);
        let sway = o.player.bob.sin() * 0.006;
        let at = camera.eye.add(right.scale(0.15 + sway)).sub(up.scale(0.16 - 0.02 * kick)).add(ahead.scale(0.47 - 0.07 * kick));
        let held = Transform { x: right, y: up, z: ahead.scale(-1.0), translation: at };
        let reach = v3(0.2, 0.2, 0.2);
        let held = held.mul(stretched(Vec3::ZERO, v3(0.8, 0.8, 0.8)));
        self.light_up(at.sub(reach), at.add(reach), L_MOVING);
        rl::set_uniform(self.slots.torch_at, &[[0.0; 4]]);
        self.mover(
            self.movers.gun,
            held.mul(placed(Vec3::ZERO, v3(14.0 * kick, 3.0, 0.0))),
            if camera.torch > 0.0 { 2.0 } else { 1.0 },
        );
        let torch = camera.eye.add(right.scale(0.18)).sub(up.scale(0.16));
        rl::set_uniform(self.slots.torch_at, &[[torch.x, torch.y, torch.z, camera.torch]]);
    }

    /// Whether one of the long walls hides the whole box.
    fn is_behind_wall(&self, eye: Vec3, lo: Vec3, hi: Vec3) -> bool {
        self.barriers.iter().any(|b| b.hides(eye, lo, hi, |door| self.shut[door]))
    }

    /// Prepares the lights for an object, or tells that it does not show.
    fn reaches(&self, from: View, center: Vec3, radius: f32, reach: f32) -> bool {
        if from.eye.distance(center) > reach || !from.holds(center, radius) {
            return false;
        }
        let ball = v3(radius, radius, radius);
        if self.is_behind_wall(from.eye, center.sub(ball), center.add(ball)) {
            return false;
        }
        let half = ball.scale(0.5);
        self.light_up(center.sub(half), center.add(half), L_MOVING);
        true
    }

    fn draw_clusters(&mut self, from: View) {
        let scenery = std::mem::take(&mut self.scenery);
        for (c, props) in scenery.clusters() {
            // How far it goes was already seen to.
            if self.reaches(from, c.center, c.radius, f32::MAX) {
                for p in props {
                    self.mover(self.catalogue[p.mesh], p.at, 1.0);
                }
            }
        }
        self.scenery = scenery;
    }

    /// Finds or builds the meshes of the texts, when some of them changed.
    fn set_boards(&mut self, o: &Office) {
        let state = o.board_state();
        if self.board_state == Some(state) {
            return;
        }
        self.board_state = Some(state);
        self.boards.clear();
        for (board, b) in o.boards().into_iter().enumerate() {
            let known = self.written.iter().position(|w| w.board == board && w.text == b.text);
            let mesh = known.or_else(|| {
                if b.text.is_empty() {
                    return None;
                }
                let mesh = made(|m| m.write(&self.font, &b.text, b.how));
                self.written.push(Written { board, text: b.text, mesh });
                Some(self.written.len() - 1)
            });
            self.boards.push((b.how.at, mesh));
        }
    }

    fn draw_boards(&mut self, from: View) {
        self.place(Transform::IDENTITY, 1.0);
        for i in 0..self.boards.len() {
            let (at, text) = self.boards[i];
            if let Some(text) = text
                && from.eye.distance(at) <= 21.0
                && from.holds(at, 6.0)
            {
                self.submit(self.written[text].mesh);
            }
        }
    }

    /// Few poses per second: a stiff walk, arms forward in a chase, one hand on a locker, or bent
    /// down to look under a desk.
    fn draw_daniel(&mut self, pose: Pose, wounds: usize) {
        let m = self.movers;
        let mut root = placed_yaw(pose.at, pose.yaw * 180.0 / PI);
        if pose.stance == Stance::Fallen {
            // Slow at first, like a wardrobe.
            let fall = pose.stride * pose.stride;
            root = root.mul(placed(v3(0.0, 0.15 * fall, 0.0), v3(88.0 * fall, 0.0, 0.0)));
        }
        let chasing = pose.stance == Stance::Chase;
        let stooping = pose.stance == Stance::Stoop;
        let swing = if pose.moving { (pose.stride * PI).sin() * 27.0 } else { 0.0 };
        let bounce = if pose.moving { (pose.stride * PI).cos().abs() * 0.04 } else { 0.0 };
        let (hip, back, nod) = match pose.stance {
            Stance::Stoop => (0.46, 0.42, 74.0),
            Stance::Kneel => (0.5, 0.1, -20.0),
            _ => (1.02, 0.0, 0.0),
        };
        let legs = match pose.stance {
            Stance::Stoop => (62.0, -64.0),
            // One foot ahead and the other leg folded behind.
            Stance::Kneel => (58.0, -72.0),
            _ => (swing, -swing),
        };
        let (lean, arms) = match pose.stance {
            Stance::Walk => (0.0, (-swing * 0.7, 58.0)),
            Stance::Chase => (-13.0, (72.0, 72.0)),
            Stance::Reach => (-9.0, (84.0, 58.0)),
            Stance::Stoop => (-84.0, (40.0, 100.0)),
            Stance::Hurt => (16.0, (-28.0, 40.0)),
            Stance::Kneel => (-24.0, (14.0, 34.0)),
            Stance::Fallen => (0.0, (18.0 * pose.stride, -14.0 * pose.stride)),
        };
        let tilt = if pose.stance == Stance::Fallen {
            22.0 * pose.stride
        } else if stooping {
            14.0
        } else {
            (pose.stride * PI * 0.5).sin() * if chasing { 9.0 } else { 5.0 }
        };
        let bent = |x, y, z, degrees| placed(v3(x, y, z), v3(degrees, 0.0, 0.0));
        self.mover(m.left_leg, root.mul(bent(-0.12, hip, back, legs.0)), 1.0);
        self.mover(m.right_leg, root.mul(bent(0.12, hip, back, legs.1)), 1.0);
        let torso = root.mul(bent(0.0, hip + bounce, back, lean));
        self.mover(m.torso, torso, 1.0);
        // One stain on the shirt for each staple.
        if !self.casting {
            const STAINS: [(f32, f32, f32); 6] = [
                (-0.08, 0.42, 0.1),
                (0.1, 0.3, 0.12),
                (0.02, 0.52, 0.09),
                (-0.13, 0.2, 0.13),
                (0.14, 0.48, 0.1),
                (0.0, 0.34, 0.17),
            ];
            for (x, y, size) in STAINS.into_iter().take(wounds) {
                self.mover(m.blood_drop, torso.mul(stretched(v3(x, y, -0.15), v3(size, size * 1.4, 0.02))), 1.0);
            }
        }
        self.mover(m.head, torso.mul(placed(v3(0.0, 0.8, 0.0), v3(nod, 0.0, tilt))), 1.0);
        self.mover(m.left_arm, torso.mul(bent(-0.33, 0.68, 0.0, arms.0)), 1.0);
        self.mover(m.right_arm, torso.mul(bent(0.33, 0.68, 0.0, arms.1)), 1.0);
    }
}
