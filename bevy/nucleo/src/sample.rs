//! Os corpos, as texturas e os movimentos da proposta C, de `rust/src/sample`. Os programas da placa e as
//! medições de lá não entram: aqui quem desenha é o Bevy.

#[path = "../../../rust/src/sample/bodies.rs"]
mod bodies;
#[cfg(test)]
#[path = "../../../rust/src/sample/bodies_tests.rs"]
mod bodies_tests;
#[path = "../../../rust/src/sample/dynamics.rs"]
mod dynamics;
#[path = "../../../rust/src/sample/textures.rs"]
mod textures;

use crate::prelude::{PackedVertex, Vec3, v3};

pub use bodies::*;
pub use dynamics::*;
pub use textures::*;

/// Faz as vezes de `rust/src/sample/gl.rs`: guarda as texturas pintadas em vez de mandá-las à placa.
pub mod gl {
    use std::cell::RefCell;

    pub enum Pixels {
        Full(Vec<[u8; 4]>),
        Half(Vec<u16>),
    }

    thread_local! {
        static PAINTED: RefCell<Vec<[u8; 4]>> = const { RefCell::new(Vec::new()) };
    }

    pub fn layers(pixels: &Pixels, side: usize, count: usize) -> u32 {
        if let Pixels::Full(all) = pixels {
            assert_eq!(all.len(), side * side * count);
            PAINTED.with_borrow_mut(|kept| kept.clone_from(all))
        }
        1
    }

    pub fn take() -> Vec<[u8; 4]> {
        PAINTED.take()
    }
}

/// Todas as texturas, quadradas e uma atrás da outra.
pub struct Sheet {
    pub side: usize,
    pub pixels: Vec<[u8; 4]>,
}

impl Sheet {
    /// Leva um ou dois segundos: são dezenas de pinturas. `None` se a fonte não puder ser lida.
    pub fn paint(side: usize, dirt: f32) -> Option<Sheet> {
        fine_sheet(side, dirt, false)?;
        Some(Sheet { side, pixels: gl::take() })
    }

    pub fn tile(&self, tile: u32) -> &[[u8; 4]] {
        let size = self.side * self.side;
        &self.pixels[tile as usize * size..][..size]
    }
}

/// Onde cada ponto do corpo em movimento está agora, e para onde ele olha.
pub fn posed(living: &Living) -> impl Iterator<Item = (Vec3, Vec3)> {
    /// `PackedVertex` como ele é na memória: só o lugar tem uma função para ler.
    #[repr(C)]
    struct Bare {
        at: [f32; 3],
        normal: [i8; 4],
        _rest: [u32; 6],
    }
    const { assert!(size_of::<Bare>() == size_of::<PackedVertex>() && align_of::<Bare>() == align_of::<PackedVertex>()) }
    let all = living.vertices();
    // SAFETY: os dois são `repr(C)`, começam com os mesmos campos e têm o mesmo tamanho, conferido acima; o
    // que sobra são bytes comuns, válidos como `u32`.
    let bare = unsafe { std::slice::from_raw_parts(all.as_ptr().cast::<Bare>(), all.len()) };
    bare.iter().map(|b| {
        let [x, y, z] = [b.normal[0], b.normal[1], b.normal[2]].map(|n| f32::from(n) / 127.0);
        (v3(b.at[0], b.at[1], b.at[2]), v3(x, y, z))
    })
}
