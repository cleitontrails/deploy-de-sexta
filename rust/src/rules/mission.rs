//! The night, as facts. The order is suggested, not forced: whoever does the rollback before finding
//! the coworker loses nothing. Nobody leaves the building while Daniel stands.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Find,
    /// The three who are stuck somewhere else.
    Rescue,
    Rollback,
    /// Everybody is out: the gun, and then Daniel.
    Fight,
    /// In the pocket of the body.
    Badge,
    Exit,
    Done,
}

#[derive(Clone, Copy, Default)]
pub struct Mission {
    pub found: bool,
    pub rolled_back: bool,
    /// The three others: in any order, before or after the rollback.
    pub others_saved: bool,
    pub everybody_saved: bool,
    pub daniel_fell: bool,
    pub has_badge: bool,
    /// Out of the door.
    pub won: bool,
}

/// True only the first time.
fn note(fact: &mut bool) -> bool {
    !std::mem::replace(fact, true)
}

impl Mission {
    pub fn step(&self) -> Goal {
        if self.won {
            Goal::Done
        } else if self.has_badge {
            Goal::Exit
        } else if self.daniel_fell {
            Goal::Badge
        } else if self.everybody_saved {
            Goal::Fight
        } else if !self.found {
            Goal::Find
        } else if !self.others_saved {
            Goal::Rescue
        } else {
            Goal::Rollback
        }
    }

    // Each returns true only the first time.
    pub fn find_coworker(&mut self) -> bool {
        note(&mut self.found)
    }

    pub fn roll_back(&mut self) -> bool {
        self.found = true;
        note(&mut self.rolled_back)
    }

    pub fn save_others(&mut self) -> bool {
        note(&mut self.others_saved)
    }

    pub fn save_everybody(&mut self) -> bool {
        self.rolled_back && self.others_saved && note(&mut self.everybody_saved)
    }

    pub fn fell_daniel(&mut self) -> bool {
        self.everybody_saved && note(&mut self.daniel_fell)
    }

    pub fn take_badge(&mut self) -> bool {
        self.daniel_fell && note(&mut self.has_badge)
    }

    pub fn win(&mut self) -> bool {
        self.has_badge && note(&mut self.won)
    }
}
