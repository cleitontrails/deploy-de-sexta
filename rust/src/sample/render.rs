//! Draws the floor with one of the looks of `sample/`: the mirror of the floor first, then the picture,
//! the dust in the air, the halo of what is bright, and all of them together.

use super::*;
use crate::sample::{gl, shaders};

const LAMPS_IN_MIST: usize = 6;
const MIST_REACH: f32 = 9.5;
/// The lamp that casts a shadow sees everything under it.
const LAMP_CONE: f32 = 70.0;
const LAMP_REACH: f32 = 5.5;

/// What a look needs besides the renderer of the game.
pub struct Styled {
    style: &'static Style,
    sheet: u32,
    /// The scene, whose depth can be read.
    scene: RenderTexture,
    depth: u32,
    mirror: Option<RenderTexture>,
    mist: Option<(u32, RenderTexture)>,
    halo: (u32, [RenderTexture; 2]),
    post: u32,
    lamp: Option<Shadow>,
    size_slot: i32,
    caster: i32,
    caster_view: i32,
    /// The same picture of the scene, to draw on what floats while the depth is read.
    flat: RenderTexture,
    air: u32,
    living: Living,
    body: (GpuMesh, u32),
    papers: Vec<Paper>,
    sheet_of_paper: GpuMesh,
    /// Of the last picture: the time, and where the player and Daniel were.
    last: (f32, Vec3, Vec3),
}

/// To be read between the pixels.
fn smooth_picture((width, height): (i32, i32)) -> RenderTexture {
    let picture = rl::render_texture(width, height);
    gl::filter(picture.texture.id, true);
    picture
}

impl Styled {
    pub fn new(style: &'static Style, surface: u32, living: Living) -> Option<Styled> {
        let slot = |name| rl::uniform(surface, name);
        rl::enable_program(surface);
        for (name, place) in [(c"u_atlas", 0), (c"u_shadow", 1), (c"u_mirror", 2), (c"u_caster_depth", 3)] {
            rl::set_uniform_int(slot(name), place)
        }
        rl::disable_program();
        let program = |(vertex, fragment): (std::ffi::CString, std::ffi::CString)| rl::program(&vertex, &fragment);
        let (scene, depth, flat) = rl::render_texture_with_depth(style.size.0, style.size.1);
        gl::filter(scene.texture.id, true);
        let small = (style.size.0 / 4, style.size.1 / 4);
        let mist =
            if style.mist_size.0 > 0 { Some((program(shaders::mist(style))?, smooth_picture(style.mist_size))) } else { None };
        Some(Styled {
            style,
            sheet: fine_sheet(style.texture, style.dirt, style.is_half)?,
            scene,
            depth,
            mirror: (style.mirror != Mirror::Nothing).then(|| smooth_picture(style.mirror_size)),
            mist,
            halo: (program(shaders::halo())?, [smooth_picture(small), smooth_picture(small)]),
            post: program(shaders::post(style))?,
            lamp: if style.lamp_shadow > 0 { Some(build_shadow(style.lamp_shadow)?) } else { None },
            size_slot: slot(c"u_size"),
            caster: slot(c"u_caster"),
            caster_view: slot(c"u_caster_view"),
            flat,
            air: program(shaders::air(style))?,
            body: rl::upload_living(living.vertices(), &living.indices, &PackedVertex::PARTS),
            living,
            papers: scattered_papers(),
            sheet_of_paper: made(paper),
            last: (0.0, Vec3::ZERO, Vec3::ZERO),
        })
    }
}

/// Two faces, a little curled at the ends.
fn paper(m: &mut Mesh) {
    let (wide, long) = (0.21, 0.297);
    for side in [1.0_f32, -1.0] {
        let first = m.vertices.len();
        let corner = v3(-wide * 0.5 * side, 0.0, long * 0.5);
        m.sheet(
            corner,
            v3(wide * side, 0.0, 0.0),
            v3(0.0, 0.0, -long),
            (2, 4),
            Vec2::new(0.0, 0.999),
            Vec2::new(0.999, 0.0),
            SHEET,
        );
        for c in &mut m.vertices[first..] {
            c.at.y += 0.035 * (c.at.z / long * 2.0).powi(2) * (0.6 + c.at.x * 3.0) + 0.001 * side
        }
    }
}

