//! The backpack open: the four slots over the game, which goes on behind them.

use super::interface::{Anchor, Interface, ink};
use super::rl::{self, Rect, RenderTexture};
use crate::prelude::*;

/// Side of the picture of a thing, and of its slot.
pub const THING_PIXELS: i32 = 60;
const SLOT: f32 = 66.0;
const GAP: f32 = 8.0;
const LEFT: f32 = (320.0 - SLOT * 4.0 - GAP * 3.0) * 0.5;
const TOP: f32 = 62.0;

/// Under the names of the things: whoever speaks, a message or what the chosen thing is for.
const TOLD_TOP: f32 = 156.0;
const KEYS_TOP: f32 = 210.0;

/// Where a slot begins.
pub fn slot_left(slot: usize) -> f32 {
    LEFT + (SLOT + GAP) * slot as f32
}

/// What it is for, in one line under the slots.
pub fn use_of(thing: Thing) -> &'static str {
    match thing {
        Thing::Mug => "Arremesse com [R]. O barulho atrai, e ela quebra.",
        Thing::Stapler => "Arremesse com [R]. Dá para pegar de volta.",
        Thing::Extinguisher => "Segure Espaço contra o fogo. Apaga um trecho por alguns segundos.",
        Thing::Fuse => "[E] num disjuntor: religa as luzes do setor.",
        Thing::Coffee => "Espaço bebe: pernas mais rápidas por 10 s. Sobra a caneca.",
        Thing::Key => "[E] numa porta trancada à chave.",
        Thing::Crowbar => "Na mão, [E] força o que está emperrado.",
    }
}

/// What does not take a slot.
pub fn pockets(o: &Office) -> String {
    let mut all = vec!["lanterna", "celular"];
    if o.showdown.stage != Stage::Peace {
        all.push("pistola")
    }
    all.extend(FINDS.into_iter().filter(|find| o.pockets.has(*find)).map(Find::name));
    if o.mission.has_badge {
        all.push("crachá")
    }
    format!("Nos bolsos: {}", all.join(", "))
}

/// With the hands in the bag the phone does not come up: the message is read there.
pub fn message_over_pack(h: &Hud) -> Option<String> {
    let waits = h.subtitle_left > 0.0 && !h.is_urgent;
    (h.message_left > 0.0 && !waits).then(|| format!("{}: {}", h.sender, h.message))
}

impl Interface {
    /// Whoever speaks and the messages take the place of the description, and the notices that of the title.
    pub fn draw_pack(&self, o: &Office, h: &Hud, pictures: &[RenderTexture; PACK_SLOTS]) {
        self.cover(ink(0.02, 0.03, 0.03, 0.8));
        self.in_middle(|| self.draw_slots(o, h, pictures))
    }

