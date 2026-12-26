//! Diyotsuz matris: secili olmayan cikis hatti bosta (hi-Z) kalir, QMK gibi.
use embassy_rp::gpio::Flex;
use embedded_hal::digital::{ErrorType, OutputPin};

pub struct HiZ(Flex<'static>);

impl HiZ {
    pub fn new(mut pin: Flex<'static>) -> Self {
        pin.set_as_input();
        Self(pin)
    }
}

impl ErrorType for HiZ {
    type Error = core::convert::Infallible;
}

impl OutputPin for HiZ {
    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.0.set_high();
        self.0.set_as_output();
        Ok(())
    }

    fn set_low(&mut self) -> Result<(), Self::Error> {
        // once hatti bosalt, sonra serbest birak
        self.0.set_low();
        cortex_m::asm::delay(125);
        self.0.set_as_input();
        Ok(())
    }
}
