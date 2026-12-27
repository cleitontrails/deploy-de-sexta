//! The chest of the safe rooms: one, with the same things in both.

use crate::prelude::*;

pub const CHEST_SLOTS: usize = 8;

#[derive(Default)]
pub struct Chest {
    pub slots: [Option<Carried>; CHEST_SLOTS],
    pub is_open: bool,
    /// Which of the two lists the cursor is in, and where.
    pub on_chest: bool,
    pub cursor: usize,
    /// W or S at the last step, to move once per press.
    pub held_ahead: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Moved {
    Done,
    /// There was nothing there.
    Nothing,
    Full,
}

pub fn transfer(from: &mut [Option<Carried>], slot: usize, to: &mut [Option<Carried>]) -> Moved {
    let Some(Some(carried)) = from.get(slot).copied() else { return Moved::Nothing };
    let Some(free) = to.iter().position(Option::is_none) else { return Moved::Full };
    to[free] = Some(carried);
    from[slot] = None;
    Moved::Done
}

impl Chest {
    fn length(&self) -> usize {
        if self.on_chest { CHEST_SLOTS } else { PACK_SLOTS }
    }

    /// `down` rows in the list and, with `across`, to the other one.
    pub fn walk(&mut self, down: i32, across: i32) {
        if across != 0 {
            self.on_chest = !self.on_chest;
            self.cursor = self.cursor.min(self.length() - 1)
        }
        self.cursor = (self.cursor as i32 + down).rem_euclid(self.length() as i32) as usize
    }
}
