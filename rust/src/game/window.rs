//! The window around `Session`: keys, mouse, picture, sound and the file of preferences.

use crate::gfx::rl::{self, Owner};
use crate::high::gl::has_card;
use crate::prelude::*;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const KEY_SPACE: i32 = 32;
const KEY_A: i32 = 65;
const KEY_1: i32 = 49;
const KEY_B: i32 = 66;
const KEY_C: i32 = 67;
const KEY_D: i32 = 68;
const KEY_E: i32 = 69;
const KEY_F: i32 = 70;
const KEY_Q: i32 = 81;
const KEY_R: i32 = 82;
const KEY_S: i32 = 83;
const KEY_W: i32 = 87;
const KEY_ESCAPE: i32 = 256;
const KEY_ENTER: i32 = 257;
const KEY_TAB: i32 = 258;
const KEY_BACKSPACE: i32 = 259;
const KEY_RIGHT: i32 = 262;
const KEY_LEFT: i32 = 263;
const KEY_DOWN: i32 = 264;
const KEY_UP: i32 = 265;
const KEY_KEYPAD_0: i32 = 320;
const KEY_KEYPAD_ENTER: i32 = 335;
const KEY_LEFT_SHIFT: i32 = 340;
const KEY_LEFT_CONTROL: i32 = 341;
const KEY_RIGHT_SHIFT: i32 = 344;
const KEY_RIGHT_CONTROL: i32 = 345;

/// How often a menu looks at the keys, with the window in front and behind others. It draws only
/// when something changed.
const MENU_WAIT: Duration = Duration::from_millis(33);
const AWAY_WAIT: Duration = Duration::from_millis(100);
/// The picture of a menu is shown again this often, in case the system does not tell that something
/// covered the window.
const REFRESH: Duration = Duration::from_secs(1);

/// All that a menu shows: while it stays the same, so does the picture.
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    screen: Screen,
    in_options: bool,
    cursor: usize,
    rows: usize,
    settings: Settings,
    window: (i32, i32),
}

pub struct Game {
    pub session: Session,
    pub renderer: Renderer,
    pub audio: Audio,
    ui: Interface,
    /// What the renderer was made for: a quality of the high graphics, or None for the light ones.
    look: Option<Quality>,
    pace: Pace,
    font: Font,
    /// Where the preferences are kept; None when there is no home folder.
    settings_path: Option<PathBuf>,
    volume_now: f32,
    fullscreen_now: bool,
    captured: bool,
    shown: Option<Shown>,
    shown_at: Instant,
}

impl Game {
    /// None when the video card refuses even the light graphics. Needs the window open.
    pub fn new(seed: usize, mut settings: Settings, settings_path: Option<PathBuf>) -> Option<Game> {
        let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
        let has_card = has_card();
        let mut ui = Interface::new(font.clone())?;
        let (renderer, plan) = make_renderer(&mut ui, &font, &mut settings, has_card)?;
        let mut session = Session::new(&plan, seed);
        session.settings = settings;
        session.has_card = has_card;
        let mut game = Game {
            session,
            renderer,
            look: settings.look(has_card),
            pace: Pace::default(),
            font,
            audio: Audio::new(),
            ui,
            settings_path,
            volume_now: -1.0,
            fullscreen_now: false,
            captured: false,
            shown: None,
            shown_at: Instant::now(),
        };
        game.warm_up();
        Some(game)
    }

    /// Video drivers only finish the shaders when they draw for the first time: that happens here,
    /// flashlight included, and not in the first moment of the game.
    fn warm_up(&mut self) {
        let camera = Camera { torch: 1.0, ..self.camera() };
        self.renderer.draw(&self.session.office, camera, 0.0);
        rl::finish();
        self.pace = Pace::default()
    }