/// One picture from another, by a program: the numbers it takes, and the textures by name.
fn pass(
    program: u32,
    onto: RenderTexture,
    textures: &[(&std::ffi::CStr, u32)],
    threes: &[(&std::ffi::CStr, Vec3)],
    fours: &[(&std::ffi::CStr, [f32; 4])],
    others: impl FnOnce(&dyn Fn(&std::ffi::CStr) -> i32),
) {
    let slot = |name: &std::ffi::CStr| rl::uniform(program, name);
    rl::begin_texture(onto);
    rl::disable_blend();
    rl::enable_program(program);
    for (i, (name, texture)) in textures.iter().enumerate() {
        rl::set_uniform_int(slot(name), i as i32 + 1);
        rl::texture_slot(i as i32 + 1);
        rl::enable_texture(*texture);
    }
    for (name, value) in threes {
        rl::set_uniform(slot(name), &[[value.x, value.y, value.z]])
    }
    for (name, value) in fours {
        rl::set_uniform(slot(name), &[*value])
    }
    others(&slot);
    rl::draw_triangle();
    for i in 0..textures.len() {
        rl::texture_slot(i as i32 + 1);
        rl::disable_texture();
    }
    rl::texture_slot(0);
    rl::disable_program();
    rl::enable_blend();
    rl::end_texture();
}

impl Renderer {
    /// The interface counts in the 320 by 240 pixels of the game, whatever the size of the picture.
    pub fn fit_interface(&self) {
        if let Some(s) = &self.styled {
            rl::scale_drawing(s.style.size.0 as f32 / VIEW_WIDTH as f32, s.style.size.1 as f32 / VIEW_HEIGHT as f32, 1.0)
        }
    }

    /// The finished picture, enlarged: square pixels in the game, and soft in the samples.
    pub fn put_in_window(&self, (left, top): (i32, i32), width: i32, height: i32) {
        if self.styled.is_none() {
            return rl::copy_to_window(self.screen, (left, top), width, height);
        }
        gl::filter(self.screen.texture.id, true);
        let t = self.screen.texture;
        let whole = rl::Rect { x: 0.0, y: 0.0, width: t.width as f32, height: -t.height as f32 };
        let place = rl::Rect { x: left as f32, y: top as f32, width: width as f32, height: height as f32 };
        rl::disable_blend();
        rl::draw_texture(t, whole, place, Color { r: 255, g: 255, b: 255, a: 255 });
        rl::flush();
        rl::enable_blend();
    }

    /// The body of Daniel between two poses, in the samples.
    pub(super) fn living_mesh(&self) -> Option<GpuMesh> {
        self.styled.as_ref().map(|s| s.body.0)
    }

    pub(super) fn draw_papers(&mut self, from: View) {
        let Some(s) = &self.styled else { return };
        let (mesh, papers) = (s.sheet_of_paper, s.papers.clone());
        for p in papers {
            if self.reaches(from, p.at, 0.3, 14.0) {
                self.mover(mesh, placed(p.at, p.turn), 1.0)
            }
        }
    }

    /// Moves what the game does not: it only looks at the attempt.
    fn live(&mut self, o: &Office) {
        let Some(s) = &mut self.styled else { return };
        let (player, him) = (o.player.at, o.daniel.pose.at);
        let delta = o.elapsed - s.last.0;
        let is_new = !(0.0..1.0).contains(&delta);
        if is_new {
            s.papers = scattered_papers()
        }
        if delta == 0.0 {
            return;
        }
        let delta = if is_new { 1.0 } else { delta.min(0.1) };
        let speed = |now: Vec3, before: Vec3| {
            let v = now.sub(before).scale(1.0 / delta);
            // Who is put somewhere else did not run there.
            if is_new || v.length() > 9.0 { Vec3::ZERO } else { v }
        };
        let mut walkers = vec![(player, speed(player, s.last.1))];
        if o.arrived {
            walkers.push((him, speed(him, s.last.2)))
        }
        for p in &mut s.papers {
            p.tick(&walkers, o.elapsed, delta.min(0.05))
        }
        if o.arrived {
            s.living.tick(o.daniel.pose, o.elapsed, delta.min(0.05));
            rl::change_vertices(s.body.1, s.living.vertices())
        }
        s.last = (o.elapsed, player, him)
    }

