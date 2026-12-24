//! The three missions of the colleagues: the rejected expense, the endless meeting and the expired
//! contract.

/// Find the receipt, attach it. The receipt may be found before anybody asks.
#[derive(Clone, Copy, Default)]
pub struct ExpenseReport {
    pub has_receipt: bool,
    pub attached: bool,
}

impl ExpenseReport {
    pub fn take_receipt(&mut self) -> bool {
        let first = !self.has_receipt;
        self.has_receipt = true;
        first
    }

    pub fn can_attach(&self, online: bool) -> bool {
        online && self.has_receipt && !self.attached
    }

    pub fn attach(&mut self, online: bool) -> bool {
        if !self.can_attach(online) {
            return false;
        }
        self.attached = true;
        true
    }
}

/// It only ends when everything that shows it is off, in any order.
#[derive(Clone, Copy, Default)]
pub struct EndlessMeeting {
    pub off: [bool; 3],
}

impl EndlessMeeting {
    pub fn switch_off(&mut self, index: usize, online: bool) -> bool {
        if !online || self.off[index] {
            return false;
        }
        self.off[index] = true;
        true
    }

    pub fn remaining(&self) -> usize {
        let mut left: usize = 0;
        for off in self.off {
            if !off {
                left += 1;
            }
        }
        left
    }

    pub fn is_over(&self) -> bool {
        self.remaining() == 0
    }
}

pub const RENEWAL_STEPS: usize = 3;

/// Renewed in steps with the key held down. Letting go in the middle of a step loses that step
/// little by little, but never the ones already signed.
#[derive(Clone, Copy)]
pub struct ContractRenewal {
    /// For the whole renewal.
    pub seconds: f32,
    /// How many times faster a step is lost.
    pub expiry: f32,
    pub progress: f32,
}

impl ContractRenewal {
    pub fn signed_steps(&self) -> usize {
        (self.progress * RENEWAL_STEPS as f32 + 0.0001) as usize
    }

    /// Returns true when this moment signs a step.
    pub fn hold(&mut self, delta: f32) -> bool {
        let before = self.signed_steps();
        self.progress = (self.progress + delta / self.seconds).min(1.0);
        if self.signed_steps() == before {
            return false;
        }
        // A long frame does not carry over.
        self.progress = (self.signed_steps() as f32) / RENEWAL_STEPS as f32;
        true
    }

    /// Returns true if something was lost.
    pub fn rest(&mut self, delta: f32) -> bool {
        let kept = (self.signed_steps() as f32) / RENEWAL_STEPS as f32;
        if self.progress <= kept {
            return false;
        }
        self.progress = (self.progress - delta * self.expiry / self.seconds).max(kept);
        true
    }

    pub fn is_done(&self) -> bool {
        self.progress >= 1.0
    }
}
