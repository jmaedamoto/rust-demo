#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ControllerState {
    pub a: bool,
    pub b: bool,
    pub select: bool,
    pub start: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Controller {
    state: ControllerState,
    shift: u8,
    strobe: bool,
}

impl Controller {
    pub fn set_state(&mut self, state: ControllerState) {
        self.state = state;
        if self.strobe {
            self.reload();
        }
    }

    pub fn write_strobe(&mut self, value: u8) {
        self.strobe = value & 1 != 0;
        if self.strobe {
            self.reload();
        }
    }

    pub fn read(&mut self) -> u8 {
        if self.strobe {
            self.reload();
        }

        let value = self.shift & 1;
        self.shift = (self.shift >> 1) | 0x80;
        value
    }

    fn reload(&mut self) {
        self.shift = self.state.bits();
    }
}

impl ControllerState {
    fn bits(self) -> u8 {
        u8::from(self.a)
            | (u8::from(self.b) << 1)
            | (u8::from(self.select) << 2)
            | (u8::from(self.start) << 3)
            | (u8::from(self.up) << 4)
            | (u8::from(self.down) << 5)
            | (u8::from(self.left) << 6)
            | (u8::from(self.right) << 7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_buttons_in_nes_serial_order() {
        let mut controller = Controller::default();
        controller.set_state(ControllerState {
            a: true,
            b: false,
            select: true,
            start: false,
            up: true,
            down: false,
            left: true,
            right: false,
        });

        controller.write_strobe(1);
        controller.write_strobe(0);

        let reads = (0..8).map(|_| controller.read()).collect::<Vec<_>>();
        assert_eq!(reads, vec![1, 0, 1, 0, 1, 0, 1, 0]);
        assert_eq!(controller.read(), 1);
    }

    #[test]
    fn strobe_reads_current_a_button() {
        let mut controller = Controller::default();
        controller.write_strobe(1);
        controller.set_state(ControllerState {
            a: true,
            ..ControllerState::default()
        });

        assert_eq!(controller.read(), 1);
        controller.set_state(ControllerState::default());
        assert_eq!(controller.read(), 0);
    }
}
