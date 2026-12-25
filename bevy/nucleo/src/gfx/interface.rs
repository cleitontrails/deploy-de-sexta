//! Textos e retângulos sobre a imagem, em pixels de uma tela de 240 de altura.
//!
//! Faz as vezes de `rust/src/gfx/interface.rs`. A diferença é a tela: lá são sempre 320x240; aqui sobra
//! espaço dos lados, ou em cima e embaixo, e o que fica nos cantos vai para os cantos de verdade.

use super::rl::{self, Color, Cover, Mark, Rect, RenderTexture, Texture};
use crate::prelude::*;
use std::cell::{Cell, RefCell};

pub const VIEW_WIDTH: f32 = 320.0;
pub const VIEW_HEIGHT: f32 = 240.0;

pub struct Interface {
    pub(super) font: Font,
    /// A nota, a lanterna, o ramal, a porta e o crachá, na ordem de `ICONS`.
    icons: [Texture; ICONS.len()],
    /// As letras do último texto, usadas de novo no próximo.
    layout: RefCell<Layout>,
    /// O que sobra de cada lado, e em cima e embaixo.
    spare: Cell<(f32, f32)>,
    /// Quanto o que se desenha agora está fora do lugar dele.
    shift: Cell<(f32, f32)>,
}

macro_rules! icons {
    ($($name:literal),*) => { [$(include_bytes!(concat!("../../../../assets/textures/", $name, ".png"))),*] };
}

/// Os arquivos das figuras pequenas.
pub static ICONS: [&[u8]; 5] = icons!("badge", "icon_receipt", "icon_light", "icon_phone", "icon_door");
const ICON_SIDE: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Anchor {
    Left,
    Middle,
}

const PROMPT_TOP: f32 = 136.0;
const PROMPT_WIDTH: f32 = 280.0;
pub const SUBTITLE_WIDTH: f32 = 300.0;
pub const STAPLES_LEFT: f32 = 8.0;
pub const STAPLES_TOP: f32 = 183.0;

/// Onde acaba a última linha de uma legenda.
pub fn subtitle_bottom(fights: bool) -> f32 {
    if fights { STAPLES_TOP - 1.0 } else { 194.0 }
}

pub fn slam_hint_top(font: &Font, prompt: &str, limit: f32) -> f32 {
    PROMPT_TOP + font.layout(prompt, limit, true).height + 2.0
}

/// O celular que sobe com uma mensagem, de 0 no bolso a 1 diante dos olhos.
pub fn phone_panel(phone: f32) -> Rect {
    Rect { x: 186.0, y: 244.0 - 94.0 * phone, width: 126.0, height: 96.0 }
}

/// Meio e largura do que se lê no meio da tela: de lado enquanto há um celular.
pub fn text_column(phone: f32, wide: f32) -> (f32, f32) {
    if phone > 0.0 { (93.0, 178.0) } else { (160.0, wide) }
}

/// Uma cor de 0 a 1.
pub fn ink(r: f32, g: f32, b: f32, a: f32) -> Color {
    let byte = |level: f32| (level * 255.0) as u8;
    Color { r: byte(r), g: byte(g), b: byte(b), a: byte(a) }
}

/// Onde a tela de 320x240 cai em uma janela: esquerda, topo e tamanho de cada pixel dela. A imagem ocupa a
/// janela inteira; isto é só o miolo, onde ficam os menus.
pub fn interface_frame(width: f32, height: f32) -> (f32, f32, f32) {
    let scale = (width / VIEW_WIDTH).min(height / VIEW_HEIGHT).max(0.01);
    ((width - VIEW_WIDTH * scale) * 0.5, (height - VIEW_HEIGHT * scale) * 0.5, scale)
}

impl Interface {
    pub fn new(font: Font) -> Interface {
        let side = ICON_SIDE as i32;
        Interface {
            font,
            icons: ICONS.map(|_| rl::render_texture(side, side).texture),
            layout: RefCell::default(),
            spare: Cell::default(),
            shift: Cell::default(),
        }
    }

    pub fn font_of(&self) -> &Font {
        &self.font
    }

