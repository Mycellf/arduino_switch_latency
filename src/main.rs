#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]
#![feature(let_chains)]

pub mod rng;
pub mod time;

use arduino_hal::{
    port::{
        mode::{Input, PullUp},
        Pin, PinOps,
    },
    prelude::_unwrap_infallible_UnwrapInfallible,
};
use avr_device::interrupt;
use panic_halt as _;
use ufmt::uwriteln;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let mut adc = arduino_hal::Adc::new(dp.ADC, Default::default());
    rng::set_seed(pins.a5.into_analog_input(&mut adc).analog_read(&mut adc) as u32);

    time::nanos_init(dp.TC0);
    unsafe { interrupt::enable() };

    let human_input = pins.d2.into_pull_up_input();
    let mut led_output = pins.d3.into_output();

    loop {
        arduino_hal::delay_ms(rng::rng() % 2000 + 2000);

        led_output.set_high();
        let delay = read_delay_ns(&human_input);

        uwriteln!(serial, "Delay: {}ns", delay).unwrap_infallible();
    }
}

fn read_delay_ns(pin: &Pin<Input<PullUp>, impl PinOps>) -> u64 {
    let start = time::nanos();
    while pin.is_low() {}
    while pin.is_high() {}
    time::nanos() - start
}
