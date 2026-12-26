//! The panel of the big screen.

/// It only ends when everything that shows it is off, in any order.
#[derive(Clone, Copy, Default)]
pub struct Switches {
    pub off: [bool; 3],
}

impl Switches {
    pub fn switch_off(&mut self, index: usize) -> bool {
        if self.off[index] {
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