    /// O número de cada figura pequena nas anotações.
    pub fn icon_ids(&self) -> [u32; ICONS.len()] {
        self.icons.map(|icon| icon.id)
    }

    /// Acerta os cantos para uma janela deste tamanho.
    pub fn fit(&self, width: f32, height: f32) {
        let (left, top, scale) = interface_frame(width, height);
        self.spare.set((left / scale, top / scale))
    }

    /// Desenha preso a um canto: -1 à esquerda ou em cima, 1 à direita ou embaixo, 0 no meio.
    pub fn at_edge(&self, across: f32, down: f32, draw: impl FnOnce()) {
        let (wide, tall) = self.spare.get();
        let before = self.shift.replace((across * wide, down * tall));
        draw();
        self.shift.set(before)
    }

    fn moved(&self, r: Rect) -> Rect {
        let (x, y) = self.shift.get();
        Rect { x: r.x + x, y: r.y + y, ..r }
    }

    pub fn fill(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        // O que cobre a tela inteira cobre também o que sobra em volta.
        let to = if (x, y, width, height) == (0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT) {
            let (wide, tall) = self.spare.get();
            Rect { x: -wide - 1.0, y: -tall - 1.0, width: width + wide * 2.0 + 2.0, height: height + tall * 2.0 + 2.0 }
        } else {
            self.moved(Rect { x, y, width, height })
        };
        rl::mark(Mark { cover: Cover::Plain, from: Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, to, color })
    }