    fn draw_slots(&self, o: &Office, h: &Hud, pictures: &[RenderTexture; PACK_SLOTS]) {
        let pack = &o.pack;
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let yellow = ink(1.0, 0.88, 0.5, 1.0);
        if h.notice_left <= 0.0 {
            self.text("MOCHILA", 160.0, 18.0, 0.0, Anchor::Middle, 2.0, pale);
        }
        for (slot, carried) in pack.slots.iter().enumerate() {
            let x = slot_left(slot);
            let chosen = slot == pack.cursor;
            self.fill(x - 1.0, TOP - 1.0, SLOT + 2.0, SLOT + 2.0, if chosen { yellow } else { ink(0.3, 0.32, 0.32, 1.0) });
            self.fill(x, TOP, SLOT, SLOT, if chosen { ink(0.16, 0.17, 0.15, 1.0) } else { ink(0.08, 0.09, 0.09, 1.0) });
            self.text(&(slot + 1).to_string(), x + 3.0, TOP - 1.0, 0.0, Anchor::Left, 1.0, grey);
            let middle = x + SLOT * 0.5;
            let Some(carried) = carried else {
                self.text("vazio", middle, TOP + SLOT + 2.0, 0.0, Anchor::Middle, 1.0, ink(0.4, 0.4, 0.38, 1.0));
                continue;
            };
            let side = THING_PIXELS as f32;
            let pixels = pictures[slot].texture.width as f32;
            let from = Rect { x: 0.0, y: 0.0, width: pixels, height: -pixels };
            let to = Rect { x: x + 3.0, y: TOP + 3.0, width: side, height: side };
            rl::draw_texture(pictures[slot].texture, from, to, ink(1.0, 1.0, 1.0, 1.0));
            if carried.thing == Thing::Extinguisher {
                self.fill(x + 4.0, TOP + SLOT - 5.0, (SLOT - 8.0) * carried.charge, 2.0, ink(0.9, 0.3, 0.2, 1.0));
            }
            let color = if chosen { yellow } else { pale };
            self.text(&capital(carried.thing.name()), middle, TOP + SLOT + 2.0, 0.0, Anchor::Middle, 1.0, color);
            if pack.hand == Some(slot) {
                self.text("na mão", middle, TOP + SLOT + 13.0, 0.0, Anchor::Middle, 1.0, ink(0.6, 0.85, 0.65, 1.0));
            }
        }
        let mut y = TOLD_TOP;
        if h.subtitle_left > 0.0 {
            y += self.text(&h.subtitle, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        }
        if let Some(message) = message_over_pack(h) {
            y += self.text(&message, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        } else {
            if h.subtitle_left <= 0.0
                && let Some(carried) = pack.slots[pack.cursor]
            {
                self.text(use_of(carried.thing), 160.0, 160.0, 300.0, Anchor::Middle, 1.0, pale);
            }
            self.text(&pockets(o), 160.0, 188.0, 310.0, Anchor::Middle, 1.0, grey);
        }
        if y > KEYS_TOP {
            return;
        }
        let keys = "[A] [D] ou [1] a [4] escolhe   [E] põe na mão\n[R] larga no chão   [B] fecha";
        self.text(keys, 160.0, KEYS_TOP, 0.0, Anchor::Middle, 1.0, grey);
    }

    /// The bag on the left, the chest on the right; the game goes on behind them.
    pub fn draw_chest(&self, o: &Office, h: &Hud) {
        self.cover(ink(0.02, 0.03, 0.03, 0.8));
        self.in_middle(|| self.draw_lists(o, h))
    }

    fn draw_lists(&self, o: &Office, h: &Hud) {
        let chest = &o.chest;
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let yellow = ink(1.0, 0.88, 0.5, 1.0);
        if h.notice_left <= 0.0 {
            self.text("BAÚ", 160.0, 18.0, 0.0, Anchor::Middle, 2.0, pale);
        }
        let lists: [(&str, f32, bool, &[Option<Carried>]); 2] =
            [("Mochila", 18.0, false, &o.pack.slots), ("Guardado", 166.0, true, &chest.slots)];
        for (name, left, is_chest, slots) in lists {
            let here = chest.on_chest == is_chest;
            self.text(name, left + 68.0, 44.0, 0.0, Anchor::Middle, 1.0, if here { yellow } else { grey });
            for (slot, carried) in slots.iter().enumerate() {
                let y = 58.0 + 13.0 * slot as f32;
                let chosen = here && slot == chest.cursor;
                self.fill(left, y, 136.0, 12.0, if chosen { ink(0.24, 0.25, 0.2, 1.0) } else { ink(0.09, 0.1, 0.1, 1.0) });
                let (text, color) = match carried {
                    Some(c) if c.thing == Thing::Extinguisher => {
                        (format!("Extintor {}", tank_left(c.charge)), if chosen { yellow } else { pale })
                    }
                    Some(c) => (capital(c.thing.name()), if chosen { yellow } else { pale }),
                    None => ("-".to_string(), ink(0.4, 0.4, 0.38, 1.0)),
                };
                self.text(&text, left + 68.0, y, 0.0, Anchor::Middle, 1.0, color);
            }
        }
        if h.subtitle_left > 0.0 {
            self.text(&h.subtitle, 160.0, 170.0, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        } else if let Some(message) = message_over_pack(h) {
            self.text(&message, 160.0, 170.0, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        }
        let keys = "[W] [S] escolhe   [A] [D] troca de lado\n[E] passa para o outro lado   [B] fecha";
        self.text(keys, 160.0, KEYS_TOP, 0.0, Anchor::Middle, 1.0, grey);
    }

    /// At the bottom on the right: the four slots, what is in the hand and what it does.
    pub fn draw_hand(&self, o: &Office, sway: f32) {
        let pack = &o.pack;
        if pack.count() == 0 {
            return;
        }
        for (slot, carried) in pack.slots.iter().enumerate() {
            let x = 312.0 - 9.0 * (PACK_SLOTS - slot) as f32 + sway;
            let color = match carried {
                _ if pack.hand == Some(slot) => ink(1.0, 0.88, 0.5, 1.0),
                Some(_) => ink(0.6, 0.6, 0.56, 1.0),
                None => ink(0.2, 0.2, 0.2, 0.9),
            };
            self.fill(x, 234.0, 7.0, 3.0, color)
        }
        let text = match pack.hand.and_then(|slot| pack.slots[slot]) {
            Some(Carried { thing: thing @ (Thing::Mug | Thing::Stapler), .. }) => {
                format!("{}: [R] arremessa", capital(thing.name()))
            }
            Some(Carried { thing: Thing::Extinguisher, charge }) => {
                format!("Extintor {}: Espaço apaga", tank_left(charge))
            }
            Some(Carried { thing: Thing::Coffee, .. }) => "Café: Espaço bebe".to_string(),
            Some(Carried { thing: Thing::Fuse, .. }) => "Fusível: [E] no disjuntor".to_string(),
            Some(Carried { thing: Thing::Key, .. }) => "Chave: [E] na porta".to_string(),
            Some(Carried { thing: Thing::Crowbar, .. }) => "Pé de cabra: [E] força".to_string(),
            None => "[B] Mochila".to_string(),
        };
        let left = 312.0 - self.width_of(&text) + sway;
        // Above the bar of the heat.
        let top = if o.fire.is_some() { 208.0 } else { 220.0 };
        self.text(&text, left, top, 0.0, Anchor::Left, 1.0, ink(0.86, 0.86, 0.8, 1.0));
    }
}

/// Quanto resta no extintor, como quem o balança: sem número.
fn tank_left(charge: f32) -> &'static str {
    match charge {
        c if c <= 0.0 => "vazio",
        c if c < 0.25 => "no fim",
        c if c < 0.7 => "pela metade",
        _ => "cheio",
    }
}
