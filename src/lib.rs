//! WASM-4 虚拟掌机：160×160 四色画面，逻辑与其它 Demo 相同，网格 20×20、每格 8 像素。
#![no_std]
extern crate alloc;

use alloc::vec::Vec;

use wasm4::rt::{Resources, Runtime};
use wasm4::sys::{
    BUTTON_1, BUTTON_DOWN, BUTTON_LEFT, BUTTON_RIGHT, BUTTON_UP, DRAW_COLORS, GAMEPAD1,
};
use wasm4::{main, trace};

const GW: i32 = 20;
const GH: i32 = 20;
const CELL: i32 = 8;
const STEP_FRAMES: u32 = 11;

struct Game {
    fb: wasm4::draw::Framebuffer,
    snake: Vec<(i32, i32)>,
    dir: (i32, i32),
    next_dir: (i32, i32),
    food: (i32, i32),
    acc: u32,
    game_over: bool,
    prev_pad: u8,
    frame: u32,
}

fn spawn_food(snake: &[(i32, i32)], seed: u32) -> (i32, i32) {
    let mut used = [false; (GW * GH) as usize];
    for &(x, y) in snake {
        let i = (y * GW + x) as usize;
        if i < used.len() {
            used[i] = true;
        }
    }
    let mut free = 0u32;
    for i in 0..used.len() {
        if !used[i] {
            free += 1;
        }
    }
    if free == 0 {
        return (0, 0);
    }
    let mut pick = (seed.wrapping_mul(1103515245).wrapping_add(12345)) % free;
    for y in 0..GH {
        for x in 0..GW {
            let i = (y * GW + x) as usize;
            if !used[i] {
                if pick == 0 {
                    return (x, y);
                }
                pick -= 1;
            }
        }
    }
    (0, 0)
}

impl Runtime for Game {
    fn start(res: Resources) -> Self {
        let mut g = Game {
            fb: res.framebuffer,
            snake: Vec::new(),
            dir: (1, 0),
            next_dir: (1, 0),
            food: (0, 0),
            acc: 0,
            game_over: false,
            prev_pad: 0,
            frame: 1,
        };
        let cx = GW / 2;
        let cy = GH / 2;
        g.snake.push((cx, cy));
        g.snake.push((cx - 1, cy));
        g.snake.push((cx - 2, cy));
        g.food = spawn_food(&g.snake, g.frame);
        g
    }

    fn update(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let pad = unsafe { *GAMEPAD1 };
        let edge = pad & !self.prev_pad;
        self.prev_pad = pad;

        if self.game_over {
            if edge & BUTTON_1 != 0 {
                self.snake.clear();
                let cx = GW / 2;
                let cy = GH / 2;
                self.snake.push((cx, cy));
                self.snake.push((cx - 1, cy));
                self.snake.push((cx - 2, cy));
                self.dir = (1, 0);
                self.next_dir = (1, 0);
                self.game_over = false;
                self.acc = 0;
                self.food = spawn_food(&self.snake, self.frame);
            }
        } else {
            if edge & BUTTON_UP != 0 && self.dir != (0, 1) {
                self.next_dir = (0, -1);
            }
            if edge & BUTTON_DOWN != 0 && self.dir != (0, -1) {
                self.next_dir = (0, 1);
            }
            if edge & BUTTON_LEFT != 0 && self.dir != (1, 0) {
                self.next_dir = (-1, 0);
            }
            if edge & BUTTON_RIGHT != 0 && self.dir != (-1, 0) {
                self.next_dir = (1, 0);
            }

            self.acc += 1;
            if self.acc >= STEP_FRAMES {
                self.acc = 0;
                self.dir = self.next_dir;
                let head = self.snake[0];
                let nh = (head.0 + self.dir.0, head.1 + self.dir.1);
                if nh.0 < 0 || nh.0 >= GW || nh.1 < 0 || nh.1 >= GH {
                    self.game_over = true;
                    trace("Game Over");
                } else {
                    let eat = nh == self.food;
                    let mut hit = false;
                    for (i, &seg) in self.snake.iter().enumerate() {
                        if seg == nh {
                            let tail = i == self.snake.len() - 1;
                            if tail && !eat {
                                continue;
                            }
                            hit = true;
                            break;
                        }
                    }
                    if hit {
                        self.game_over = true;
                        trace("Game Over");
                    } else {
                        self.snake.insert(0, nh);
                        if eat {
                            self.food = spawn_food(&self.snake, self.frame);
                        } else {
                            self.snake.pop();
                        }
                    }
                }
            }
        }

        unsafe {
            *DRAW_COLORS = 0x0001;
        }
        self.fb.rect([0, 0], [160, 160]);

        unsafe {
            *DRAW_COLORS = 0x0020;
        }
        for (i, &(x, y)) in self.snake.iter().enumerate() {
            let px = x * CELL;
            let py = y * CELL;
            if i == 0 {
                unsafe {
                    *DRAW_COLORS = 0x0030;
                }
            } else {
                unsafe {
                    *DRAW_COLORS = 0x0020;
                }
            }
            self.fb.rect([px, py], [7, 7]);
        }
        unsafe {
            *DRAW_COLORS = 0x0040;
        }
        self.fb
            .rect([self.food.0 * CELL, self.food.1 * CELL], [7, 7]);
    }
}

main! { Game }