    /// `x` é a esquerda ou o meio do texto. Devolve a altura que ele tomou.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, text: &str, x: f32, y: f32, limit: f32, anchor: Anchor, scale: f32, color: Color) -> f32 {
        let mut layout = self.layout.borrow_mut();
        self.font.layout_into(text, limit / scale, anchor == Anchor::Middle, &mut layout);
        let left = if anchor == Anchor::Middle { x - layout.width * scale * 0.5 } else { x };
        let shade = ink(0.0, 0.0, 0.0, 0.8);
        // Uma sombra deixa o texto legível sobre qualquer coisa.
        for (shift, color) in
            [(0.6 * scale, Color { a: (f32::from(shade.a) * f32::from(color.a) / 255.0) as u8, ..shade }), (0.0, color)]
        {
            for l in &layout.letters {
                let g = l.glyph;
                let to = Rect {
                    x: left + l.x * scale + shift,
                    y: y + l.y * scale + shift,
                    width: g.width * scale,
                    height: g.height * scale,
                };
                let from = Rect { x: g.x, y: g.y, width: g.width, height: g.height };
                rl::mark(Mark { cover: Cover::Letter, from, to: self.moved(to), color })
            }
        }
        layout.height * scale
    }

    pub fn width_of(&self, text: &str) -> f32 {
        self.font.layout(text, 0.0, false).width
    }

    pub fn line(&self, text: &str, x: f32, y: f32, limit: f32, color: Color) {
        self.text(text, x, y, limit, Anchor::Middle, 1.0, color);
    }

    /// Uma das coisas levadas, na fila de baixo.
    fn icon(&self, which: usize, x: f32, alpha: f32) {
        let from = Rect { x: 0.0, y: 0.0, width: ICON_SIDE, height: ICON_SIDE };
        let to = self.moved(Rect { x, y: 218.0, width: ICON_SIDE, height: ICON_SIDE });
        rl::draw_texture(self.icons[which], from, to, ink(1.0, 1.0, 1.0, alpha))
    }

    fn text_above(&self, text: &str, x: f32, bottom: f32, limit: f32, color: Color) {
        self.line(text, x, bottom - self.font.layout(text, limit, true).height, limit, color)
    }

    fn draw_notice(&self, h: &Hud, (middle, limit): (f32, f32), sway: f32) {
        if h.notice_left > 0.0 {
            self.line(&h.notice, middle + sway, 16.0, limit, ink(0.86, 0.86, 0.8, 1.0))
        }
    }

    /// Durante a partida. Na pausa, o objetivo aparece sozinho no lugar das legendas.
    pub fn draw_hud(&self, h: &Hud, o: &Office, paused: bool) {
        // Sobre a mochila aberta fica só o que não espera; as mensagens estão em `draw_pack`.
        if o.pack.is_open && !paused {
            self.draw_notice(h, (160.0, PROMPT_WIDTH), 0.0);
            if let Some(fire) = &o.fire {
                self.draw_fire(fire, (160.0, PROMPT_WIDTH), 0.0)
            }
            return;
        }
        let sway = if h.shake_left > 0.0 { (h.shake_left * 62.8).sin().round() * (h.shake_left * 1.6).ceil() } else { 0.0 };
        let hand = o.player.handset.raise;
        let is_free = o.player.spot.is_none() && !o.login.is_open && o.player.passage.is_none();
        if is_free && o.showdown.is_on() && hand <= 0.0 {
            self.draw_sights(o, sway)
        } else if is_free {
            self.fill(159.0 + sway, 119.0, 2.0, 2.0, ink(0.8, 0.8, 0.75, 0.45))
        }
        self.at_edge(-1.0, 1.0, || {
            self.draw_battery(&o.player.battery, sway);
            self.draw_belongings(o, sway);
            self.draw_exposure(o, sway);
            if o.showdown.is_on() {
                self.draw_magazine(o, sway)
            }
        });
        self.at_edge(0.0, 1.0, || self.draw_breath(&o.player.stamina, sway));
        if hand <= 0.0 && !o.login.is_open {
            self.at_edge(1.0, 1.0, || self.draw_hand(o, sway))
        }
        self.draw_told(h, o, hand, paused, sway);
        // Com o celular já na mão, a mensagem está na tela dele.
        if h.phone > 0.0 && hand <= 0.0 {
            self.at_edge(1.0, 1.0, || self.draw_message(h, sway))
        }
    }

    /// Tudo o que se lê no meio da tela.
    fn draw_told(&self, h: &Hud, o: &Office, hand: f32, paused: bool, sway: f32) {
        let fights = o.showdown.is_on();
        let (middle, limit) = text_column(hand, PROMPT_WIDTH);
        if fights {
            self.at_edge(0.0, -1.0, || self.draw_his_strength(o, sway));
            let (middle, limit) = text_column(h.phone.max(hand), PROMPT_WIDTH);
            self.line(&o.staples_hint(), middle + sway, 160.0, limit, ink(1.0, 0.8, 0.2, 1.0))
        }
        if let Some(fire) = &o.fire {
            self.draw_fire(fire, (middle, limit), sway)
        }
        let prompt = o.prompt();
        self.line(&prompt, middle + sway, PROMPT_TOP, limit, ink(0.86, 0.86, 0.8, 1.0));
        if o.can_slam_now() {
            let y = slam_hint_top(&self.font, &prompt, limit);
            self.line("[Q] Bater a porta", middle + sway, y, limit, ink(1.0, 0.8, 0.4, 1.0))
        }
        if h.subtitle_left > 0.0 && !paused {
            let (middle, limit) = text_column(if h.is_urgent { hand.max(h.phone) } else { hand }, SUBTITLE_WIDTH);
            self.text_above(&h.subtitle, middle + sway, subtitle_bottom(fights), limit, ink(0.95, 0.72, 0.6, 1.0))
        }
        // A senha ficaria por baixo dele.
        if h.objective_left > 0.0 && !paused && !o.login.is_open {
            self.line(&h.objective, middle + sway, 46.0, limit, ink(0.6, 0.85, 0.65, 1.0))
        }
        self.draw_notice(h, (middle, limit), sway)
    }

    fn draw_message(&self, h: &Hud, sway: f32) {
        let Rect { x, y, width, height } = phone_panel(h.phone);
        self.fill(x + sway, y, width, height, ink(0.25, 0.26, 0.28, 1.0));
        self.fill(187.0 + sway, y + 1.0, 124.0, 95.0, ink(0.07, 0.07, 0.08, 1.0));
        self.fill(190.0 + sway, y + 5.0, 118.0, 91.0, ink(0.13, 0.19, 0.24, 1.0));
        self.text(&h.sender, 194.0 + sway, y + 7.0, 110.0, Anchor::Left, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        self.text(&h.message, 194.0 + sway, y + 20.0, 110.0, Anchor::Left, 1.0, ink(0.86, 0.86, 0.8, 1.0));
    }

    /// Quanto a escada ainda demora a queimar, e quanto o jogador ainda aguenta.
    fn draw_fire(&self, fire: &Fire, (middle, limit): (f32, f32), sway: f32) {
        let left = fire.seconds_left();
        let color = if left < 10.0 { ink(1.0, 0.3, 0.2, 1.0) } else { ink(1.0, 0.7, 0.25, 1.0) };
        self.line(&format!("O fogo chega à saída em {:.0} s", left.ceil()), middle + sway, 3.0, limit, color);
        if fire.heat > 0.0 {
            self.at_edge(0.0, 1.0, || self.bar(226.0, fire.heat, ink(1.0, 0.45, 0.1, 1.0), sway))
        }
    }

    fn bar(&self, y: f32, part: f32, color: Color, sway: f32) {
        self.fill(130.0 + sway, y, 60.0, 2.0, ink(0.1, 0.1, 0.1, 0.7));
        self.fill(130.0 + sway, y, 60.0 * part, 2.0, color)
    }

    fn draw_breath(&self, s: &Stamina, sway: f32) {
        if s.ratio() < 0.99 {
            let color = if s.exhausted { ink(0.7, 0.2, 0.15, 1.0) } else { ink(0.7, 0.72, 0.68, 1.0) };
            self.bar(230.0, s.ratio(), color, sway)
        }
    }

    /// Quatro traços em volta do meio, vermelhos quando o tiro acertaria.
    fn draw_sights(&self, o: &Office, sway: f32) {
        let color = if o.aim().1 { ink(1.0, 0.25, 0.2, 1.0) } else { ink(0.9, 0.9, 0.85, 0.8) };
        let gap = 3.0 + o.showdown.recoil() * 5.0;
        for (x, y, width, height) in
            [(-gap - 4.0, -0.5, 4.0, 1.0), (gap, -0.5, 4.0, 1.0), (-0.5, -gap - 4.0, 1.0, 4.0), (-0.5, gap, 1.0, 4.0)]
        {
            self.fill(160.0 + x + sway, 120.0 + y, width, height, color)
        }
    }

    fn row(&self, x: f32, y: f32, all: usize, left: usize, color: Color) {
        for i in 0..all {
            let shade = if i < left { color } else { ink(0.2, 0.2, 0.2, 0.9) };
            self.fill(x + 9.0 * i as f32, y, 7.0, 5.0, shade)
        }
    }

    /// Quanto ele ainda aguenta, em cima.
    fn draw_his_strength(&self, o: &Office, sway: f32) {
        let s = &o.showdown;
        let name = &names().manager;
        let long = 9.0 * s.tuning.hits_to_fell as f32;
        let half = (self.width_of(name) + 6.0 + long) * 0.5;
        self.text(name, 160.0 - half + sway, 3.0, 0.0, Anchor::Left, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        self.row(160.0 + half - long + sway, 6.0, s.tuning.hits_to_fell, s.hits_left(), ink(0.85, 0.12, 0.1, 1.0))
    }

    /// O que há na arma.
    fn draw_magazine(&self, o: &Office, sway: f32) {
        let s = &o.showdown;
        let yellow = ink(1.0, 0.8, 0.2, 1.0);
        let label = "Grampos";
        self.text(label, STAPLES_LEFT + sway, STAPLES_TOP, 0.0, Anchor::Left, 1.0, yellow);
        self.row(STAPLES_LEFT + self.width_of(label) + 5.0 + sway, STAPLES_TOP + 3.0, s.tuning.magazine, s.staples, yellow)
    }

    /// De que distância ele veria o jogador, e quanto dura ainda um setor apagado.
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
            let color = match () {
                () if i >= lit => ink(0.2, 0.2, 0.2, alpha),
                () if b.is_low() => ink(0.8, 0.2, 0.15, alpha),
                () => ink(0.75, 0.74, 0.6, alpha),
            };
            self.fill(10.0 + 5.0 * i as f32 + sway, 226.0, 4.0, 5.0, color)
        }
    }

    fn draw_belongings(&self, o: &Office, sway: f32) {
        let c = &o.colleagues;
        if o.mission.has_badge {
            self.icon(0, 40.0 + sway, 1.0)
        }
        if c.report.has_receipt && !c.report.attached {
            self.icon(1, 60.0 + sway, 1.0)
        }
        if o.player.spare_light > 0.0 {
            let strength = if o.player.is_spare_light_on() { 1.0 } else { 0.6 };
            self.icon(2, 79.0 + sway, strength);
            let left = 16.0 * o.player.spare_light / c.tuning.spare_light_seconds;
            self.fill(79.0 + sway, 235.0, left, 2.0, ink(1.0, 0.88, 0.5, strength))
        }
        if c.roster.help(Who::Meeting) == Help::Ready {
            self.icon(3, 98.0 + sway, 1.0)
        }
        if c.roster.help(Who::Contract) == Help::Ready {
            self.icon(4, 117.0 + sway, 1.0)
        }
    }
}

