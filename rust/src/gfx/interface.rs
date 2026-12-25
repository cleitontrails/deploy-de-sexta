//! Text and rectangles over the picture, in blocks of 320x240 whatever its size.

use super::icons::{ICONS, fine_icon};
use super::rl::{self, Color, Image, Owner, Rect, Texture};
use crate::prelude::*;
use std::cell::RefCell;

pub struct Interface {
    pub(super) font: Font,
    letters: Texture,
    icons: [Texture; ICONS],
    /// The same as sharp as the picture, in the high graphics.
    fine: Option<Fine>,
    /// The letters of the last text, used again for the next.
    layout: RefCell<Layout>,
    /// The shape of the picture that is being drawn on.
    pub frame: Frame,
}

/// The letters and the icons for a picture with `scale` pixels for each one of the 320 by 240.
struct Fine {
    scale: i32,
    /// For the texts of size 1 and 2.
    letters: [Texture; 2],
    icons: [Texture; ICONS],
}

#[derive(Clone, Copy, PartialEq)]
pub enum Anchor {
    Left,
    Middle,
}

const PROMPT_TOP: f32 = 136.0;
const PROMPT_WIDTH: f32 = 280.0;

pub const SUBTITLE_WIDTH: f32 = 300.0;

/// Where the last line of a subtitle ends: over whatever is told at the bottom of the screen.
pub fn subtitle_bottom(fights: bool) -> f32 {
    if fights { STAPLES_TOP - 1.0 } else { 194.0 }
}

/// Under the last line of the prompt, which may take more than one.
pub fn slam_hint_top(font: &Font, prompt: &str, limit: f32) -> f32 {
    PROMPT_TOP + font.layout(prompt, limit, true).height + 2.0
}

/// The phone, from 0 in the pocket to 1 in front of the eyes. It is drawn over everything else.
pub fn phone_panel(frame: Frame, phone: f32) -> Rect {
    let (right, down) = frame.corner();
    Rect { x: right + 186.0, y: down + 244.0 - 94.0 * phone, width: 126.0, height: 96.0 }
}

/// Where the staples left are told: in the column of the battery, where the phone never gets.
pub const STAPLES_LEFT: f32 = 8.0;
pub const STAPLES_TOP: f32 = 183.0;

/// Middle and widest line of what is told in the middle of the picture: beside the phone, which begins at `busy`,
/// when it is up and there is no room for both.
pub fn text_column(frame: Frame, busy: Option<f32>, wide: f32) -> (f32, f32) {
    let middle = frame.width * 0.5;
    match busy {
        Some(busy) if middle + SUBTITLE_WIDTH * 0.5 > busy - 4.0 => (busy * 0.5, wide.min(busy - 8.0)),
        _ => (middle, wide),
    }
}

/// A colour from 0 to 1.
pub fn ink(r: f32, g: f32, b: f32, a: f32) -> Color {
    let byte = |level: f32| (level * 255.0) as u8;
    Color { r: byte(r), g: byte(g), b: byte(b), a: byte(a) }
}

fn texture_of(file: &[u8]) -> Option<Texture> {
    Some(Image::from_png(file)?.texture())
}

fn smooth(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    let texture = rl::texture_from(pixels, width);
    crate::high::gl::filter(texture.id, true);
    texture
}

impl Interface {
    /// None when a picture cannot be read.
    pub fn new(font: Font) -> Option<Interface> {
        macro_rules! texture {
            ($path:literal) => {
                texture_of(include_bytes!(concat!("../../../assets/", $path, ".png")))?
            };
        }
        Some(Interface {
            font,
            letters: texture!("fonts/deploy_pixel"),
            icons: [
                texture!("textures/badge"),
                texture!("textures/icon_receipt"),
                texture!("textures/icon_light"),
                texture!("textures/icon_phone"),
                texture!("textures/icon_door"),
            ],
            fine: None,
            layout: RefCell::default(),
            frame: Frame::default(),
        })
    }