    /// Dust, smoke and embers, over the finished scene.
    fn draw_air(&self, o: &Office, camera: Camera, aim: &Aim) {
        let s = self.styled.as_deref().expect("only the samples come here");
        let slot = |name: &std::ffi::CStr| rl::uniform(s.air, name);
        let one = |name, value: f32| rl::set_uniform(slot(name), &[[value]]);
        let three = |name, v: Vec3| rl::set_uniform(slot(name), &[[v.x, v.y, v.z]]);
        rl::begin_texture(s.flat);
        rl::flush();
        rl::enable_blend();
        rl::enable_program(s.air);
        for (i, (name, texture)) in [(c"u_depth", s.depth), (c"u_shadow", self.shadow.depth)].into_iter().enumerate() {
            rl::set_uniform_int(slot(name), i as i32 + 1);
            rl::texture_slot(i as i32 + 1);
            rl::enable_texture(texture)
        }
        rl::set_uniform_int(slot(c"u_clouds"), 0);
        gl::enable_layers(s.sheet);
        rl::set_uniform(slot(c"u_view"), &aim.view.0);
        three(c"u_eye", camera.eye);
        three(c"u_right", aim.right);
        three(c"u_up", aim.right.cross(aim.ahead));
        three(c"u_torch_axis", aim.ahead);
        rl::set_uniform(slot(c"u_torch_at"), &[[aim.torch.x, aim.torch.y, aim.torch.z, camera.torch]]);
        rl::set_uniform(slot(c"u_torch_shape"), &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
        rl::set_uniform(slot(c"u_shadow_view"), &aim.torch_view.0);
        rl::set_uniform(slot(c"u_size"), &[[s.style.size.0 as f32, s.style.size.1 as f32, 0.0, 0.0]]);
        one(c"u_lit", camera.lit);
        one(c"u_time", o.elapsed.rem_euclid(500.0));
        let mut near: Vec<&Light> = self.lights.iter().filter(|l| l.at.distance(camera.eye) < l.reach + 5.0).collect();
        near.sort_by(|a, b| a.at.distance(camera.eye).total_cmp(&b.at.distance(camera.eye)));
        near.truncate(8);
        one(c"u_light_count", near.len() as f32);
        if !near.is_empty() {
            let places: Vec<[f32; 4]> = near.iter().map(|l| [l.at.x, l.at.y, l.at.z, l.reach]).collect();
            let colors: Vec<[f32; 4]> = near.iter().map(|l| [l.color.x, l.color.y, l.color.z, l.decay]).collect();
            rl::set_uniform(slot(c"u_light_at"), &places);
            rl::set_uniform(slot(c"u_light_color"), &colors)
        }
        let fires = o.fire.as_ref().map_or(Vec::new(), |fire| fire.places(camera.eye, 6));
        one(c"u_burning", fires.len() as f32);
        if !fires.is_empty() {
            rl::set_uniform(slot(c"u_fires"), &fires);
            one(c"u_kind", 1.0);
            rl::draw_placed(6 * s.style.puffs);
            one(c"u_kind", 2.0);
            rl::draw_placed(6 * 150)
        }
        one(c"u_kind", 0.0);
        rl::draw_placed(6 * s.style.motes);
        for i in [2, 1, 0] {
            rl::texture_slot(i);
            rl::disable_texture()
        }
        rl::disable_program();
        rl::end_texture()
    }

    /// The lamp nearest to what the player looks at, and how strong its shadow is: it fades before
    /// another takes its place.
    fn casting_lamp(&self, o: &Office, camera: Camera, aim: &Aim) -> Option<(Light, f32)> {
        let focus = camera.eye.add(v3(aim.ahead.x, 0.0, aim.ahead.z).normalize_or_zero().scale(2.2));
        let mut near: Vec<(f32, Light)> = o
            .lamps
            .iter()
            .filter(|lamp| lamp.level > 0.05)
            .map(|lamp| lamp.spot.at.sub(v3(0.0, 0.45, 0.0)))
            .filter_map(|at| self.lights.iter().find(|l| l.at.distance(at) < 0.01).map(|l| (flat_distance(focus, at), *l)))
            .filter(|(gap, _)| *gap < 7.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (gap, lamp) = *near.first()?;
        let next = near.get(1).map_or(7.0, |n| n.0);
        Some((lamp, ((next - gap) / 0.5).min((7.0 - gap) / 1.5).clamp(0.0, 1.0)))
    }

    /// What the programs of the surfaces need to know, for the picture or, with its own view, for its mirror.
    fn set_surface(&mut self, o: &Office, camera: Camera, aim: &Aim, mirrored: Option<&Mat4>) {
        let style = self.styled.as_deref().expect("only the samples come here").style;
        let (view, eye, size) = match mirrored {
            Some(view) => (view, v3(camera.eye.x, -camera.eye.y, camera.eye.z), style.mirror_size),
            None => (&aim.view, camera.eye, style.size),
        };
        rl::enable_program(self.surface);
        rl::set_uniform(self.slots.view, &view.0);
        rl::set_uniform(self.slots.smoke, &[[o.fire.as_ref().map_or(0.0, Fire::smoke)]]);
        rl::set_uniform(self.slots.lit, &[[camera.lit]]);
        rl::set_uniform(self.slots.eye, &[[eye.x, eye.y, eye.z]]);
        rl::set_uniform(self.slots.torch_at, &[[aim.torch.x, aim.torch.y, aim.torch.z, camera.torch]]);
        rl::set_uniform(self.slots.torch_axis, &[[aim.ahead.x, aim.ahead.y, aim.ahead.z]]);
        rl::set_uniform(self.slots.torch_shape, &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
        rl::set_uniform(self.slots.shadow_view, &aim.torch_view.0);
        let him = o.daniel.pose;
        let stands = o.arrived && him.stance != Stance::Fallen;
        rl::set_uniform(self.slots.him, &[[him.at.x, 0.0, him.at.z, f32::from(stands)]]);
        let s = self.styled.as_deref().expect("only the samples come here");
        rl::set_uniform(s.size_slot, &[[size.0 as f32, size.1 as f32, f32::from(mirrored.is_some()), 0.0]]);
        rl::texture_slot(1);
        rl::enable_texture(self.shadow.depth);
        if let Some(mirror) = s.mirror.filter(|_| mirrored.is_none()) {
            rl::texture_slot(2);
            rl::enable_texture(mirror.texture.id);
        }
        if let Some(lamp) = s.lamp {
            rl::texture_slot(3);
            rl::enable_texture(lamp.depth);
        }
        gl::enable_layers(s.sheet);
        self.sent = vec![usize::MAX];
    }

    /// The room upside down, as the floor sees it, for the floor to show.
    fn draw_mirror(&mut self, o: &Office, camera: Camera, aim: &Aim, mirror: RenderTexture) {
        let flip = Mat4([[1.0, 0.0, 0.0, 0.0], [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let view = aim.view.mul(flip);
        let under = |p: Vec3| v3(p.x, -p.y, p.z);
        let from = View { eye: under(aim.from.eye), ahead: under(aim.from.ahead), ..aim.from };
        rl::begin_texture(mirror);
        rl::clear(Color { r: 0, g: 0, b: 0, a: 255 });
        rl::flush();
        rl::enable_depth_test();
        rl::disable_blend();
        self.set_surface(o, camera, aim, Some(&view));
        gl::mirror_faces(true);
        let reach = self.detail_reach;
        // Under the varnish nobody counts the buttons.
        self.detail_reach = [0.0, 3.0];
        self.draw_floor(from, false);
        self.draw_movers(o, from);
        self.draw_clusters(from);
        self.detail_reach = reach;
        gl::mirror_faces(false);
        self.leave_surfaces();
        rl::end_texture();
    }

    fn leave_surfaces(&self) {
        rl::disable_vertex_array();
        for slot in [3, 2, 1, 0] {
            rl::texture_slot(slot);
            rl::disable_texture();
        }
        rl::disable_program();
        rl::disable_depth_test();
    }

    pub(super) fn draw_styled(&mut self, o: &Office, camera: Camera, danger: f32) {
        self.live(o);
        let aim = self.prepare(o, camera);
        let Aim { ahead, right, from, torch, .. } = aim;
        // A shadow has the outline of a body, and not its wrinkles.
        let reach = self.detail_reach;
        self.detail_reach[0] = 0.0;
        let s = self.styled.as_deref().expect("only the samples come here");
        let (scene, mirror, lamp) = (s.scene, s.mirror, s.lamp);
        if camera.torch > 0.0 {
            let light = View::of_light(torch, ahead, camera.torch_reach, radians(camera.torch_angle));
            self.cast_shadow(o, &aim.torch_view, light, self.shadow);
        }
        let caster = lamp.and_then(|_| self.casting_lamp(o, camera, &aim)).filter(|(_, strong)| *strong > 0.0);
        let mut caster_view = Mat4::perspective(radians(LAMP_CONE * 2.0), 1.0, 0.1, LAMP_REACH);
        if let (Some(onto), Some((light, _))) = (lamp, caster) {
            let down = v3(0.0, -1.0, 0.0);
            caster_view = caster_view.mul(Mat4::look_to(light.at, down, Vec3::Z));
            self.cast_shadow(o, &caster_view, View::of_light(light.at, down, LAMP_REACH, radians(LAMP_CONE)), onto);
        }
        self.detail_reach = reach;
        let (caster_slot, view_slot) = self.styled.as_ref().map_or((-1, -1), |s| (s.caster, s.caster_view));
        rl::enable_program(self.surface);
        let (at, strong) = caster.map_or((Vec3::ZERO, 0.0), |(light, strong)| (light.at, strong));
        rl::set_uniform(caster_slot, &[[at.x, at.y, at.z, strong]]);
        rl::set_uniform(view_slot, &caster_view.0);
        rl::disable_program();
        if let Some(mirror) = mirror {
            self.draw_mirror(o, camera, &aim, mirror)
        }

        rl::begin_texture(scene);
        rl::clear(Color { r: 10, g: 13, b: 14, a: 255 });
        rl::flush();
        rl::enable_depth_test();
        rl::disable_blend();
        self.set_surface(o, camera, &aim, None);
        self.draw_floor(from, false);
        self.draw_movers(o, from);
        self.draw_clusters(from);
        self.draw_boards(from);
        self.draw_gun(o, camera, ahead, right);
        self.draw_hand(o, camera, ahead, right);
        self.draw_phone(o, camera, ahead, right);
        rl::enable_blend();
        rl::disable_depth_mask();
        self.draw_floor(from, true);
        rl::enable_depth_mask();
        self.leave_surfaces();
        rl::end_texture();
        self.draw_air(o, camera, &aim);
        self.develop(o, camera, &aim, danger, caster, &caster_view);
    }

    /// From the scene to the finished picture.
    fn develop(&self, o: &Office, camera: Camera, aim: &Aim, danger: f32, lamp: Option<(Light, f32)>, lamp_view: &Mat4) {
        let s = self.styled.as_deref().expect("only the samples come here");
        let (scene, depth) = (s.scene, s.depth);
        let one = |slot: i32, value: f32| rl::set_uniform(slot, &[[value]]);
        if let Some((program, mist)) = s.mist {
            let lamps = self.lamps_in_mist(o, camera, aim);
            rl::enable_program(program);
            rl::set_uniform_int(rl::uniform(program, c"u_clouds"), 0);
            gl::enable_layers(s.sheet);
            let up = aim.right.cross(aim.ahead);
            let axis = [
                (c"u_eye", camera.eye),
                (c"u_ahead", aim.ahead),
                (c"u_right", aim.right),
                (c"u_up", up),
                (c"u_torch_axis", aim.ahead),
            ];
            let torch = [(c"u_torch_at", [aim.torch.x, aim.torch.y, aim.torch.z, camera.torch])];
            let mut read = vec![(c"u_depth", depth), (c"u_shadow", self.shadow.depth)];
            read.extend(s.lamp.map(|onto| (c"u_caster_depth", onto.depth)));
            pass(program, mist, &read, &axis, &torch, |slot| {
                gl::enable_layers(s.sheet);
                one(slot(c"u_time"), o.elapsed.rem_euclid(500.0));
                one(slot(c"u_lit"), camera.lit);
                rl::set_uniform(slot(c"u_torch_shape"), &[[camera.torch_reach, radians(camera.torch_angle).cos()]]);
                rl::set_uniform(slot(c"u_shadow_view"), &aim.torch_view.0);
                if let Some((light, strong)) = lamp {
                    rl::set_uniform(slot(c"u_caster"), &[[light.at.x, light.at.y, light.at.z, strong]]);
                    rl::set_uniform(slot(c"u_caster_color"), &[[light.color.x, light.color.y, light.color.z]]);
                    rl::set_uniform(slot(c"u_caster_view"), &lamp_view.0)
                } else {
                    rl::set_uniform(slot(c"u_caster"), &[[0.0; 4]])
                }
                one(slot(c"u_lamps"), lamps.len() as f32);
                if !lamps.is_empty() {
                    let places: Vec<[f32; 4]> = lamps.iter().map(|l| [l.at.x, l.at.y, l.at.z, l.reach]).collect();
                    let colors: Vec<[f32; 4]> = lamps.iter().map(|l| [l.color.x, l.color.y, l.color.z, 1.0]).collect();
                    rl::set_uniform(slot(c"u_lamp_at"), &places);
                    rl::set_uniform(slot(c"u_lamp_color"), &colors)
                }
            });
        }
        let (program, [first, second]) = s.halo;
        let (width, height) = (s.style.size.0 as f32, s.style.size.1 as f32);
        let steps = [
            (scene, first, [0.0, 0.0]),
            (first, second, [4.0 / width, 0.0]),
            (second, first, [0.0, 4.0 / height]),
            (first, second, [9.0 / width, 0.0]),
            (second, first, [0.0, 9.0 / height]),
        ];
        // Twice, where the light spreads far.
        for (from, onto, way) in steps.into_iter().take(if s.style.has_wide_halo { 5 } else { 3 }) {
            pass(program, onto, &[(c"u_from", from.texture.id)], &[], &[], |slot| {
                rl::set_uniform(slot(c"u_way"), &[way]);
                rl::set_uniform(slot(c"u_pixel"), &[[1.0 / width, 1.0 / height]])
            })
        }
        let mist = s.mist.map_or(first, |(_, mist)| mist);
        let textures = [(c"u_scene", scene.texture.id), (c"u_mist", mist.texture.id), (c"u_halo", first.texture.id)];
        pass(s.post, self.screen, &textures, &[], &[(c"u_size", [width, height, 0.0, 0.0])], |slot| {
            one(slot(c"u_danger"), danger);
            one(slot(c"u_smoke"), o.fire.as_ref().map_or(0.0, Fire::smoke));
            one(slot(c"u_lit"), camera.lit);
            one(slot(c"u_time"), (o.elapsed * 24.0).floor().rem_euclid(997.0))
        });
    }

    /// The strongest lights in front of the player that no wall hides.
    fn lamps_in_mist(&self, o: &Office, camera: Camera, aim: &Aim) -> Vec<Light> {
        let mut near: Vec<(f32, &Light)> = self
            .lights
            .iter()
            .filter(|l| l.at.distance(camera.eye) < MIST_REACH && aim.from.holds(l.at, 1.5))
            // Only what has a tube to be seen: the light that stands for a reflection has no place in the air.
            .filter(|l| o.lamps.iter().any(|lamp| lamp.spot.at.sub(v3(0.0, 0.45, 0.0)).distance(l.at) < 0.01))
            .map(|l| ((l.color.x + l.color.y + l.color.z) / (1.0 + l.at.distance(camera.eye) * 0.3), l))
            .collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        let clear = |l: &&(f32, &Light)| line_clear(&o.solids, camera.eye, l.1.at, ON_WORLD);
        near.iter()
            .filter(clear)
            .take(LAMPS_IN_MIST)
            .map(|(_, l)| {
                // Far away it is gone before it stops counting.
                let fade = ((MIST_REACH - l.at.distance(camera.eye)) / 3.0).clamp(0.0, 1.0);
                Light { at: l.at.add(v3(0.0, 0.38, 0.0)), color: l.color.scale(fade), ..**l }
            })
            .collect()
    }
}
