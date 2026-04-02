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

    let human_input = pins.d2.into_pull_up_input();
    let mut led_output_1 = pins.d3.into_output();
    let mut led_output_2 = pins.d4.into_output();
    let mut led_output_3 = pins.d5.into_output();
    let relay_input = pins.d6.into_pull_up_input();
    let transistor_input = pins.d7.into_pull_up_input();

    loop {
        // arduino_hal::delay_ms(rng::rng() % 1000 + 1000);
        arduino_hal::delay_ms(100);

        led_output_1.set_high();
        led_output_2.set_high();
        led_output_3.set_high();

        unsafe { interrupt::enable() };
        let delay = read_delay_ns(&relay_input);
        interrupt::disable();

        // uwriteln!(
        //     serial,
        //     "Delay: {}.{}{}{} {}{}{} {}{}{} s",
        //     delay / 1_000_000_000,
        //     (b'0' + (delay / 100_000_000 % 10) as u8) as char,
        //     (b'0' + (delay / 10_000_000 % 10) as u8) as char,
        //     (b'0' + (delay / 1_000_000 % 10) as u8) as char,
        //     (b'0' + (delay / 100_000 % 10) as u8) as char,
        //     (b'0' + (delay / 10_000 % 10) as u8) as char,
        //     (b'0' + (delay / 1_000 % 10) as u8) as char,
        //     (b'0' + (delay / 100 % 10) as u8) as char,
        //     (b'0' + (delay / 10 % 10) as u8) as char,
        //     (b'0' + (delay / 1 % 10) as u8) as char,
        // )
        // .unwrap_infallible();

        uwriteln!(serial, "{}", delay).unwrap_infallible();

        led_output_1.set_low();
        led_output_2.set_low();
        led_output_3.set_low();
    }
}

fn read_delay_ns(pin: &Pin<Input<PullUp>, impl PinOps>) -> u64 {
    let start = time::nanos();
    while pin.is_low() {}
    while pin.is_high() {}
    time::nanos() - start
}