    /// Gets ready for a picture of this scale; 1 is the one of the light graphics, with the letters in pixels.
    pub fn fit(&mut self, scale: i32) {
        if self.fine.as_ref().map_or(1, |fine| fine.scale) == scale.max(1) {
            return;
        }
        self.fine = None;
        rl::release(Owner::Letters);
        if scale > 1 {
            self.fine = rl::owned_by(Owner::Letters, || self.fine_of(scale))
        }
    }

    fn fine_of(&self, scale: i32) -> Option<Fine> {
        let sheet = |size: i32| {
            let inside = fine_letters(&self.font, size as usize)?;
            // From full to nothing in the pixel where the ink ends.
            let part = |inside: f32| (inside * size as f32 + 0.5).clamp(0.0, 1.0);
            let mut pixels: Vec<[u8; 4]> = inside.into_iter().map(|i| [255, 255, 255, (part(i) * 255.0) as u8]).collect();
            Some(smooth(&mut pixels, FONT_WIDTH as usize * size as usize))
        };
        let letters = [sheet(scale)?, sheet(scale * 2)?];
        let side = 16 * scale as usize;
        Some(Fine { scale, letters, icons: std::array::from_fn(|i| smooth(&mut fine_icon(i, side), side)) })
    }

    /// Draws a block straight on the window, in the place where the menus go.
    pub fn on_window(&self, frame: Frame, draw: impl FnOnce()) {
        let ((right, down), scale) = (frame.middle(), frame.scale);
        let (left, top) = (frame.left + right * scale, frame.top + down * scale);
        rl::flush();
        rl::enter_place();
        rl::move_drawing(left, top, 0.0);
        rl::scale_drawing(scale, scale, 1.0);
        draw();
        rl::flush();
        rl::leave_place()
    }

    pub fn fill(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        let place = match &self.fine {
            Some(fine) => snapped(Rect { x, y, width, height }, fine.scale as f32),
            // As the pixels are, whole.
            None => Rect { x: x.trunc(), y: y.trunc(), width: width.trunc(), height: height.trunc() },
        };
        rl::rectangle(place, color);
    }

