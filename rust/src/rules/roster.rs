//! Who has already been saved and what each one left behind. The order is free: any colleague may
//! come first, and the player may leave with only the first one.

use crate::prelude::*;

/// Gabriel, Michel, Ben Hur and Brian, in this order everywhere.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Expenses,
    Meeting,
    Contract,
    Deploy,
}

/// Each help is good for one use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Help {
    None,
    Ready,
    Active,
    Used,
}

pub const EVERYBODY: [Who; 4] = [Who::Expenses, Who::Meeting, Who::Contract, Who::Deploy];

/// The three with a mission of their own; `Deploy` is freed by the rollback.
pub const OTHERS: [Who; 3] = [Who::Expenses, Who::Meeting, Who::Contract];

impl Who {
    pub fn index(&self) -> usize {
        match self {
            Who::Expenses => 0,
            Who::Meeting => 1,
            Who::Contract => 2,
            Who::Deploy => 3,
        }
    }

    pub fn name(&self) -> &'static str {
        &names().coworkers[self.index()]
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Roster {
    pub saved: [bool; 4],
    pub helps: [Help; 4],
}

impl Default for Roster {
    fn default() -> Roster {
        Roster { saved: [false, false, false, false], helps: [Help::None, Help::None, Help::None, Help::None] }
    }
}

impl Roster {
    /// The systems only answer after the rollback, which also frees the first one.
    pub fn is_online(&self) -> bool {
        self.saved[3]
    }

    /// False when it changes nothing: already saved, or the systems are still down.
    pub fn save(&mut self, who: Who) -> bool {
        if self.saved[who.index()] || (who != Who::Deploy && !self.is_online()) {
            return false;
        }
        self.saved[who.index()] = true;
        if who != Who::Deploy {
            self.helps[who.index()] = Help::Ready;
        }
        true
    }

    pub fn is_saved(&self, who: Who) -> bool {
        self.saved[who.index()]
    }

    pub fn count(&self) -> usize {
        let mut total: usize = 0;
        for saved in self.saved {
            if saved {
                total += 1;
            }
        }
        total
    }

    pub fn is_complete(&self) -> bool {
        self.count() == 4
    }

    /// 0 with only the first one saved, 3 with everybody.
    pub fn escalation(&self) -> usize {
        let saved = self.count();
        saved.saturating_sub(1)
    }

    pub fn missing(&self) -> Vec<Who> {
        let mut left: Vec<Who> = Vec::new();
        for who in OTHERS {
            if !self.is_saved(who) {
                left.push(who)
            }
        }
        left
    }

    pub fn help(&self, who: Who) -> Help {
        self.helps[who.index()]
    }

    /// `Ready` -> `Active`, for the help that lasts.
    pub fn start_help(&mut self, who: Who) -> bool {
        if self.help(who) != Help::Ready {
            return false;
        }
        self.helps[who.index()] = Help::Active;
        true
    }

    /// True only once.
    pub fn use_help(&mut self, who: Who) -> bool {
        if !(matches!(self.help(who), Help::Ready | Help::Active)) {
            return false;
        }
        self.helps[who.index()] = Help::Used;
        true
    }
}
