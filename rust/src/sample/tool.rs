//! `amostra` on the command line: the pictures, a walk and the measurements.

use super::view::*;
use crate::gfx::rl::{self, Image, Rect, RenderTexture};
use crate::prelude::*;
use std::path::Path;
use std::time::{Duration, Instant};

const EYE: Vec3 = v3(25.75, 1.6, -4.1);
const LOOK: Vec3 = v3(24.2, 1.02, -10.6);
/// Where he stands in the pictures, in the aisle, and what the camera looks at.
const FAR: (Vec3, Vec3) = (v3(25.35, 0.0, -7.75), v3(25.2, 1.2, -8.0));
const NEAR: (Vec3, Vec3) = (v3(25.62, 0.0, -5.75), v3(25.66, 1.55, -5.6));
const WHITE_INK: rl::Color = rl::Color { r: 255, g: 255, b: 255, a: 255 };

/// Name, what the sheet says (`{}` is his name), what to look at, Daniel, lamp and flashlight.
struct Shot {
    name: &'static str,
    title: &'static str,
    look: Vec3,
    him: Option<(Vec3, usize)>,
    dark: bool,
}

const SHOTS: [Shot; 6] = [
    Shot { name: "sala-acesa", title: "Sala acesa", look: LOOK, him: None, dark: false },
    Shot { name: "sala-lanterna", title: "Sala com lanterna", look: LOOK, him: None, dark: true },
    Shot { name: "daniel-medio-acesa", title: "{} a 3,7 m, sala acesa", look: FAR.1, him: Some((FAR.0, STANDING)), dark: false },
    Shot { name: "daniel-medio-lanterna", title: "{} a 3,7 m, lanterna", look: FAR.1, him: Some((FAR.0, STANDING)), dark: true },
    Shot {
        name: "daniel-perto-acesa",
        title: "{} a 1,7 m, sala acesa",
        look: NEAR.1,
        him: Some((NEAR.0, REACHING)),
        dark: false,
    },
    Shot {
        name: "daniel-perto-lanterna",
        title: "{} a 1,7 m, lanterna",
        look: NEAR.1,
        him: Some((NEAR.0, REACHING)),
        dark: true,
    },
];

fn camera_to(eye: Vec3, look: Vec3, dark: bool) -> Camera {
    let to = look.sub(eye);
    Camera {
        eye,
        yaw: yaw_of(to),
        pitch: to.y.atan2(to.x.hypot(to.z)),
        torch: if dark { PlayerTuning::default().flashlight_energy } else { 0.0 },
        torch_reach: 13.0,
        torch_angle: 27.0,
    }
}

/// The room of the game as it is today, with its lamp on or off and Daniel standing there.
fn set_game(game: &mut Game, him: Option<(Vec3, usize)>, dark: bool) {
    game.session.start_attempt();
    let o = &mut game.session.office;
    // The west door begins open, and in the sample they are all closed.
    for d in &mut o.doors {
        d.is_open = false;
        d.angle = 0.0;
    }
    for lamp in &mut o.lamps {
        lamp.level = if dark || lamp.spot.layers & L_SUPPORT == 0 { 0.0 } else { 1.0 };
    }
    o.arrived = him.is_some();
    if let Some((at, pose)) = him {
        let stance = if pose == REACHING { Stance::Reach } else { Stance::Walk };
        o.daniel.pose = Pose { at, yaw: yaw_of(EYE.sub(at)), stance, stride: 0.2, moving: false };
    }
}

fn enlarged(ui: &Interface, picture: rl::Texture, label: Option<&str>) -> RenderTexture {
    let target = rl::render_texture(960, 720);
    rl::begin_texture(target);
    paste(picture, 0.0, 0.0, 3.0);
    if let Some(label) = label {
        ui.text(label, 8.0, 8.0, 0.0, Anchor::Left, 2.0, WHITE_INK);
    }
    rl::end_texture();
    target
}

fn paste(picture: rl::Texture, x: f32, y: f32, scale: f32) {
    let (w, h) = (picture.width as f32, picture.height as f32);
    rl::draw_texture(
        picture,
        Rect { x: 0.0, y: 0.0, width: w, height: h },
        Rect { x, y, width: w * scale, height: h * scale },
        WHITE_INK,
    )
}

fn save(target: RenderTexture, folder: &Path, name: &str) -> bool {
    let saved = Image::from_render(target).is_some_and(|image| image.save(&folder.join(name).with_extension("png")));
    eprintln!("{name}: salvo = {saved}");
    saved
}

