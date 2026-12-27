//! A tela do celular: a barra de estado, a página, as teclas e as abas, pintadas numa textura própria e
//! depois assentadas sobre o aparelho que o jogador segura.

use super::interface::{Anchor, Interface, ink};
use super::rl::{self, Color, Rect, RenderTexture};
use crate::prelude::*;

const WIDTH: f32 = PHONE_SCREEN.0;
const HEIGHT: f32 = PHONE_SCREEN.1;
/// The screen comes on when it is already turned to the face.
const LIT_FROM: f32 = 0.5;
pub const PHONE_STATUS: f32 = 12.0;
const TABS_TOP: f32 = HEIGHT - 12.0;
/// Onde começa e onde acaba o texto de uma página.
pub const PAGE_TOP: f32 = 26.0;
pub const PAGE_BOTTOM: f32 = PHONE_KEYS_TOP - 1.0;
const TEXT_LEFT: f32 = 3.0;
pub const PAGE_WIDTH: f32 = WIDTH - 6.0;
const ENTRY_GAP: f32 = 5.0;
pub const LEGEND_HEIGHT: f32 = 60.0;
pub const DIAGRAM_ROW: f32 = 18.0;

/// As teclas de cada página, no rodapé.
pub fn page_keys(page: PhonePage) -> &'static str {
    match page {
        PhonePage::Map => "Z zoom X centro Espaço>",
        _ => "Setas rolam    Espaço >",
    }
}

fn bar() -> Color {
    ink(0.1, 0.17, 0.19, 1.0)
}

fn pale() -> Color {
    ink(0.86, 0.88, 0.8, 1.0)
}

fn dim() -> Color {
    ink(0.55, 0.64, 0.64, 1.0)
}

/// In whole pixels, with the steps.
pub fn phone_sway(p: &Player) -> (f32, f32) {
    let pace = (p.velocity.length() / p.tuning.walk_speed).min(1.0);
    ((p.bob.sin() * 2.0 * pace).round(), (-(p.bob.sin().abs()) * 2.0 * pace).round())
}

/// The clock of the phone: the match begins at six in the evening.
pub fn phone_clock(elapsed: f32) -> String {
    let minutes = (elapsed / 60.0) as usize;
    format!("{}:{:02}", 18 + minutes / 60, minutes % 60)
}

impl Interface {
    /// Before anything else is drawn in the picture.
    pub fn paint_phone(&self, target: RenderTexture, o: &Office) {
        rl::begin_texture(target);
        let scale = target.texture.width as f32 / WIDTH;
        rl::scale_drawing(scale, scale, 1.0);
        self.fill(0.0, 0.0, WIDTH, HEIGHT, ink(0.04, 0.07, 0.08, 1.0));
        let hand = &o.player.handset;
        let page = hand.page;
        if page == PhonePage::Map {
            self.paint_map(o)
        } else {
            self.paint_page(o)
        }
        // Por cima do que do mapa passa do quadro dele.
        self.fill(0.0, 0.0, WIDTH, PHONE_STATUS, bar());
        self.paint_status(o);
        if page != PhonePage::Map || !hand.whole_floor {
            let title = match page {
                PhonePage::Map => map_title(o.player.at),
                PhonePage::Messages => "Mensagens".to_string(),
                PhonePage::Clues => "Pistas".to_string(),
                PhonePage::Objectives => "O que fazer".to_string(),
            };
            self.fill(0.0, PHONE_STATUS, WIDTH, PAGE_TOP - PHONE_STATUS - 2.0, ink(0.04, 0.07, 0.08, 1.0));
            self.text(&title, TEXT_LEFT, PHONE_STATUS, 0.0, Anchor::Left, 1.0, ink(1.0, 0.92, 0.45, 1.0));
        }
        self.fill(0.0, PHONE_KEYS_TOP, WIDTH, HEIGHT - PHONE_KEYS_TOP, ink(0.04, 0.07, 0.08, 1.0));
        self.text(page_keys(page), WIDTH * 0.5, PHONE_KEYS_TOP, 0.0, Anchor::Middle, 1.0, dim());
        self.paint_tabs(page);
        rl::end_texture();
    }

