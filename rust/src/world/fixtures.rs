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
/// The big screen of the endless meeting, on the north wall of the large meeting room.
pub const WALL_SCREEN: Stand = Stand { at: Vec3 { x: 25.2, y: 0.0, z: -45.4 }, yaw: 0.0 };
pub const PANEL: Stand = Stand { at: Vec3 { x: 20.05, y: 0.0, z: -45.4 }, yaw: 0.0 };

pub const PHONES: [Stand; 8] = [
    Stand { at: Vec3 { x: 0.1, y: 0.0, z: -48.0 }, yaw: 0.0 },
    Stand { at: Vec3 { x: 8.99, y: 0.0, z: -36.15 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 5.79, y: 0.0, z: -20.4 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -5.61, y: 0.0, z: -20.4 }, yaw: 90.0 },
    Stand { at: Vec3 { x: 8.99, y: 0.0, z: -8.6 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 19.09, y: 0.0, z: -40.6 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 28.0, y: 0.0, z: -13.31 }, yaw: 180.0 },
    Stand { at: Vec3 { x: 41.31, y: 0.0, z: -27.0 }, yaw: 90.0 },
];

/// Loudspeakers from which Michel calls Daniel.
pub const SPEAKERS: [Vec3; 9] = [
    Vec3 { x: 0.6, y: 0.0, z: -4.6 },
    Vec3 { x: -9.0, y: 0.0, z: -14.1 },
    Vec3 { x: -9.0, y: 0.0, z: -30.9 },
    Vec3 { x: 11.0, y: 0.0, z: -14.6 },
    Vec3 { x: -6.5, y: 0.0, z: -45.6 },
    Vec3 { x: 24.5, y: 0.0, z: -32.3 },
    Vec3 { x: 36.0, y: 0.0, z: -20.0 },
    Vec3 { x: 34.4, y: 0.0, z: -40.0 },
    Vec3 { x: 36.0, y: 0.0, z: -9.0 },
];

/// Where whoever was saved waits, near the exit; by `Who.index`.
pub const WAITING: [Stand; 3] = [
    Stand { at: Vec3 { x: 5.75, y: 0.0, z: -46.9 }, yaw: -80.0 },
    Stand { at: Vec3 { x: 8.55, y: 0.0, z: -44.9 }, yaw: 70.0 },
    Stand { at: Vec3 { x: 8.55, y: 0.0, z: -46.3 }, yaw: 95.0 },
];

pub const STAIRS_AT: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -50.2 };
pub const LOOP_SLOT: Slot = Slot { row: 2, bank: 1, desk: 2, side: -1 };
pub const EXPENSE_SLOT: Slot = Slot { row: 9, bank: 1, desk: 1, side: -1 };
/// In the aisle behind the chair of the refused expense.
#[cfg(test)]
pub const EXPENSE_AISLE: Vec3 = Vec3 { x: 27.7, y: 0.0, z: -25.3 };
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
        Who::Meeting => Stand { at: WALL_SCREEN.point(v3(1.6, 0.0, 2.4)), yaw: 10.0 },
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

/// In the aisle behind the first one's chair, where he waits for the player.
pub fn loop_aisle() -> Vec3 {
    slot_place(LOOP_SLOT).transform_point3(v3(0.0, 0.0, 1.75))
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
        let b = self.chunk(L_BOARD, PANEL.at, Reach::Always);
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
                layers: L_BOARD,
            },
        );
        for phone in PHONES {
            let c = self.chunk(if WING.holds(phone.at) { L_WING } else { L_OPEN }, phone.at, Reach::Always);
            self.chunks[c].mesh.phone(phone.place())
        }
        self.items.push(ItemSpot { item: Item::Receipt, at: RECEIPT_AT, yaw: 25.0 })
    }
}
