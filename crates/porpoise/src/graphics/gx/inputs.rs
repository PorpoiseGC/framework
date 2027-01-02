//! Remembers the inputs of the vertices, so that the same ones are not sent again. Sending them costs the processor about 700 cycles.
use super::{Attribute, Input};

/// How many inputs are remembered. A longer list is sent each time.
const MOST: usize = 12;

pub(crate) struct Inputs {
    last: [Option<(u8, u8)>; MOST],
    is_known: bool,
    /// Whether inputs were sent since `new`, also by a list that was called.
    pub(super) were_sent: bool,
}

impl Inputs {
    pub fn new() -> Inputs {
        Inputs { last: [None; MOST], is_known: false, were_sent: false }
    }

    /// Returns `true` if the chip needs these inputs, and remembers them.
    pub fn change(&mut self, inputs: &[(Attribute, Input)]) -> bool {
        let mut next = [None; MOST];
        for (slot, (attribute, input)) in next.iter_mut().zip(inputs) {
            *slot = Some((*attribute as u8, *input as u8));
        }
        let fits = inputs.len() <= MOST;
        if self.is_known && fits && next == self.last {
            return false;
        }
        (self.last, self.is_known, self.were_sent) = (next, fits, true);
        true
    }

    /// A display list, another `gx::draw` or Porpoise itself may have set others.
    pub fn forget(&mut self) {
        (self.is_known, self.were_sent) = (false, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const PLACE: (Attribute, Input) = (Attribute::Position, Input::Direct);
    const COLOR: (Attribute, Input) = (Attribute::Color0, Input::Direct);

    it!("sends the inputs of the vertices only when they change", {
        let mut inputs = Inputs::new();
        expect(inputs.change(&[PLACE])).to_be(true);
        expect(inputs.change(&[PLACE])).to_be(false);
        expect(inputs.change(&[PLACE, COLOR])).to_be(true);
        expect(inputs.change(&[PLACE])).to_be(true);
    });
    it!("sends the inputs again after a display list that has set others", {
        let mut inputs = Inputs::new();
        inputs.change(&[PLACE]);
        inputs.forget();
        expect(inputs.change(&[PLACE])).to_be(true);
    });
    it!("sends a list of inputs that is too long to remember each time", {
        let mut inputs = Inputs::new();
        let long = [PLACE; MOST + 1];
        expect(inputs.change(&long)).to_be(true);
        expect(inputs.change(&long)).to_be(true);
    });
}
