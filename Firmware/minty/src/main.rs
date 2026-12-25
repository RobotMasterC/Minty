#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Input, Pull};
use embassy_stm32::rcc::{Hsi48Config, Sysclk};
use embassy_time::Timer;
use panic_halt as _;
use embassy_stm32::spi::{self, Spi};
use embassy_stm32::time::Hertz;

#[derive(Clone, Copy)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

const LEDS: usize = 64;
const BUF_LEN: usize = LEDS * 12 + 120;

fn encode(pixels: &[Rgb; LEDS], buf: &mut [u8; BUF_LEN]) {
    let mut i = 0;
    for p in pixels {
        for byte in [p.g, p.r, p.b] {
            for pair in 0..4 {
                let first = (byte >> (7 - pair * 2)) & 1;
                let second = (byte >> (6 - pair * 2)) & 1;
                buf[i] = (pattern(first) << 4) | pattern(second);
                i += 1;
            }
        }
    }
}

fn pattern(bit: u8) -> u8 {
    if bit == 1 { 0b1100 } else { 0b1000 }
}
fn wheel(pos: u8) -> Rgb {
    if pos < 85 {
        Rgb { r: 255 - pos * 3, g: pos * 3, b: 0 }
    } else if pos < 170 {
        let p = pos - 85;
        Rgb { r: 0, g: 255 - p * 3, b: p * 3 }
    } else {
        let p = pos - 170;
        Rgb { r: p * 3, g: 0, b: 255 - p * 3 }
    }
}

fn dim(c: Rgb) -> Rgb {
    Rgb { r: c.r / 8, g: c.g / 8, b: c.b / 8 }
}

fn random(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = embassy_stm32::Config::default();
    config.rcc.hsi48 = Some(Hsi48Config { sync_from_usb: false });
    config.rcc.sys = Sysclk::HSI48;
    let p = embassy_stm32::init(config);
    let button = Input::new(p.PA0, Pull::Up);
    let mut spi_config = spi::Config::default();
    spi_config.frequency = Hertz(3_000_000);
    let mut spi = Spi::new_blocking_txonly(p.SPI1, p.PA5, p.PA7, spi_config);
    let mut buf = [0u8; BUF_LEN];
    let mut pixels = [Rgb { r: 0, g: 0, b: 0 }; LEDS];
    let mut mode: u8 = 0;
    let mut t: u8 = 0;
    let mut seed: u32 = 12345;
    let mut snow = [0u8; LEDS];
    let mut was_pressed = false;
    loop {
        let pressed = button.is_low();

        if pressed && !was_pressed {
            mode = (mode + 1) % 2;
        }
        was_pressed = pressed;

        Timer::after_millis(if mode == 0 { 20 } else { 150 }).await;
        if mode == 0 {
            for row in 0..8 {
                for col in 0..8 {
                    let pos = (col as u8 * 32).wrapping_add(row as u8 * 8).wrapping_add(t);
                    pixels[row * 8 + col] = dim(wheel(pos));
                }
            }
            t = t.wrapping_add(2);
        } else {
            for i in (8..LEDS).rev() {
                snow[i] = snow[i - 8];
            }
            for col in 0..8 {
                snow[col] = if random(&mut seed) % 12 == 0 { 1 } else { 0 };
            }
            for i in 0..LEDS {
                pixels[i] = if snow[i] == 1 {
                    Rgb { r: 25, g: 25, b: 30 }
                } else {
                    Rgb { r: 0, g: 0, b: 0 }
                };
            }
        }

        encode(&pixels, &mut buf);
        spi.blocking_write(&buf).unwrap();
    }
}