    /// Makes the graphics that the settings ask for, when they are others. False when not even the light
    /// ones can be made.
    pub fn change_look(&mut self) -> bool {
        let wanted = self.session.settings.look(self.session.has_card);
        if wanted == self.look {
            return true;
        }
        let is_made = match wanted {
            // Between two qualities of the same graphics only a few things change.
            Some(quality) if self.look.is_some() => {
                show_loading(&self.ui, &format!("Qualidade {}", quality.name()), 0.5);
                self.renderer.change_quality(quality)
            }
            _ => false,
        };
        if !is_made {
            rl::release(Owner::Look);
            rl::release(Owner::Quality);
            let Some((renderer, _)) = make_renderer(&mut self.ui, &self.font, &mut self.session.settings, self.session.has_card)
            else {
                return false;
            };
            self.renderer = renderer;
            // The bodies of the other one were still here while this one was made.
            rl::return_memory()
        }
        self.look = self.session.settings.look(self.session.has_card);
        self.shown = None;
        self.warm_up();
        true
    }

    /// The automatic choice gives up what this machine does not keep up with.
    fn watch_pace(&mut self, delta: f32) {
        let settings = &mut self.session.settings;
        let Some(speed) = self.pace.note(delta, settings.frame_limit) else { return };
        if self.session.has_card && settings.lighten(speed) {
            let now = match settings.look(true) {
                Some(quality) => format!("qualidade {}", quality.name()),
                None => "Leve".to_string(),
            };
            self.session.must_save = true;
            self.session.hud.notice = format!("Gráficos: {now}, para o jogo não engasgar. Muda em Opções.");
            self.session.hud.notice_left = 5.0
        }
    }