    fn paint_status(&self, o: &Office) {
        self.text(&phone_clock(o.elapsed), TEXT_LEFT, 0.0, 0.0, Anchor::Left, 1.0, dim());
        let unread = o.unread_messages();
        // O que não podia esperar pisca.
        if unread > 0 && (!o.speech.has_urgent() || (o.elapsed * 3.0).fract() < 0.6) {
            let gold = ink(1.0, 0.8, 0.3, 1.0);
            let (x, y) = (48.0, 3.0);
            self.fill(x, y, 11.0, 7.0, gold);
            for step in 1..5 {
                self.fill(x + step as f32, y + step as f32 * 0.75, 1.0, 1.0, bar());
                self.fill(x + 10.0 - step as f32, y + step as f32 * 0.75, 1.0, 1.0, bar())
            }
            self.text(&unread.to_string(), x + 14.0, 0.0, 0.0, Anchor::Left, 1.0, gold);
        }
        // A lanterna, que volta quando a mão ficar livre, e a carga dela.
        let battery = &o.player.battery;
        let lamp = if o.player.handset.relight { ink(1.0, 0.95, 0.6, 1.0) } else { ink(0.35, 0.4, 0.4, 1.0) };
        self.fill(WIDTH - 41.0, 4.0, 5.0, 4.0, lamp);
        self.fill(WIDTH - 36.0, 3.0, 3.0, 6.0, lamp);
        self.fill(WIDTH - 27.0, 2.0, 22.0, 8.0, dim());
        self.fill(WIDTH - 26.0, 3.0, 20.0, 6.0, bar());
        self.fill(WIDTH - 5.0, 4.0, 2.0, 4.0, dim());
        let lit = (battery.ratio() * 4.0).ceil() as usize;
        let color = if battery.is_low() { ink(0.95, 0.3, 0.22, 1.0) } else { pale() };
        for i in 0..lit {
            self.fill(WIDTH - 25.0 + 5.0 * i as f32, 4.0, 3.0, 4.0, color)
        }
    }

    fn paint_tabs(&self, page: PhonePage) {
        self.fill(0.0, TABS_TOP, WIDTH, HEIGHT - TABS_TOP, bar());
        let wide = WIDTH / PHONE_PAGES.len() as f32;
        for (i, (of, name)) in PHONE_PAGES.iter().enumerate() {
            let x = wide * i as f32;
            let color = if *of == page {
                self.fill(x, TABS_TOP, wide, HEIGHT - TABS_TOP, pale());
                ink(0.04, 0.07, 0.08, 1.0)
            } else {
                dim()
            };
            self.text(name, x + wide * 0.5, TABS_TOP, 0.0, Anchor::Middle, 1.0, color);
        }
    }

    /// A altura de uma entrada, com o que vem junto.
    fn entry_height(&self, e: &Entry) -> f32 {
        let tall = |text: &str| if text.is_empty() { 0.0 } else { self.font.layout(text, PAGE_WIDTH, false).height };
        let extra = match e.extra {
            Extra::Nothing => 0.0,
            Extra::Diagram => DIAGRAM_ROW * CABLES as f32,
            Extra::Legend => LEGEND_HEIGHT,
        };
        tall(&e.heading) + tall(&e.text) + extra
    }

    /// Da entrada em que a rolagem está até onde couber; uma seta diz que há mais.
    fn paint_page(&self, o: &Office) {
        let hand = &o.player.handset;
        let entries = o.page_entries(hand.page);
        let first = hand.scroll.min(entries.len().saturating_sub(1));
        let mut y = PAGE_TOP;
        let mut shown = first;
        for e in &entries[first..] {
            let tall = self.entry_height(e);
            if y + tall > PAGE_BOTTOM - 6.0 && shown > first {
                break;
            }
            let (head, body) = match e.tone {
                Tone::Plain => (ink(0.55, 0.85, 0.95, 1.0), pale()),
                Tone::Gold => (ink(1.0, 0.8, 0.3, 1.0), pale()),
                Tone::Done => (ink(0.4, 0.75, 0.5, 1.0), dim()),
            };
            if !e.heading.is_empty() {
                y += self.text(&e.heading, TEXT_LEFT, y, PAGE_WIDTH, Anchor::Left, 1.0, head);
            }
            if !e.text.is_empty() {
                y += self.text(&e.text, TEXT_LEFT, y, PAGE_WIDTH, Anchor::Left, 1.0, body);
            }
            match e.extra {
                Extra::Nothing => {}
                Extra::Diagram => {
                    self.draw_cable_map(&o.puzzles.solutions, TEXT_LEFT, y + 2.0, PAGE_WIDTH, DIAGRAM_ROW);
                    y += DIAGRAM_ROW * CABLES as f32
                }
                Extra::Legend => {
                    self.paint_legend(y + 2.0);
                    y += LEGEND_HEIGHT
                }
            }
            y += ENTRY_GAP;
            shown += 1;
        }
        let arrow = ink(1.0, 0.92, 0.45, 1.0);
        let point = |tip: f32, step: f32| {
            for row in 0..4 {
                let half = row as f32;
                self.fill(WIDTH - 7.0 - half, tip + step * row as f32, half * 2.0 + 1.0, 1.0, arrow)
            }
        };
        if first > 0 {
            point(PHONE_STATUS + 4.0, 1.0)
        }
        if shown < entries.len() {
            point(PAGE_BOTTOM - 1.0, -1.0)
        }
    }