/// Uma tela do jogo por inteiro, na ordem em que se pinta.
pub struct Screens {
    pub ui: Interface,
    /// A tela do celular.
    pub phone: RenderTexture,
    /// As coisas da mochila aberta.
    pub things: [RenderTexture; PACK_SLOTS],
}

impl Screens {
    pub fn new(font: Font) -> Screens {
        Screens {
            ui: Interface::new(font),
            phone: rl::render_texture(PHONE_SCREEN.0 as i32, PHONE_SCREEN.1 as i32),
            things: [(); PACK_SLOTS].map(|_| rl::render_texture(THING_PIXELS, THING_PIXELS)),
        }
    }

    /// Anota a tela na folha `SCREEN_PAGE` e, com o celular na mão, a dele na folha dele.
    pub fn draw(&self, s: &Session, width: f32, height: f32) {
        self.ui.fit(width, height);
        let o = &s.office;
        if o.player.handset.is_in_hand() && s.screen != Screen::Title {
            self.ui.paint_phone(self.phone, &s.hud, o)
        }
        self.draw_screen(s)
    }

    /// Enquanto o jogo se prepara.
    pub fn loading(&self, dots: &str, width: f32, height: f32) {
        self.ui.fit(width, height);
        self.ui.fill(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT, ink(0.0, 0.0, 0.0, 1.0));
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        self.ui.text("DEPLOY DE SEXTA", 160.0, 100.0, 0.0, Anchor::Middle, 2.0, ink(0.86, 0.22, 0.17, 1.0));
        // O começo da frase não anda com os pontos.
        self.ui.text(&format!("Carregando{dots}"), 134.0, 130.0, 0.0, Anchor::Left, 1.0, grey);
    }

