
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Input, Pull};
use embassy_stm32::rcc::{Hsi48Config, Sysclk};
use embassy_stm32::spi::{self, Spi};
use embassy_stm32::time::Hertz;
use embassy_time::Timer;
use panic_halt as _;

#[derive(Clone, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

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


pub const TICK_MS: u64 = 40;

const SUB: i16 = 16;
const GRAVITY: i16 = 2; 
const FLAP: i16 = -11; 
const MAX_FALL: i16 = 8; 
const BIRD_X: i16 = 1; 
const GAP: i16 = 3;
const SPACING: i16 = 5; 

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Ready,
    Playing,
    Dead,
}

#[derive(Clone, Copy)]
struct Pipe {
    x: i16,
    gap_top: i16,
}

pub struct Game {
    pub state: State,
    pub score: u8,
    y: i16,
    vy: i16,
    pipes: [Pipe; 2],
    pipe_timer: u8,
    dead_timer: u16,
    frames: u32,
    seed: u32,
}

fn random(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

impl Game {
    pub fn new(seed: u32) -> Game {
        let mut g = Game {
            state: State::Ready,
            score: 0,
            y: 3 * SUB,
            vy: 0,
            pipes: [Pipe { x: 8, gap_top: 2 }, Pipe { x: 8 + SPACING, gap_top: 2 }],
            pipe_timer: 0,
            dead_timer: 0,
            frames: 0,
            seed: if seed == 0 { 1 } else { seed },
        };
        g.reset();
        g
    }

    fn reset(&mut self) {
        self.state = State::Ready;
        self.score = 0;
        self.y = 3 * SUB;
        self.vy = 0;
        self.pipe_timer = 0;
        let first = (random(&mut self.seed) % 4) as i16 + 1;
        self.pipes[0] = Pipe { x: 8, gap_top: first };
        self.pipes[1] = Pipe { x: 8 + SPACING, gap_top: self.next_gap(first) };
    }

    fn next_gap(&mut self, prev: i16) -> i16 {
        let shift = (random(&mut self.seed) % 5) as i16 - 2;
        (prev + shift).clamp(0, 8 - GAP)
    }

    fn pipe_delay(&self) -> u8 {
        let d = 7 - (self.score / 5) as i16;
        d.max(4) as u8
    }

    pub fn press(&mut self) {
        self.seed ^= self.frames.wrapping_mul(2654435761);
        if self.seed == 0 {
            self.seed = 1;
        }
        match self.state {
            State::Ready => {
                self.state = State::Playing;
                self.vy = FLAP;
            }
            State::Playing => self.vy = FLAP,
            State::Dead => {
                if self.dead_timer > 12 {
                    self.reset();
                }
            }
        }
    }

    pub fn step(&mut self) {
        self.frames = self.frames.wrapping_add(1);
        match self.state {
            State::Ready => {
                self.y = if (self.frames / 8) % 2 == 0 { 3 * SUB } else { 4 * SUB };
            }
            State::Dead => self.dead_timer = self.dead_timer.saturating_add(1),
            State::Playing => {
                self.vy = (self.vy + GRAVITY).min(MAX_FALL);
                self.y += self.vy;
                if self.y < 0 {
                    self.y = 0;
                    self.vy = 0;
                }
                if self.y > 7 * SUB {
                    self.die();
                    return;
                }

                self.pipe_timer += 1;
                if self.pipe_timer >= self.pipe_delay() {
                    self.pipe_timer = 0;
                    for i in 0..2 {
                        self.pipes[i].x -= 1;
                        if self.pipes[i].x == BIRD_X - 1 {
                            self.score = self.score.saturating_add(1);
                        }
                    }
                    for i in 0..2 {
                        if self.pipes[i].x < 0 {
                            let other = self.pipes[1 - i];
                            self.pipes[i].x = other.x + SPACING;
                            self.pipes[i].gap_top = self.next_gap(other.gap_top);
                        }
                    }
                }

                if self.hit() {
                    self.die();
                }
            }
        }
    }

    fn bird_row(&self) -> i16 {
        (self.y + SUB / 2) / SUB
    }

    fn hit(&self) -> bool {
        let row = self.bird_row();
        self.pipes
            .iter()
            .any(|p| p.x == BIRD_X && (row < p.gap_top || row >= p.gap_top + GAP))
    }

    fn die(&mut self) {
        self.state = State::Dead;
        self.dead_timer = 0;
    }

    pub fn draw(&self, px: &mut [Rgb; 64]) {
        let sky = Rgb { r: 0, g: 0, b: 3 };
        let pipe = Rgb { r: 0, g: 14, b: 0 };
        let bird = Rgb { r: 24, g: 16, b: 0 };
        let red = Rgb { r: 30, g: 0, b: 0 };
        let white = Rgb { r: 18, g: 18, b: 18 };

        for p in px.iter_mut() {
            *p = sky;
        }

        if self.state == State::Dead && self.dead_timer > 12 {
            for p in px.iter_mut() {
                *p = Rgb { r: 0, g: 0, b: 0 };
            }
            let s = self.score.min(99);
            draw_digit(px, s / 10, 0, white);
            draw_digit(px, s % 10, 4, white);
            return;
        }

        for p in self.pipes.iter() {
            if p.x >= 0 && p.x < 8 {
                for row in 0..8 {
                    if row < p.gap_top || row >= p.gap_top + GAP {
                        px[(row * 8 + p.x) as usize] = pipe;
                    }
                }
            }
        }

        let row = self.bird_row().clamp(0, 7);
        let color = if self.state == State::Dead {
            if (self.dead_timer / 3) % 2 == 0 { red } else { sky }
        } else {
            bird
        };
        px[(row * 8 + BIRD_X) as usize] = color;
    }
}

const FONT: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_010_010_010,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

fn draw_digit(px: &mut [Rgb; 64], d: u8, left: usize, c: Rgb) {
    let bits = FONT[d as usize];
    for row in 0..5 {
        for col in 0..3 {
            let bit = 14 - (row * 3 + col);
            if (bits >> bit) & 1 == 1 {
                px[(row + 1) * 8 + left + col + 1] = c;
            }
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
    let mut pixels = [Rgb { r: 0, g: 0, b: 0 }; LEDS];
    let mut game = Game::new(12345);
    let mut was_pressed = false;

    loop {
        let pressed = button.is_low();
        if pressed && !was_pressed {
            game.press();
        }
        was_pressed = pressed;

        game.step();
        game.draw(&mut pixels);
        encode(&pixels, &mut buf);
        spi.blocking_write(&buf).unwrap();

        Timer::after_millis(TICK_MS).await;
    }
}