    /// Os símbolos do mapa, em duas colunas.
    fn paint_legend(&self, top: f32) {
        let signs = [
            (Sign::Todo, "sabotar"),
            (Sign::Done, "feito"),
            (Sign::Save, "salvar"),
            (Sign::Exit, "saída"),
            (Sign::Wanted, "papel"),
        ];
        let at = |i: usize| (if i % 2 == 0 { 8.0 } else { 78.0 }, top + 12.0 * (i / 2) as f32 + 6.0);
        for (i, (sign, name)) in signs.into_iter().enumerate() {
            let (x, y) = at(i);
            self.sign(sign, x, y);
            self.text(name, x + 8.0, y - 7.0, 0.0, Anchor::Left, 1.0, dim());
        }
        // "liberada" é a destrancada: a palavra inteira não cabe na coluna.
        let doors = [
            (DoorState::Closed, "porta"),
            (DoorState::Unlocked, "liberada"),
            (DoorState::Open, "aberta"),
            (DoorState::Locked, "trancada"),
            (DoorState::Barred, "barrada"),
        ];
        for (i, (state, name)) in doors.into_iter().enumerate() {
            let (x, y) = at(signs.len() + i);
            let view = MapView { scale: REGION_SCALE, center: (0.0, 0.0), frame: Area { x, z: y, width: 0.0, depth: 0.0 } };
            self.map_door(&view, MapDoor { at: Vec3::ZERO, vertical: false, state });
            self.text(name, x + 8.0, y - 7.0, 0.0, Anchor::Left, 1.0, dim());
        }
    }

    /// Lays the painted screen over the phone in the hand.
    pub fn lay_phone_screen(&self, painted: RenderTexture, o: &Office) {
        let p = &o.player;
        let raise = p.handset.raise;
        if raise <= LIT_FROM || !o.shows_phone() {
            return;
        }
        let light = ((raise - LIT_FROM) / 0.25).min(1.0);
        let tint = ink(light, light, light, 1.0);
        let sway = phone_sway(p);
        let (width, height) = PHONE_SHOWN;
        if raise >= 1.0 {
            // What is painted in a texture is upside down.
            let whole = painted.texture;
            let from = Rect { x: 0.0, y: 0.0, width: whole.width as f32, height: -whole.height as f32 };
            let corner = phone_corner(self.frame);
            let to = Rect { x: corner.0 + sway.0, y: corner.1 - sway.1, width, height };
            rl::draw_texture(painted.texture, from, to, tint);
            return;
        }
        let pose = phone_pose(self.frame, raise, sway);
        let corner = |u: f32, v: f32| {
            let at = v3((u - 0.5) * width * PHONE_PIXEL, (0.5 - v) * height * PHONE_PIXEL, 0.0);
            on_picture(self.frame, pose.transform_point3(at))
        };
        // In small pieces, because each one is flat to the video card.
        let (columns, rows) = (6, 10);
        for row in 0..rows {
            for column in 0..columns {
                let part = |c: usize, r: usize| (c as f32 / columns as f32, r as f32 / rows as f32);
                let uv = [part(column, row), part(column, row + 1), part(column + 1, row + 1), part(column + 1, row)];
                let at = uv.map(|(u, v)| corner(u, v));
                if let [Some(a), Some(b), Some(c), Some(d)] = at {
                    rl::draw_warped(painted.texture, uv.map(|(u, v)| (u, 1.0 - v)), [a, b, c, d], tint)
                }
            }
        }
    }
}