    fn draw_screen(&self, s: &Session) {
        let ui = &self.ui;
        let red = ink(0.86, 0.22, 0.17, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let title = |text: &str, y| ui.text(text, 160.0, y, 0.0, Anchor::Middle, 2.0, pale);
        if matches!(s.screen, Screen::Playing | Screen::Paused) {
            if s.office.login.is_open && s.screen == Screen::Playing {
                // Perto da mão com o celular, que fica à direita do meio.
                ui.draw_login(&s.office)
            }
            if s.office.pack.is_open && s.screen == Screen::Playing {
                ui.draw_pack(&s.office, &s.hud, &self.things)
            }
            ui.draw_hud(&s.hud, &s.office, s.screen == Screen::Paused);
        }
        if s.screen == Screen::Paused {
            ui.fill(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT, ink(0.0, 0.0, 0.0, 0.72))
        }
        if s.in_options {
            if s.screen == Screen::Title {
                ui.fill(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT, ink(0.0, 0.0, 0.0, 0.5))
            }
            title("OPÇÕES", 38.0);
            self.draw_rows(s);
            return;
        }
        match s.screen {
            Screen::Title => {
                ui.text("DEPLOY DE SEXTA", 160.0, 38.0, 0.0, Anchor::Middle, 2.0, red);
                let n = names();
                ui.line(
                    &format!("{}. Sexta, seis da tarde. O {} caiu.", n.company_long, n.deploy_system),
                    160.0,
                    68.0,
                    300.0,
                    pale,
                );
                ui.line(KEYS, 160.0, 176.0, 0.0, grey)
            }
            Screen::Playing => {}
            Screen::Paused => {
                title("PAUSA", 50.0);
                ui.line(&s.colleagues_text(), 160.0, 142.0, 312.0, grey);
                ui.line(&s.office.objective(), 160.0, 212.0, 296.0, ink(0.6, 0.85, 0.65, 1.0))
            }
            Screen::Caught => {
                ui.text(defeat_heading(s.reason, s.attempts), 160.0, 14.0, 316.0, Anchor::Middle, 2.0, red);
                ui.line(&reason_text(s.reason), 160.0, 180.0, 296.0, pale);
                // A última coisa que ele diz.
                if s.reason != Reason::Fire {
                    ui.line(&s.hud.subtitle, 160.0, 152.0, 300.0, ink(0.95, 0.72, 0.6, 1.0))
                }
            }
            Screen::Won => self.draw_ending(s),
        }
        self.draw_rows(s)
    }

    /// O que sobrou dele continua à vista atrás do texto.
    fn draw_ending(&self, s: &Session) {
        let ui = &self.ui;
        let gold = ink(1.0, 0.82, 0.3, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        ui.fill(0.0, 0.0, VIEW_WIDTH, VIEW_HEIGHT, ink(0.05, 0.0, 0.0, 0.72));
        let (heading, rest) = victory_heading();
        ui.text(heading, 160.0, 16.0, 0.0, Anchor::Middle, 2.0, gold);
        ui.line(rest, 160.0, 40.0, 0.0, gold);
        ui.line(&victory_summary(), 160.0, 56.0, 304.0, pale);
        let mut y = 76.0;
        for who in EVERYBODY {
            y += ui.text(&ending_line(who), 160.0, y, 304.0, Anchor::Middle, 1.0, pale)
        }
        let fight = &s.office.showdown;
        let score = format!("Tempo: {}   Grampos: {} de {} no alvo", clock_text(s.play_time), fight.hits, fight.shots);
        ui.line(&score, 160.0, y.max(138.0) + 6.0, 0.0, ink(0.6, 0.85, 0.65, 1.0))
    }

    fn draw_rows(&self, s: &Session) {
        let ui = &self.ui;
        let rows = s.rows();
        for (i, row) in rows.iter().enumerate() {
            let chosen = i == s.cursor;
            let color = if chosen { ink(1.0, 0.92, 0.6, 1.0) } else { ink(0.7, 0.7, 0.66, 1.0) };
            let label = if chosen && rows.len() > 1 { &format!("> {} <", row.label) } else { &row.label };
            ui.line(label, 160.0, row.y, 0.0, color);
            let ratio = match row.action {
                Action::Volume => s.settings.volume,
                Action::Sensitivity => (s.settings.mouse_sensitivity - MIN_SENSITIVITY) / (MAX_SENSITIVITY - MIN_SENSITIVITY),
                _ => continue,
            };
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH, 2.0, ink(0.3, 0.3, 0.3, 1.0));
            ui.fill(SLIDER_LEFT, row.y + 17.0, SLIDER_WIDTH * ratio, 2.0, color);
            ui.fill(SLIDER_LEFT + SLIDER_WIDTH * ratio - 2.0, row.y + 14.0, 4.0, 8.0, color)
        }
    }
}

const KEYS: &str = "WASD anda   Shift corre   Ctrl/C agacha
E usa   F lanterna   Q bate a porta   Esc pausa
Tab celular   B mochila   1 a 4 põe na mão
Clique usa o que está na mão   R arremessa
Agachado + E: embaixo das mesas";
