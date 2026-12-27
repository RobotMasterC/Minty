// Spinning Hack Club logo

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Input, Pull};
use embassy_stm32::rcc::{Hsi48Config, Sysclk};
use embassy_stm32::spi::{self, Spi};
use embassy_stm32::time::Hertz;
use embassy_time::Timer;
use panic_halt as _;


const SPIN_MS: u64 = 3000;
const STEPS: u32 = 128;
const TICK_MS: u64 = SPIN_MS / STEPS as u64;

const LOGO: [u8; 8] = [
    0b00000000,
    0b01100000,
    0b01100000,
    0b01111100,
    0b01110110,
    0b01100110,
    0b01100110,
    0b01100110,
];

// ---------- leds ----------

#[derive(Clone, Copy)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

const OFF: Rgb = Rgb { r: 0, g: 0, b: 0 };
const LEDS: usize = 64;
const BUF_LEN: usize = LEDS * 12 + 120;

fn pattern(bit: u8) -> u8 {
    if bit == 1 { 0b1100 } else { 0b1000 }
}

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

const COS: [i32; 128] = [
    1024, 1023, 1019, 1013, 1004, 993, 980, 964, 946, 926, 903, 878, 851, 822, 792, 759,
    724, 688, 650, 610, 569, 526, 483, 438, 392, 345, 297, 249, 200, 150, 100, 50,
    0, -50, -100, -150, -200, -249, -297, -345, -392, -438, -483, -526, -569, -610, -650, -688,
    -724, -759, -792, -822, -851, -878, -903, -926, -946, -964, -980, -993, -1004, -1013, -1019, -1023,
    -1024, -1023, -1019, -1013, -1004, -993, -980, -964, -946, -926, -903, -878, -851, -822, -792, -759,
    -724, -688, -650, -610, -569, -526, -483, -438, -392, -345, -297, -249, -200, -150, -100, -50,
    0, 50, 100, 150, 200, 249, 297, 345, 392, 438, 483, 526, 569, 610, 650, 688,
    724, 759, 792, 822, 851, 878, 903, 926, 946, 964, 980, 993, 1004, 1013, 1019, 1023,
];

fn background(x: i32, y: i32) -> Rgb {
    let t = x + y; // 0 to 14
    Rgb {
        r: 30,
        g: (12 - t * 12 / 14) as u8,
        b: (t * 6 / 14) as u8,
    }
}

const LETTER: Rgb = Rgb { r: 22, g: 22, b: 22 };
const SLICES: i32 = 32;

fn draw(frame: u32, px: &mut [Rgb; LEDS]) {
    let c = COS[(frame % STEPS) as usize];


    let light = 64 + c.abs() * 63 / 1024;
    let half = c.abs() * 4; 

    for y in 0..8i32 {
        for x in 0..8i32 {
            let (mut r, mut g, mut b) = (0i32, 0i32, 0i32);
            for k in 0..SLICES {
                let p = ((x * SLICES + k) * 1024 + 512) / SLICES - 4 * 1024;
                if p <= -half || p >= half {
                    continue; 
                }

                let mut u = (p + half) * 8 / (2 * half);
                if c < 0 {
                    u = 7 - u; 
                }
                let on = (LOGO[y as usize] >> (7 - u)) & 1 == 1;
                let col = if on { LETTER } else { background(u, y) };
                r += col.r as i32;
                g += col.g as i32;
                b += col.b as i32;
            }
            px[(y * 8 + x) as usize] = Rgb {
                r: (r * light / 127 / SLICES) as u8,
                g: (g * light / 127 / SLICES) as u8,
                b: (b * light / 127 / SLICES) as u8,
            };
        }
    }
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
    let mut pixels = [OFF; LEDS];
    let mut frame: u32 = 0;
    let mut paused = false;
    let mut was_pressed = false;

    loop {
        let pressed = button.is_low();
        if pressed && !was_pressed {
            paused = !paused;
        }
        was_pressed = pressed;

        draw(frame, &mut pixels);
        encode(&pixels, &mut buf);
        spi.blocking_write(&buf).unwrap();

        if !paused {
            frame = frame.wrapping_add(1);
        }
        Timer::after_millis(TICK_MS).await;
    }
}
