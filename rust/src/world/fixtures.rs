//! Where the night happens: the terminal, the panel of the big screen,
//! the phones, the places under the desks and the waiting points. The numbers are
//! those of the approved plan.

use crate::prelude::*;

/// A point and where it faces, in degrees.
#[derive(Clone, Copy)]
pub struct Stand {
    pub at: Vec3,
    pub yaw: f32,
}

/// The user's own computer, where the rollback is done: the desk drawn with Leonardo's name.
pub const OWN_SLOT: Slot = slot(37, 0, 1);
/// The place of that slot.
pub const TERMINAL: Stand = Stand { at: Vec3 { x: -27.25, y: 0.0, z: -17.625 }, yaw: 0.0 };
/// The big screen of the endless meeting, on the north wall of the auditorium, and its buttons beside the
/// stage.
pub const WALL_SCREEN: Stand = Stand { at: Vec3 { x: 18.0, y: 0.0, z: -84.9 }, yaw: 0.0 };
pub const PANEL: Stand = Stand { at: Vec3 { x: 25.3, y: 0.0, z: -84.89 }, yaw: 0.0 };

pub const PHONES: [Stand; 11] = [
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -6.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 8.99, y: 0.0, z: -120.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -99.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: -29.99, y: 0.0, z: -47.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -29.99, y: 0.0, z: -12.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -10.2, y: 0.0, z: -78.11 }, yaw: 180.0 },
    Stand { at: Vec3 { x: -8.0, y: 0.0, z: -80.39 }, yaw: 0.0 },
    Stand { at: Vec3 { x: -71.49, y: 0.0, z: -138.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: 10.5, y: 0.0, z: -84.89 }, yaw: 0.0 },
    Stand { at: Vec3 { x: 26.99, y: 0.0, z: -50.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: -33.8, y: 0.0, z: -133.11 }, yaw: 180.0 },
];

#[cfg(test)]
pub const STAIRS_AT: Vec3 = Vec3 { x: -17.0, y: 0.0, z: -74.5 };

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

impl Plan {
    /// The screen of the rollback, the panel and the phones.
    pub fn fixtures(&mut self) {
        self.panel(0.55, 0.32, TERMINAL.point(v3(0.0, 1.07, -0.112)), SCREEN_BLANK, TERMINAL.yaw, L_IT);
        self.light(TERMINAL.point(v3(0.0, 1.2, 0.4)), v3(0.5, 1.0, 0.7), 1.1, 3.2, L_IT);
        self.thing("interruptores", 0, PANEL.place(), L_OPEN, Mesh::switch_box);
        self.write(
            &names().meetings,
            Lettering {
                at: PANEL.point(v3(0.0, 1.9, 0.03)),
                yaw: PANEL.yaw,
                pixel: 0.022,
                color: v3(0.95, 0.9, 0.7),
                centered: true,
                limit: 0.0,
                layers: L_OPEN,
            },
        );
        for phone in PHONES {
            self.thing("telefone", 0, phone.place(), L_OPEN, Mesh::phone)
        }
        // As sabotagens. Sem letreiro nenhum: cada uma se reconhece pela forma e pela luz.
        self.thing("quadro geral", 0, POWER_BOARD.place(), L_OPEN, Mesh::main_board);
        self.light(POWER_BOARD.point(v3(0.0, 2.3, 0.6)), v3(1.0, 0.62, 0.12), 1.3, 4.5, L_OPEN);
        self.thing("painel de rede", 0, NETWORK_RACK.place(), L_SERVERS, Mesh::network_panel);
        self.light(NETWORK_RACK.point(v3(0.0, 1.7, 0.5)), v3(0.25, 1.0, 0.45), 1.0, 2.8, L_SERVERS);
        self.thing("relógio de ponto", 0, MAIL_DESK.place(), L_OPEN, Mesh::time_clock);
        self.panel(0.3, 0.14, MAIL_DESK.point(v3(0.0, 1.52, 0.128)), SCREEN_BLANK, MAIL_DESK.yaw, L_OPEN);
        self.light(MAIL_DESK.point(v3(0.0, 1.6, 0.6)), v3(0.5, 1.0, 0.7), 1.0, 3.0, L_OPEN);
    }
}