/// Every camera twice, and a sheet with all of them side by side.
fn photos(game: &mut Game, viewer: &Viewer, folder: &Path) -> bool {
    let Some(ui) = Interface::new(Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"))) else {
        return false;
    };
    let mut done = true;
    const CELL: (f32, f32) = (640.0, 480.0);
    const HEAD: f32 = 36.0;
    let sheet = rl::render_texture(CELL.0 as i32 * 4 + 24, (CELL.1 as i32 + HEAD as i32) * 3);
    rl::begin_texture(sheet);
    rl::clear(ink(0.03, 0.03, 0.03, 1.0));
    rl::end_texture();
    for (i, shot) in SHOTS.iter().enumerate() {
        let camera = camera_to(EYE, shot.look, shot.dark);
        set_game(game, shot.him, shot.dark);
        game.renderer.draw(&game.session.office, camera, 0.0);
        let him = shot.him.map(|(at, pose)| Presence { at, yaw: yaw_of(EYE.sub(at)), pose });
        viewer.draw(camera, if shot.dark { 0.0 } else { 1.0 }, him, 3.0 + i as f32);
        for (k, (when, screen)) in [("antes", game.renderer.screen), ("depois", viewer.screen)].into_iter().enumerate() {
            let Some(picture) = Image::from_render(screen) else {
                return false;
            };
            let picture = picture.texture();
            done &= save(enlarged(&ui, picture, None), folder, &format!("{}-{when}", shot.name));
            let x = CELL.0 * (i % 2 * 2 + k) as f32 + if i % 2 == 1 { 24.0 } else { 0.0 };
            let y = (CELL.1 + HEAD) * (i / 2) as f32;
            rl::begin_texture(sheet);
            paste(picture, x, y + HEAD, 2.0);
            let title = shot.title.replace("{}", &names().manager);
            let label = format!("{}: {title}", if k == 0 { "ANTES" } else { "DEPOIS" });
            ui.text(&label, x + 8.0, y + 5.0, 0.0, Anchor::Left, 2.0, WHITE_INK);
            rl::end_texture();
        }
    }
    done & save(sheet, folder, "comparacao")
}

/// Back and forth from the south end of the aisle to the door.
const ROUND: [Vec3; 4] = [v3(25.6, 0.0, -3.7), v3(25.6, 0.0, -12.2), v3(22.4, 0.0, -12.2), v3(25.6, 0.0, -12.2)];
const HIS_PACE: f32 = 0.9;

struct Walker {
    at: Vec3,
    yaw: f32,
    goal: usize,
    run: f32,
    walks: bool,
}

impl Walker {
    fn new() -> Walker {
        Walker { at: v3(25.6, 0.0, -10.4), yaw: PI, goal: 0, run: 0.0, walks: false }
    }

    fn step(&mut self, delta: f32, player: Vec3) {
        let near = flat_distance(self.at, player) < 1.2;
        let to = if self.walks && !near { ROUND[self.goal].sub(self.at) } else { player.sub(self.at) };
        self.yaw += angle_difference(self.yaw, yaw_of(to)) * (delta * 4.0).min(1.0);
        if self.walks && !near {
            self.at = move_toward_flat(self.at, ROUND[self.goal], HIS_PACE * delta);
            self.run += HIS_PACE * delta;
            if flat_distance(self.at, ROUND[self.goal]) < 0.05 {
                self.goal = (self.goal + 1) % ROUND.len();
            }
        }
    }

    /// Few poses per second come by themselves: there are only eight in a pair of steps.
    fn presence(&self, player: Vec3) -> Presence {
        let near = flat_distance(self.at, player) < 1.9;
        let pose = if near {
            REACHING
        } else if self.walks {
            WALK.start + (self.run / 1.25 * WALK.len() as f32) as usize % WALK.len()
        } else {
            STANDING
        };
        Presence { at: self.at, yaw: self.yaw, pose }
    }
}

fn present(screen: RenderTexture) {
    let (left, top, scale) = picture_frame(rl::screen_width() as f32, rl::screen_height() as f32);
    rl::begin_drawing();
    if left > 0.0 || top > 0.0 {
        rl::clear(ink(0.0, 0.0, 0.0, 1.0));
    }
    rl::copy_to_window(screen, (left as i32, top as i32), (320.0 * scale) as i32, (240.0 * scale) as i32);
    rl::show()
}

const KEY_L: i32 = 76;
const KEY_E: i32 = 69;
const KEY_ESCAPE: i32 = 256;

