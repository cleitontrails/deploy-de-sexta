//! Where the rescue happens: the colleagues, the terminal, the totem, the panel of the big screen,
//! the phones, the places under the desks and the waiting points. Same numbers as
//! `tools/build_level.gd`.

use crate::prelude::*;

/// A point and where it faces, in degrees.
#[derive(Clone, Copy)]
pub struct Stand {
    pub at: Vec3,
    pub yaw: f32,
}

pub const TERMINAL: Stand = Stand { at: Vec3 { x: 13.5, y: 0.0, z: -3.8 }, yaw: -90.0 };
pub const TOTEM: Stand = Stand { at: Vec3 { x: 8.72, y: 0.0, z: -29.6 }, yaw: -90.0 };
pub const PANEL: Stand = Stand { at: Vec3 { x: 5.75, y: 0.0, z: 0.0 }, yaw: 180.0 };

pub const PHONES: [Stand; 5] = [
    Stand { at: Vec3 { x: 0.1, y: 0.0, z: -48.0 }, yaw: 0.0 },
    Stand { at: Vec3 { x: 8.99, y: 0.0, z: -36.15 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 5.79, y: 0.0, z: -20.4 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -5.61, y: 0.0, z: -20.4 }, yaw: 90.0 },
    Stand { at: Vec3 { x: 8.99, y: 0.0, z: -8.6 }, yaw: -90.0 },
];

/// Loudspeakers from which Michel calls Daniel.
pub const SPEAKERS: [Vec3; 5] = [
    Vec3 { x: 0.6, y: 0.0, z: -4.6 },
    Vec3 { x: -9.0, y: 0.0, z: -14.1 },
    Vec3 { x: -9.0, y: 0.0, z: -30.9 },
    Vec3 { x: 11.0, y: 0.0, z: -14.6 },
    Vec3 { x: -6.5, y: 0.0, z: -45.6 },
];

/// Where whoever was saved waits, near the exit; by `Who.index`.
pub const WAITING: [Stand; 3] = [
    Stand { at: Vec3 { x: 5.75, y: 0.0, z: -46.9 }, yaw: -80.0 },
    Stand { at: Vec3 { x: 8.55, y: 0.0, z: -44.9 }, yaw: 70.0 },
    Stand { at: Vec3 { x: 8.55, y: 0.0, z: -46.3 }, yaw: 95.0 },
];

/// Where an attempt starts over after each of the three; the rollback has its own.
pub const RESTARTS: [Stand; 3] = [
    Stand { at: Vec3 { x: -5.7, y: 0.0, z: -39.3 }, yaw: 180.0 },
    Stand { at: Vec3 { x: -0.6, y: 0.0, z: -5.2 }, yaw: 180.0 },
    Stand { at: Vec3 { x: 7.7, y: 0.0, z: -29.6 }, yaw: -90.0 },
];

pub const STAIRS_AT: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -50.2 };
pub const LOOP_SLOT: Slot = Slot { row: 2, bank: 1, desk: 2, side: -1 };
pub const EXPENSE_SLOT: Slot = Slot { row: 6, bank: 0, desk: 3, side: -1 };
pub const RECEIPT_AT: Vec3 = Vec3 { x: 12.45, y: 0.0, z: -39.75 };

/// Doors of the glass room that Ben Hur's expired contract keeps locked, by index in `Plan.doors`.
pub const GLASS_DOORS: [usize; 3] = [2, 1, 3];

/// The doors that Ben Hur can hold.
pub const HOLDABLE_DOORS: usize = 5;

impl Stand {
    pub fn place(&self) -> Transform {
        placed_yaw(self.at, self.yaw)
    }

    pub fn point(&self, local: Vec3) -> Vec3 {
        self.place().transform_point3(local)
    }

    /// A box to use, sticking out of the stand.
    pub fn case(&self, size: Vec3, center: Vec3) -> Solid {
        Solid::turned(self.at, radians(self.yaw), center, size, 0)
    }
}

/// Where each coworker is found, by `Who.index`; the seated ones with the chair pushed back.
pub fn coworker_stand(who: Who) -> Stand {
    match who {
        Who::Expenses => seat(EXPENSE_SLOT, 0.0),
        Who::Meeting => Stand { at: v3(-1.0, 0.0, -2.4), yaw: 190.0 },
        Who::Contract => Stand { at: v3(10.5, 0.0, -29.6), yaw: -70.0 },
        Who::Deploy => seat(LOOP_SLOT, 62.0),
    }
}

impl Who {
    pub fn is_seated(&self) -> bool {
        matches!(self, Who::Expenses | Who::Deploy)
    }
}

pub fn seat(slot: Slot, turn: f32) -> Stand {
    let yaw: f32 = if slot.side > 0 { 0.0 } else { 180.0 };
    Stand { at: slot_place(slot).transform_point3(v3(-0.06, 0.0, 0.72)), yaw: yaw + turn }
}

/// Where the player starts over, by who was saved last.
pub fn restart_stand(who: Who) -> Stand {
    // In the aisle behind his chair.
    if who == Who::Deploy {
        return Stand { at: slot_place(LOOP_SLOT).transform_point3(v3(0.0, 0.0, 1.75)), yaw: 180.0 };
    }
    RESTARTS[who.index()]
}

pub fn seat_turn(slot: Slot) -> Option<f32> {
    if slot == EXPENSE_SLOT {
        return Some(0.0);
    }
    if slot == LOOP_SLOT {
        return Some(62.0);
    }
    None
}

impl Plan {
    /// The rollback terminal, the totem, the panel, the phones and the receipt.
    pub fn fixtures(&mut self) {
        let i = self.chunk(L_SERVERS, TERMINAL.at, Reach::Always);
        self.chunks[i].mesh.terminal(TERMINAL.place());
        self.solids.push(Solid::turned(TERMINAL.at, radians(TERMINAL.yaw), v3(0.0, 0.8, 0.0), v3(1.0, 1.6, 0.5), ON_WORLD));
        self.light(TERMINAL.point(v3(0.0, 1.4, 0.5)), v3(0.5, 1.0, 0.7), 1.1, 3.2, L_SERVERS);
        let k = self.chunk(L_OPEN, TOTEM.at, Reach::Always);
        self.chunks[k].mesh.totem(TOTEM.place());
        self.solids.push(Solid::turned(TOTEM.at, radians(TOTEM.yaw), v3(0.0, 0.75, -0.02), v3(0.6, 1.5, 0.3), ON_WORLD));
        let b = self.chunk(L_OPEN, PANEL.at, Reach::Always);
        self.chunks[b].mesh.switch_box(PANEL.place());
        self.write(
            &names().meetings,
            Lettering {
                at: PANEL.point(v3(0.0, 1.78, 0.03)),
                yaw: PANEL.yaw,
                pixel: 0.012,
                color: v3(0.95, 0.9, 0.7),
                centered: true,
                limit: 0.0,
                layers: 2,
            },
        );
        for phone in PHONES {
            let c = self.chunk(L_OPEN, phone.at, Reach::Always);
            self.chunks[c].mesh.phone(phone.place())
        }
        self.items.push(ItemSpot { item: Item::Receipt, at: RECEIPT_AT, yaw: 25.0 })
    }
}