    /// Until the player leaves, or the pilot that plays in their place.
    pub fn run(&mut self, mut pilot: Option<&mut Pilot>) {
        rl::follow_monitor();
        let mut before = Instant::now();
        let mut due = before;
        while !rl::should_close() {
            let presses = rl::poll_input();
            let now = Instant::now();
            let delta = now.duration_since(before).as_secs_f32();
            before = now;
            let input = match &mut pilot {
                Some(pilot) => match pilot.input(&mut self.session, delta) {
                    Some(input) => input,
                    None => break,
                },
                None => self.read_input(presses),
            };
            let was_playing = self.session.screen == Screen::Playing;
            if !self.advance(delta, input) {
                break;
            }
            // The first one after a menu took as long as the menu did.
            if was_playing && self.session.screen == Screen::Playing && pilot.is_none() {
                self.watch_pace(delta)
            }
            if self.look != self.session.settings.look(self.session.has_card) {
                if !self.change_look() {
                    eprintln!("deploy: a placa de vídeo recusou os gráficos");
                    break;
                }
                before = Instant::now();
                due = before
            }
            let wait = if self.session.screen == Screen::Playing {
                self.draw();
                self.present();
                self.shown = None;
                Duration::from_secs(1) / self.session.settings.frame_limit
            } else {
                self.show_menu();
                if rl::is_focused() { MENU_WAIT } else { AWAY_WAIT }
            };
            if let Some(pilot) = &mut pilot {
                pilot.note(now.elapsed());
            }
            // The next one is counted from when this one was due, unless this one was late.
            due = (due + wait).max(Instant::now().min(now + wait));
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
        self.save_settings();
    }

    /// One frame, without the picture. Returns false when the player leaves.
    fn advance(&mut self, delta: f32, input: Input) -> bool {
        let before = self.session.screen;
        let attempts = self.session.attempts;
        self.session.advance(delta, input);
        // Before the cues: those are already of the new attempt.
        match self.session.hush(before, attempts) {
            Hush::Keep => {}
            Hush::Freeze => self.audio.hold(true),
            Hush::Thaw => self.audio.hold(false),
            Hush::Clear => self.audio.clear(),
        }
        self.pass_cues();
        if self.session.screen == Screen::Caught && before == Screen::Playing {
            self.audio.sting(S_CAUGHT, 0.0);
        }
        if self.session.screen == Screen::Won && before == Screen::Playing {
            self.audio.sting(S_VICTORY, -3.0);
        }
        self.apply_settings();
        if self.session.must_save {
            self.session.must_save = false;
            self.save_settings();
        }
        if self.session.screen != Screen::Paused {
            self.audio.update(&self.session.office, self.ear(), delta);
        }
        !self.session.wants_to_quit
    }

    /// Draws a menu only when it is different from what is already in the window.
    fn show_menu(&mut self) {
        let s = &self.session;
        let shown = Some(Shown {
            screen: s.screen,
            in_options: s.in_options,
            cursor: s.cursor,
            rows: s.rows().len(),
            settings: s.settings,
            window: (rl::screen_width(), rl::screen_height()),
        });
        if self.shown != shown {
            self.shown = shown;
            self.draw();
        } else if rl::is_minimized() || !(rl::was_uncovered() || self.shown_at.elapsed() >= REFRESH) {
            return;
        }
        self.present();
    }

    /// Volume, window and cursor, only when they change.
    fn apply_settings(&mut self) {
        let settings = self.session.settings;
        if settings.volume != self.volume_now {
            self.volume_now = settings.volume;
            self.audio.set_volume(settings.volume);
        }
        if settings.fullscreen != self.fullscreen_now {
            self.fullscreen_now = settings.fullscreen;
            rl::toggle_borderless();
        }
        let captured = self.session.screen == Screen::Playing;
        if captured != self.captured {
            self.captured = captured;
            if captured { rl::disable_cursor() } else { rl::enable_cursor() }
        }
    }

    pub fn save_settings(&self) {
        if let Some(path) = &self.settings_path
            && let Err(why) = write_settings(path, &self.session.settings)
        {
            eprintln!("deploy: não consegui gravar {}: {why}", path.display());
        }
    }

    fn read_input(&self, presses: rl::Presses) -> Input {
        let pressed = |keys: &[i32]| presses.has(keys);
        let click = !self.captured && presses.click;
        let (at, moved) = rl::mouse();
        let (left, top, scale) = window_frame();
        let use_key = pressed(&[KEY_E]);
        Input {
            controls: read_controls(moved, presses, rl::is_key_down),
            up: pressed(&[KEY_UP, KEY_W]),
            down: pressed(&[KEY_DOWN, KEY_S]),
            left: pressed(&[KEY_LEFT, KEY_A]),
            right: pressed(&[KEY_RIGHT, KEY_D]),
            confirm: use_key || pressed(&[KEY_ENTER, KEY_SPACE]),
            use_key,
            escape: pressed(&[KEY_ESCAPE]),
            pointer_x: (at.0 - left) / scale,
            pointer_y: (at.1 - top) / scale,
            pointer_moved: !self.captured && moved != (0.0, 0.0),
            click,
            // A click that is already over still moves the bar it fell on.
            drag: click || (!self.captured && rl::is_button_down(0)),
            focused: rl::is_focused(),
        }
    }

    fn ear(&self) -> Ear {
        Ear { at: self.session.office.eye(), yaw: self.session.office.player.yaw }
    }

    /// What the simulation asked to be heard.
    fn pass_cues(&mut self) {
        let mut cues = std::mem::take(&mut self.session.office.cues);
        let ear = self.ear();
        for cue in cues.drain(..) {
            self.audio.play(&cue, &self.session.office, ear);
        }
        // The empty list goes back, with the room it already has.
        self.session.office.cues = cues;
    }

    pub fn camera(&self) -> Camera {
        let camera = Camera {
            eye: v3(4.6, 1.5, -8.9),
            yaw: radians(60.0),
            pitch: 0.0,
            torch: 0.0,
            torch_reach: 13.0,
            torch_angle: 27.0,
            lit: 0.0,
        };
        if self.session.screen == Screen::Title {
            return camera;
        }
        let o = &self.session.office;
        let p = &o.player;
        let bob = if p.spot.is_none() { p.bob.sin().abs() * p.tuning.head_bob } else { 0.0 };
        let strong = ColleagueTuning::default();
        let (torch_reach, torch_angle) = match () {
            () if p.is_spare_light_on() => (strong.spare_light_range, strong.spare_light_angle),
            () if p.battery.is_empty() => (6.0, 36.0),
            () => (13.0, 27.0),
        };
        Camera {
            eye: o.eye().sub(v3(0.0, bob, 0.0)),
            yaw: p.yaw,
            // A glance down at the hand that goes to the pocket.
            pitch: p.pitch - 0.07 * (p.handset.raise * PI).sin(),
            torch: p.light_level() * p.tuning.flashlight_energy,
            torch_reach,
            torch_angle,
            lit: if p.is_spare_light_on() || p.battery.is_empty() || !p.battery.is_on { 0.0 } else { p.flicker.clamp(0.0, 1.0) },
        }
    }

    /// Draws the scene and the interface, without showing them yet.
    pub fn draw(&mut self) {
        // As many pixels as the window shows, for the letters to be as sharp as it can.
        if self.renderer.fit(window_frame().2 as i32) {
            self.ui.fit(self.renderer.scale)
        }
        let danger = match self.session.screen {
            Screen::Playing | Screen::Paused => {
                let o = &self.session.office;
                (o.tension * 0.8).max(o.fire.as_ref().map_or(0.0, |fire| fire.heat))
            }
            Screen::Caught => 1.0,
            _ => 0.0,
        };
        let camera = self.camera();
        let o = &self.session.office;
        if o.player.handset.is_in_hand() && self.session.screen != Screen::Title {
            self.ui.paint_phone(self.renderer.phone, &self.session.hud, o)
        }
        if o.pack.is_open {
            self.renderer.paint_things(o)
        }
        self.renderer.draw(&self.session.office, camera, danger);
        rl::begin_texture(self.renderer.screen);
        self.renderer.fit_interface();
        self.draw_interface();
        rl::end_texture();
    }

    fn draw_interface(&self) {
        let s = &self.session;
        let ui = &self.ui;
        let red = ink(0.86, 0.22, 0.17, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let green = ink(0.6, 0.85, 0.65, 1.0);
        let title = |text: &str, y, color| ui.text(text, 160.0, y, 0.0, Anchor::Middle, 2.0, color);
        let line = |text: &str, y, limit, color| ui.text(text, 160.0, y, limit, Anchor::Middle, 1.0, color);
        if matches!(s.screen, Screen::Playing | Screen::Paused) {
            ui.lay_phone_screen(self.renderer.phone, &s.office.player);
            if s.office.login.is_open && s.screen == Screen::Playing {
                ui.draw_login(&s.office)
            }
            if s.office.pack.is_open && s.screen == Screen::Playing {
                ui.draw_pack(&s.office, &s.hud, &self.renderer.things)
            }
            ui.draw_hud(&s.hud, &s.office, s.screen == Screen::Paused);
        }
        if s.screen == Screen::Paused {
            ui.fill(0.0, 0.0, 320.0, 240.0, ink(0.0, 0.0, 0.0, 0.72));
        }
        if s.in_options {
            title("OPÇÕES", 38.0, pale);
            self.draw_rows();
            return;
        }
        match s.screen {
            Screen::Title => {
                title("DEPLOY DE SEXTA", 38.0, red);
                let n = names();
                line(&format!("{}. Sexta, seis da tarde. O {} caiu.", n.company_long, n.deploy_system), 68.0, 300.0, pale);
                let keys = "WASD anda   Shift corre   Ctrl/C agacha\nE usa   F lanterna   Q bate a porta   Esc pausa\nTab celular   B mochila   1 a 4 põe na mão\nClique usa o que está na mão   R arremessa\nAgachado + E: embaixo das mesas";
                line(keys, 176.0, 0.0, grey);
            }
            Screen::Playing => {}
            Screen::Paused => {
                title("PAUSA", 50.0, pale);
                line(&s.colleagues_text(), 142.0, 312.0, grey);
                line(&s.office.objective(), 212.0, 296.0, green);
            }
            Screen::Caught => {
                ui.text(defeat_heading(s.reason, s.attempts), 160.0, 14.0, 316.0, Anchor::Middle, 2.0, red);
                line(&reason_text(s.reason), 180.0, 296.0, pale);
                // The last thing he says.
                if s.reason != Reason::Fire {
                    line(&s.hud.subtitle, 152.0, 300.0, ink(0.95, 0.72, 0.6, 1.0));
                }
            }
            // What is left of him stays in sight behind the text.
            Screen::Won => {
                ui.fill(0.0, 0.0, 320.0, 240.0, ink(0.05, 0.0, 0.0, 0.72));
                let (heading, rest) = victory_heading();
                title(heading, 16.0, ink(1.0, 0.82, 0.3, 1.0));
                line(rest, 40.0, 0.0, ink(1.0, 0.82, 0.3, 1.0));
                line(&victory_summary(), 56.0, 304.0, pale);
                let mut y = 76.0;
                for who in EVERYBODY {
                    y += line(&ending_line(who), y, 304.0, pale);
                }
                let fight = &s.office.showdown;
                let score = format!("Tempo: {}   Grampos: {} de {} no alvo", clock_text(s.play_time), fight.hits, fight.shots);
                line(&score, y.max(138.0) + 6.0, 0.0, green);
            }
        }
        self.draw_rows();
    }

    fn draw_rows(&self) {
        let ui = &self.ui;
        let settings = self.session.settings;
        let rows = self.session.rows();
        for (i, row) in rows.iter().enumerate() {
            let chosen = i == self.session.cursor;
            let color = if chosen { ink(1.0, 0.92, 0.6, 1.0) } else { ink(0.7, 0.7, 0.66, 1.0) };
            let label = if chosen && rows.len() > 1 { &format!("> {} <", row.label) } else { &row.label };
            ui.text(label, 160.0, row.y, 0.0, Anchor::Middle, 1.0, color);
            let ratio = match row.action {
                Action::Volume => settings.volume,
                Action::Sensitivity => (settings.mouse_sensitivity - MIN_SENSITIVITY) / (MAX_SENSITIVITY - MIN_SENSITIVITY),
                _ => continue,
            };
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH, 2.0, ink(0.3, 0.3, 0.3, 1.0));
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH * ratio, 2.0, color);
            ui.fill(SLIDER_LEFT + SLIDER_WIDTH * ratio - 2.0, row.y + 14.0, 4.0, 8.0, color);
        }
    }