/// The player and the furniture are those of the game; only the picture is new.
fn walk(game: &mut Game, viewer: &Viewer) {
    set_game(game, None, true);
    let o = &mut game.session.office;
    o.without_daniel();
    o.player.at = v3(25.6, 0.0, -4.0);
    o.player.yaw = 0.0;
    o.player.battery.toggle(false);
    let mut him = Walker::new();
    let (mut lamp, mut time) = (true, 0.0_f32);
    let mut before = Instant::now();
    rl::follow_monitor();
    rl::disable_cursor();
    eprintln!("WASD e mouse andam; F lanterna; L luz da sala; E {} anda ou para; Esc sai", names().manager);
    while !rl::should_close() {
        let began = Instant::now();
        let presses = rl::poll_input();
        if presses.has(&[KEY_ESCAPE]) {
            break;
        }
        lamp ^= presses.has(&[KEY_L]);
        him.walks ^= presses.has(&[KEY_E]);
        let delta = before.elapsed().as_secs_f32().min(0.1);
        before = began;
        time += delta;
        // Nothing to use, throw or slam in the sample: the doors stay closed.
        let read = read_controls(rl::mouse().1, presses, rl::is_key_down);
        let o = &mut game.session.office;
        o.tick(
            delta,
            Controls {
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
                fire_pressed: false,
                slam_pressed: false,
                ..read
            },
        );
        o.cues.clear();
        him.step(delta, o.player.at);
        // The lamp fails now and then.
        let fails = (time * 1.7).sin() * (time * 0.61).sin() > 0.82 && (time * 23.0).sin() > 0.0;
        let level = if lamp && !fails { 1.0 } else { 0.0 };
        viewer.draw(game.camera(), level, Some(him.presence(game.session.office.player.at)), time);
        present(viewer.screen);
        std::thread::sleep(Duration::from_millis(33).saturating_sub(began.elapsed()))
    }
    rl::enable_cursor()
}

/// Processor time of this program so far, and its memory in kB. Only on Linux.
fn cost() -> Option<(f64, usize)> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    // The kernel counts in hundredths of a second.
    let ticks = fields.get(11)?.parse::<f64>().ok()? + fields.get(12)?.parse::<f64>().ok()?;
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let memory = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.split_whitespace().next()?.parse().ok()?;
    Some((ticks / 100.0, memory))
}

/// The camera turns in the same place with Daniel ahead and the flashlight on, drawn by one or the other.
fn measure(game: &mut Game, viewer: Option<&Viewer>, frames: u32, seconds: f32) {
    let mut times = Vec::new();
    let began = Instant::now();
    let start = cost();
    let wait = Duration::from_secs(1) / frames;
    while began.elapsed().as_secs_f32() < seconds {
        let now = Instant::now();
        let time = began.elapsed().as_secs_f32();
        let camera = camera_to(EYE, FAR.1.add(v3((time * 0.8).sin() * 2.5, 0.0, 0.0)), true);
        let screen = match viewer {
            Some(viewer) => {
                let pose = WALK.start + (time * 6.0) as usize % WALK.len();
                viewer.draw(camera, 1.0, Some(Presence { at: FAR.0, yaw: yaw_of(EYE.sub(FAR.0)), pose }), time);
                viewer.screen
            }
            None => {
                game.renderer.draw(&game.session.office, camera, 0.0);
                game.renderer.screen
            }
        };
        present(screen);
        rl::finish();
        times.push(now.elapsed());
        std::thread::sleep(wait.saturating_sub(now.elapsed()))
    }
    let took = began.elapsed().as_secs_f64();
    times.sort();
    let at = |part: usize| times[(times.len() - 1) * part / 100].as_secs_f64() * 1000.0;
    eprintln!("{} quadros: mediana {:.2} ms, 99% {:.2} ms", times.len(), at(50), at(99));
    if let (Some(a), Some(b)) = (start, cost()) {
        eprintln!("processador {:.1}% de um núcleo, memória {:.1} MB", (b.0 - a.0) / took * 100.0, b.1 as f64 / 1024.0)
    }
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// `amostra` with what comes after it. False when something failed.
pub fn sample(game: &mut Game, args: &[&str]) -> bool {
    let what = args.first().copied().unwrap_or("andar");
    let old_only = what == "medir" && args.get(1) == Some(&"antes");
    let began = Instant::now();
    let viewer = if old_only { None } else { Viewer::new(&game.session.office.solids) };
    if let Some(v) = &viewer {
        let mb = |bytes: usize| bytes as f64 / 1048576.0;
        let z = &v.size;
        eprintln!("amostra pronta em {:.0} ms ({})", milliseconds(began.elapsed()), z.took);
        eprintln!(
            "sala: {} triângulos, {:.2} MB; {}: {} triângulos, {:.2} MB em {} poses",
            z.room,
            mb(z.room_bytes),
            names().manager,
            z.him,
            mb(z.him_bytes),
            z.poses
        );
    } else if !old_only {
        eprintln!("deploy: a placa de vídeo recusou os shaders da amostra");
        return false;
    }
    match (what, &viewer) {
        ("fotos", Some(viewer)) => {
            let folder = Path::new(args.get(1).copied().unwrap_or("."));
            photos(game, viewer, folder)
        }
        ("andar", Some(viewer)) => {
            walk(game, viewer);
            true
        }
        ("medir", viewer) => {
            let frames = args.get(2).and_then(|n| n.parse().ok()).filter(|n| *n > 0).unwrap_or(30);
            let seconds = args.get(3).and_then(|n| n.parse().ok()).unwrap_or(15.0);
            set_game(game, Some((FAR.0, STANDING)), false);
            measure(game, viewer.as_ref(), frames, seconds);
            true
        }
        _ => {
            eprintln!("deploy: a amostra tem fotos [pasta], andar e medir <antes|depois> <quadros> <segundos>");
            false
        }
    }
}
