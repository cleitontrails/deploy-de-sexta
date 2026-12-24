//! The rescue, as facts. The order is suggested, not forced: whoever takes the badge before
//! finding the coworker loses nothing.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Find,
    Badge,
    Servers,
    Fetch,
    Exit,
    Done,
}

#[derive(Clone, Copy, Default)]
pub struct Mission {
    pub found: bool,
    pub has_badge: bool,
    pub rolled_back: bool,
    pub joined: bool,
    pub escaped: bool,
}

impl Mission {
    pub fn step(&self) -> Goal {
        if self.escaped {
            return Goal::Done;
        }
        if self.joined {
            return Goal::Exit;
        }
        if self.rolled_back {
            return Goal::Fetch;
        }
        if !self.found {
            return Goal::Find;
        }
        if self.has_badge { Goal::Servers } else { Goal::Badge }
    }

    pub fn objective(&self) -> String {
        match self.step() {
            Goal::Find => format!("Ache {} na mesa dele, no meio do andar.", names().coworkers[3]),
            Goal::Badge => format!("Pegue seu crachá na sala do {}, ao lado do telão.", names().manager),
            Goal::Servers => format!("Faça o rollback do {} na sala de servidores, perto do elevador.", names().deploy_system),
            Goal::Fetch => format!("Volte à mesa de {}.", names().coworkers[3]),
            Goal::Exit => format!("Leve {} até a saída, na outra ponta do corredor.", names().coworkers[3]),
            Goal::Done => "Vá para casa.".to_string(),
        }
    }

    // Each returns true only the first time.
    pub fn find_coworker(&mut self) -> bool {
        let first = !self.found;
        self.found = true;
        first
    }

    pub fn take_badge(&mut self) -> bool {
        let first = !self.has_badge;
        self.has_badge = true;
        first
    }

    pub fn roll_back(&mut self) -> bool {
        let first = self.has_badge && !self.rolled_back;
        self.rolled_back = self.rolled_back || first;
        first
    }

    pub fn join(&mut self) -> bool {
        let first = self.rolled_back && !self.joined;
        self.joined = self.joined || first;
        first
    }

    pub fn escape(&mut self) -> bool {
        let first = self.joined && !self.escaped;
        self.escaped = self.escaped || first;
        first
    }

    /// From the moment the coworker is free, a capture starts over from there.
    #[cfg(test)]
    pub fn has_checkpoint(&self) -> bool {
        self.rolled_back && !self.escaped
    }

    pub fn restore_checkpoint(&mut self) {
        self.found = true;
        self.has_badge = true;
        self.rolled_back = true;
        self.joined = true;
    }
}