    /// Puts the finished picture in the window, in whole multiples of its pixels when they fit.
    pub fn present(&mut self) {
        let (left, top, scale) = window_frame();
        self.shown_at = Instant::now();
        rl::begin_drawing();
        if left > 0.0 || top > 0.0 {
            rl::clear(ink(0.0, 0.0, 0.0, 1.0));
        }
        self.renderer.put_in_window((left as i32, top as i32), (320.0 * scale) as i32, (240.0 * scale) as i32);
        rl::show();
    }
}

/// `is_down` tells whether a key is down now.
pub fn read_controls(moved: (f32, f32), presses: rl::Presses, is_down: impl Fn(i32) -> bool) -> Controls {
    let slope = PlayerTuning::default().radians_per_pixel;
    let axis = |positive, negative| f32::from(is_down(positive)) - f32::from(is_down(negative));
    Controls {
        right: axis(KEY_D, KEY_A),
        ahead: axis(KEY_W, KEY_S),
        run: is_down(KEY_LEFT_SHIFT) || is_down(KEY_RIGHT_SHIFT),
        crouch: is_down(KEY_LEFT_CONTROL) || is_down(KEY_RIGHT_CONTROL) || is_down(KEY_C),
        use_pressed: presses.has(&[KEY_E]),
        use_held: is_down(KEY_E),
        light_pressed: presses.has(&[KEY_F]),
        throw_pressed: presses.has(&[KEY_R]),
        fire_pressed: presses.click,
        fire_held: rl::is_button_down(0),
        slam_pressed: presses.has(&[KEY_Q]),
        phone_pressed: presses.has(&[KEY_TAB]),
        pack_pressed: presses.has(&[KEY_B]),
        typed: typed_in(presses),
        enter_pressed: presses.has(&[KEY_ENTER, KEY_KEYPAD_ENTER]),
        slot_pressed: (0..PACK_SLOTS).find(|slot| presses.has(&[KEY_1 + *slot as i32])),
        step: i32::from(presses.has(&[KEY_D, KEY_RIGHT])) - i32::from(presses.has(&[KEY_A, KEY_LEFT])),
        turn: -moved.0 * slope,
        tilt: -moved.1 * slope,
    }
}

