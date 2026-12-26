//! Where the rescue happens: the colleagues, the terminal, the totem, the panel of the big screen,
//! the phones, the places under the desks and the waiting points. The numbers are
//! those of the approved plan.

use crate::prelude::*;

/// A point and where it faces, in degrees.
#[derive(Clone, Copy)]
pub struct Stand {
    pub at: Vec3,
    pub yaw: f32,
}

/// The user's own computer, where the rollback is done: the desk at the south-east corner of the IT room.
pub const OWN_SLOT: Slot = slot(29, 3, 1);
/// The place of that slot.
pub const TERMINAL: Stand = Stand { at: Vec3 { x: -17.1, y: 0.0, z: -12.625 }, yaw: 0.0 };
/// In the main corridor, on the other side of the glass from whoever waits for the contract.
pub const TOTEM: Stand = Stand { at: Vec3 { x: 8.62, y: 0.0, z: -70.4 }, yaw: -90.0 };
/// The big screen of the endless meeting, on the west wall of the large glass room to the south.
pub const WALL_SCREEN: Stand = Stand { at: Vec3 { x: -32.0, y: 0.0, z: -74.8 }, yaw: 90.0 };
pub const PANEL: Stand = Stand { at: Vec3 { x: -32.0, y: 0.0, z: -79.8 }, yaw: 90.0 };

pub const PHONES: [Stand; 11] = [
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -35.2 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -9.4 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 5.59, y: 0.0, z: -25.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -14.89, y: 0.0, z: -10.1 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -24.0, y: 0.0, z: -23.61 }, yaw: 180.0 },
    Stand { at: Vec3 { x: -21.5, y: 0.0, z: -47.99 }, yaw: 0.0 },
    Stand { at: Vec3 { x: -3.4, y: 0.0, z: -58.39 }, yaw: 0.0 },
    Stand { at: Vec3 { x: -8.0, y: 0.0, z: -65.11 }, yaw: 180.0 },
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -67.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -88.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: -31.99, y: 0.0, z: -85.0 }, yaw: 90.0 },
];

/// Loudspeakers from which Michel calls Daniel.
pub const SPEAKERS: [Vec3; 10] = [
    Vec3 { x: 0.6, y: 0.0, z: -8.5 },
    Vec3 { x: -8.5, y: 0.0, z: -27.0 },
    Vec3 { x: -24.0, y: 0.0, z: -26.5 },
    Vec3 { x: -24.0, y: 0.0, z: -45.4 },
    Vec3 { x: -5.5, y: 0.0, z: -53.4 },
    Vec3 { x: -25.0, y: 0.0, z: -66.5 },
    Vec3 { x: -15.5, y: 0.0, z: -96.6 },
    Vec3 { x: 7.5, y: 0.0, z: -80.0 },
    Vec3 { x: 11.2, y: 0.0, z: -29.0 },
    Vec3 { x: 11.0, y: 0.0, z: -4.4 },
];

pub const STAIRS_AT: Vec3 = Vec3 { x: -17.2, y: 0.0, z: -53.5 };
pub const LOOP_SLOT: Slot = slot(2, 1, 1);
pub const EXPENSE_SLOT: Slot = slot(19, 1, 1);
/// In front of the machine of the market.
pub const RECEIPT_AT: Vec3 = Vec3 { x: -7.3, y: 0.0, z: -96.8 };

/// The doors that Ben Hur can hold: the first ones of `DOORS`.
pub const HOLDABLE_DOORS: usize = 10;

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
        Who::Meeting => Stand { at: WALL_SCREEN.point(v3(1.6, 0.0, 2.4)), yaw: WALL_SCREEN.yaw + 10.0 },
        Who::Contract => Stand { at: v3(4.9, 0.0, -70.3), yaw: 80.0 },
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
    /// The screen of the rollback, the totem, the panel, the phones and the receipt.
    pub fn fixtures(&mut self) {
        self.panel(0.55, 0.32, TERMINAL.point(v3(0.0, 1.07, -0.112)), SCREEN_BLANK, TERMINAL.yaw, L_IT);
        self.light(TERMINAL.point(v3(0.0, 1.2, 0.4)), v3(0.5, 1.0, 0.7), 1.1, 3.2, L_IT);
        self.thing("totem", 0, TOTEM.place(), L_OPEN, Mesh::totem);
        self.solids.push(Solid::turned(TOTEM.at, radians(TOTEM.yaw), v3(0.0, 0.75, -0.02), v3(0.6, 1.5, 0.3), ON_WORLD));
        self.thing("interruptores", 0, PANEL.place(), L_OPEN, Mesh::switch_box);
        self.write(
            &names().meetings,
            Lettering {
                at: PANEL.point(v3(0.0, 1.78, 0.03)),
                yaw: PANEL.yaw,
                pixel: 0.012,
                color: v3(0.95, 0.9, 0.7),
                centered: true,
                limit: 0.0,
                layers: L_OPEN,
            },
        );
        for phone in PHONES {
            self.thing("telefone", 0, phone.place(), L_OPEN, Mesh::phone)
        }
        // As sabotagens.
        self.thing("disjuntor", 0, POWER_BOARD.place(), L_OPEN, Mesh::breaker_box);
        self.thing("interruptores", 0, NETWORK_RACK.place(), L_SERVERS, Mesh::switch_box);
        self.panel(0.55, 0.32, MAIL_DESK.point(v3(0.0, 1.07, -0.112)), SCREEN_BLANK, MAIL_DESK.yaw, L_HR);
        self.light(MAIL_DESK.point(v3(0.0, 1.2, 0.4)), v3(0.5, 1.0, 0.7), 1.1, 3.2, L_HR);
        for (stand, text, y, layers) in [
            (POWER_BOARD, "QUADRO GERAL", 1.86, L_OPEN),
            (NETWORK_RACK, "REDE", 1.82, L_SERVERS),
            (MAIL_DESK, "PONTO E E-MAIL", 1.34, L_HR),
        ] {
            self.write(
                text,
                Lettering {
                    at: stand.point(v3(0.0, y, 0.05)),
                    yaw: stand.yaw,
                    pixel: 0.01,
                    color: v3(1.0, 0.8, 0.25),
                    centered: true,
                    limit: 0.0,
                    layers,
                },
            )
        }
    }
}