    /// `x` is the left side or the middle of the text. Returns the height it took.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, text: &str, x: f32, y: f32, limit: f32, anchor: Anchor, scale: f32, color: Color) -> f32 {
        let mut layout = self.layout.borrow_mut();
        self.font.layout_into(text, limit / scale, anchor == Anchor::Middle, &mut layout);
        let left = if anchor == Anchor::Middle { (x - layout.width * scale * 0.5).floor() } else { x };
        let (sheet, size, drop) = match &self.fine {
            Some(fine) if scale > 1.0 => (fine.letters[1], fine.scale as f32 * 2.0, 0.6),
            Some(fine) => (fine.letters[0], fine.scale as f32, 0.7),
            None => (self.letters, 1.0, 1.0),
        };
        // A shadow keeps it readable over anything.
        for (shift, color) in [(scale * drop, ink(0.0, 0.0, 0.0, 0.8)), (0.0, color)] {
            for l in &layout.letters {
                let g = l.glyph;
                let to = Rect {
                    x: left + l.x * scale + shift,
                    y: y + l.y * scale + shift,
                    width: g.width * scale,
                    height: g.height * scale,
                };
                let from = Rect { x: g.x * size, y: g.y * size, width: g.width * size, height: g.height * size };
                rl::draw_texture(sheet, from, to, color);
            }
        }
        layout.height * scale
    }

    pub fn width_of(&self, text: &str) -> f32 {
        self.font.layout(text, 0.0, false).width
    }

    /// A centred text of the usual size.
    fn line(&self, text: &str, x: f32, y: f32, limit: f32, color: Color) {
        self.text(text, x, y, limit, Anchor::Middle, 1.0, color);
    }

    /// One of the things carried, in the row at the bottom.
    fn icon(&self, which: usize, x: f32, alpha: f32) {
        let t = self.fine.as_ref().map_or(self.icons[which], |fine| fine.icons[which]);
        let whole = Rect { x: 0.0, y: 0.0, width: t.width as f32, height: t.height as f32 };
        rl::draw_texture(t, whole, Rect { x, y: 218.0, width: 16.0, height: 16.0 }, ink(1.0, 1.0, 1.0, alpha));
    }

    /// Centred, with its last line ending at `bottom`.
    fn text_above(&self, text: &str, x: f32, bottom: f32, limit: f32, color: Color) {
        self.line(text, x, bottom - self.font.layout(text, limit, true).height, limit, color);
    }

    /// What to notice, at the top.
    fn draw_notice(&self, h: &Hud, (middle, limit): (f32, f32), sway: f32) {
        if h.notice_left > 0.0 {
            self.line(&h.notice, middle + sway, 16.0, limit, ink(0.86, 0.86, 0.8, 1.0));
        }
    }

    /// Each part by its side of the picture. The pause shows the objective by itself, where the subtitles would be.
    pub fn draw_hud(&self, h: &Hud, o: &Office, paused: bool) {
        // Over the open backpack there is only what does not wait; the messages are in `draw_pack`.
        if o.pack.is_open && !paused {
            self.in_middle(|| {
                self.draw_notice(h, (160.0, PROMPT_WIDTH), 0.0);
                if let Some(fire) = &o.fire {
                    self.draw_fire(fire, (160.0, PROMPT_WIDTH), 0.0)
                }
            });
            if let Some(fire) = &o.fire {
                self.draw_heat(fire, 0.0)
            }
            return;
        }
        let sway = if h.shake_left > 0.0 { (h.shake_left * 62.8).sin().round() * (h.shake_left * 1.6).ceil() } else { 0.0 };
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let frame = self.frame;
        let ((aside, half), (_, low)) = (frame.middle(), frame.corner());
        // The phone in the hand takes the right side of the screen, and the one with a message its corner.
        let hand = o.player.handset.raise;
        let in_hand = (hand > 0.0).then(|| phone_corner(frame).0 - 2.0);
        let with_message = in_hand.or((h.phone > 0.0).then(|| phone_panel(frame, h.phone).x));
        let column = |wide: f32| text_column(frame, in_hand, wide);
        if o.player.spot.is_none() && !o.login.is_open && o.player.passage.is_none() {
            self.in_middle(|| {
                if o.showdown.is_on() && hand <= 0.0 {
                    self.draw_sights(o, sway)
                } else {
                    self.fill(159.0 + sway, 119.0, 2.0, 2.0, ink(0.8, 0.8, 0.75, 0.45));
                }
            })
        }
        self.moved((0.0, low), || {
            self.draw_battery(&o.player.battery, sway);
            self.draw_belongings(o, sway);
            self.draw_exposure(o, sway)
        });
        let s = o.player.stamina;
        if s.ratio() < 0.99 {
            let color = if s.exhausted { ink(0.7, 0.2, 0.15, 1.0) } else { ink(0.7, 0.72, 0.68, 1.0) };
            self.moved((aside, low), || {
                self.fill(130.0 + sway, 230.0, 60.0, 2.0, ink(0.1, 0.1, 0.1, 0.7));
                self.fill(130.0 + sway, 230.0, 60.0 * s.ratio(), 2.0, color)
            })
        }
        if hand <= 0.0 && !o.login.is_open {
            self.moved(frame.corner(), || self.draw_hand(o, sway))
        }
        if o.showdown.is_on() {
            self.draw_fight(o, with_message, sway)
        }
        if let Some(fire) = &o.fire {
            self.draw_fire(fire, column(PROMPT_WIDTH), sway);
            self.draw_heat(fire, sway)
        }
        let prompt = o.prompt();
        let (middle, limit) = column(PROMPT_WIDTH);
        self.line(&prompt, middle + sway, PROMPT_TOP + half, limit, pale);
        if o.can_slam_now() {
            let y = slam_hint_top(&self.font, &prompt, limit) + half;
            self.line("[Q] Bater a porta", middle + sway, y, limit, ink(1.0, 0.8, 0.4, 1.0));
        }
        if h.subtitle_left > 0.0 && !paused {
            let bottom = subtitle_bottom(o.showdown.is_on()) + low;
            let (middle, limit) = text_column(frame, if h.is_urgent { with_message } else { in_hand }, SUBTITLE_WIDTH);
            self.text_above(&h.subtitle, middle + sway, bottom, limit, ink(0.95, 0.72, 0.6, 1.0));
        }
        // The login would be under it.
        if h.objective_left > 0.0 && !paused && !o.login.is_open {
            self.line(&h.objective, middle + sway, 46.0, limit, ink(0.6, 0.85, 0.65, 1.0));
        }
        self.draw_notice(h, (middle, limit), sway);
        // With the phone already in the hand, the message is on its screen.
        if h.phone > 0.0 && hand <= 0.0 {
            let Rect { x, y, width, height } = phone_panel(frame, h.phone);
            let x = x + sway;
            self.fill(x, y, width, height, ink(0.25, 0.26, 0.28, 1.0));
            self.fill(x + 1.0, y + 1.0, 124.0, 95.0, ink(0.07, 0.07, 0.08, 1.0));
            self.fill(x + 4.0, y + 5.0, 118.0, 91.0, ink(0.13, 0.19, 0.24, 1.0));
            let cold = ink(0.55, 0.85, 0.95, 1.0);
            self.text(&h.sender, x + 8.0, y + 7.0, 110.0, Anchor::Left, 1.0, cold);
            self.text(&h.message, x + 8.0, y + 20.0, 110.0, Anchor::Left, 1.0, pale);
        }
    }

    /// How long the stairs still take to burn.
    fn draw_fire(&self, fire: &Fire, (middle, limit): (f32, f32), sway: f32) {
        let left = fire.seconds_left();
        let color = if left < 10.0 { ink(1.0, 0.3, 0.2, 1.0) } else { ink(1.0, 0.7, 0.25, 1.0) };
        self.line(&format!("O fogo chega à saída em {:.0} s", left.ceil()), middle + sway, 3.0, limit, color);
    }

    /// How much the player still takes, at the bottom.
    fn draw_heat(&self, fire: &Fire, sway: f32) {
        if fire.heat > 0.0 {
            self.moved((self.frame.middle().0, self.frame.corner().1), || {
                self.fill(130.0 + sway, 226.0, 60.0, 2.0, ink(0.1, 0.1, 0.1, 0.7));
                self.fill(130.0 + sway, 226.0, 60.0 * fire.heat, 2.0, ink(1.0, 0.45, 0.1, 1.0));
            })
        }
    }

    /// Four bars around the middle, red when the shot would hit.
    fn draw_sights(&self, o: &Office, sway: f32) {
        let color = if o.aim().1 { ink(1.0, 0.25, 0.2, 1.0) } else { ink(0.9, 0.9, 0.85, 0.8) };
        let gap = 3.0 + (o.showdown.recoil() * 5.0).round();
        for (x, y, width, height) in
            [(-gap - 4.0, -0.5, 4.0, 1.0), (gap, -0.5, 4.0, 1.0), (-0.5, -gap - 4.0, 1.0, 4.0), (-0.5, gap, 1.0, 4.0)]
        {
            self.fill((160.0 + x + sway).floor(), (120.0 + y).floor(), width, height, color);
        }
    }

    /// How much he still takes, at the top, and what is left in the gun.
    fn draw_fight(&self, o: &Office, phone: Option<f32>, sway: f32) {
        let s = &o.showdown;
        let row = |x: f32, y: f32, all: usize, left: usize, color: Color| {
            for i in 0..all {
                let shade = if i < left { color } else { ink(0.2, 0.2, 0.2, 0.9) };
                self.fill(x + 9.0 * i as f32 + sway, y, 7.0, 5.0, shade);
            }
        };
        let name = &names().manager;
        let centre = self.frame.width * 0.5;
        let half = (self.font.layout(name, 0.0, false).width + 6.0 + 9.0 * s.tuning.hits_to_fell as f32) * 0.5;
        // In whole pixels, or letters would lose some of theirs.
        let half = half.floor();
        self.text(name, centre - half + sway, 3.0, 0.0, Anchor::Left, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        let bars = centre + half - 9.0 * s.tuning.hits_to_fell as f32;
        row(bars, 6.0, s.tuning.hits_to_fell, s.hits_left(), ink(0.85, 0.12, 0.1, 1.0));
        let yellow = ink(1.0, 0.8, 0.2, 1.0);
        let label = "Grampos";
        let width = self.font.layout(label, 0.0, false).width;
        let low = self.frame.corner().1;
        self.text(label, STAPLES_LEFT + sway, STAPLES_TOP + low, 0.0, Anchor::Left, 1.0, yellow);
        row(STAPLES_LEFT + width + 5.0, STAPLES_TOP + low + 3.0, s.tuning.magazine, s.staples, yellow);
        let (middle, limit) = text_column(self.frame, phone, PROMPT_WIDTH);
        self.line(&o.staples_hint(), middle + sway, 160.0 + self.frame.middle().1, limit, yellow);
    }

    /// From how far he would see the player, over the battery; and how long a dark sector still lasts.
    fn draw_exposure(&self, o: &Office, sway: f32) {
        if o.showdown.has_fallen() || (!o.daniel.active && !o.player.battery.is_on) {
            return;
        }
        let (text, danger) = o.exposure();
        let color = match danger {
            Danger::Found => ink(1.0, 0.35, 0.25, 1.0),
            Danger::High => ink(1.0, 0.7, 0.25, 1.0),
            Danger::Usual => ink(0.7, 0.7, 0.66, 0.9),
            Danger::Low => ink(0.45, 0.75, 0.55, 1.0),
        };
        self.text(&text, 8.0 + sway, 207.0, 0.0, Anchor::Left, 1.0, color);
        if let Some(i) = sector_of(o.player.at)
            && o.breakers[i].dark_left > 0.0
        {
            let text = format!("Setor sem luz: {:.0} s", o.breakers[i].dark_left.ceil());
            self.text(&text, 8.0 + sway, 195.0, 0.0, Anchor::Left, 1.0, ink(0.55, 0.7, 1.0, 1.0));
        }
    }

    fn draw_battery(&self, b: &Battery, sway: f32) {
        let alpha = if b.is_on || b.is_low() { 0.9 } else { 0.45 };
        self.fill(8.0 + sway, 224.0, 24.0, 9.0, ink(0.05, 0.05, 0.05, 0.8 * alpha));
        self.fill(32.0 + sway, 227.0, 2.0, 3.0, ink(0.4, 0.4, 0.38, alpha));
        let lit = (b.ratio() * 4.0).ceil() as usize;
        for i in 0..4 {
            let color = if i >= lit {
                ink(0.2, 0.2, 0.2, alpha)
            } else if b.is_low() {
                ink(0.8, 0.2, 0.15, alpha)
            } else {
                ink(0.75, 0.74, 0.6, alpha)
            };
            self.fill(10.0 + 5.0 * i as f32 + sway, 226.0, 4.0, 5.0, color);
        }
    }

    fn draw_belongings(&self, o: &Office, sway: f32) {
        let c = &o.colleagues;
        if o.mission.has_badge {
            self.icon(0, 40.0 + sway, 1.0);
        }
        if c.report.has_receipt && !c.report.attached {
            self.icon(1, 60.0 + sway, 1.0);
        }
        if o.player.spare_light > 0.0 {
            let strength = if o.player.is_spare_light_on() { 1.0 } else { 0.6 };
            let left = (16.0 * o.player.spare_light / c.tuning.spare_light_seconds).ceil();
            self.icon(2, 79.0 + sway, strength);
            self.fill(79.0 + sway, 235.0, left, 2.0, ink(1.0, 0.88, 0.5, strength));
        }
        if c.roster.help(Who::Meeting) == Help::Ready {
            self.icon(3, 98.0 + sway, 1.0);
        }
        if c.roster.help(Who::Contract) == Help::Ready {
            self.icon(4, 117.0 + sway, 1.0);
        }
    }
}