/// The letters come apart from the keys: the order of the keys tells where among them something was erased.
fn typed_in(presses: rl::Presses) -> Typed {
    let mut typed = Typed::default();
    let mut letters = presses.letters();
    for key in presses.keys() {
        if key == KEY_BACKSPACE {
            typed.erase()
        } else if is_written(key)
            && let Some(letter) = letters.next()
        {
            typed.push(letter)
        }
    }
    letters.for_each(|letter| typed.push(letter));
    typed
}

/// Whether a key gives a letter: the ones of the keyboard itself, and the numbers beside it.
fn is_written(key: i32) -> bool {
    (KEY_SPACE..KEY_ESCAPE).contains(&key) || (KEY_KEYPAD_0..KEY_KEYPAD_ENTER).contains(&key)
}

/// The renderer that the settings ask for, and the floor without its meshes. What the video card refuses
/// in the high graphics leaves the light ones, and the settings say so.
fn make_renderer(ui: &mut Interface, font: &Font, settings: &mut Settings, has_card: bool) -> Option<(Renderer, Plan)> {
    // The canvas of the renderer that is no more goes with it.
    rl::release(Owner::Canvas);
    ui.fit(1);
    if let Some(quality) = settings.look(has_card) {
        let scale = (window_frame().2 as i32).clamp(2, 6);
        rl::owned_by(Owner::Look, || ui.fit(scale));
        let mut show = |part| show_loading(ui, "Preparando os gráficos", part);
        show(0.0);
        let mut plan = Plan::build(font.clone());
        let made = Renderer::new(&mut plan, Some(quality), &mut Loading::new(&mut show));
        ui.fit(1);
        if let Some(renderer) = made {
            return Some((renderer, plan));
        }
        eprintln!("deploy: a placa de vídeo recusou os gráficos no Alto; vai o Leve");
        rl::release(Owner::Look);
        rl::release(Owner::Quality);
        rl::release(Owner::Canvas);
        settings.graphics = Graphics::Light
    }
    let mut plan = Plan::build(font.clone());
    let renderer = Renderer::new(&mut plan, None, &mut Loading::new(&mut |_| {}))?;
    Some((renderer, plan))
}

fn window_frame() -> (f32, f32, f32) {
    picture_frame(rl::screen_width() as f32, rl::screen_height() as f32)
}

/// Where the picture goes in a window of this size: left, top and size of each pixel.
pub fn picture_frame(width: f32, height: f32) -> (f32, f32, f32) {
    let mut scale = (width / 320.0).min(height / 240.0);
    if scale >= 1.0 {
        scale = scale.floor();
    }
    (((width - 320.0 * scale) * 0.5).floor(), ((height - 240.0 * scale) * 0.5).floor(), scale)
}
