# WASM-4 贪吃蛇 Demo（Rust）

## 简介

目标为 **`wasm32-unknown-unknown`**，使用 **[wasm4](https://crates.io/crates/wasm4)** crate 的 `Runtime` + **`main!`** 宏；画面 **160×160**、逻辑网格 **20×20**、每格 **8** 像素。调色板为 WASM-4 默认四色。

## 依赖

- **Rust**（推荐通过 [rustup](https://rustup.rs/) 安装）
- **wasm32 目标**：`rustup target add wasm32-unknown-unknown`
- **[WASM-4 工具链](https://wasm4.org/docs/getting-started/setup)**：`w4` CLI（`npm install -g wasm4` 或按官网安装）

## 本机如何运行

在本目录执行：

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
w4 run target/wasm32-unknown-unknown/release/wasm4_snake_demo.wasm
```

若 `w4` 将产物命名不同，以 `target/wasm32-unknown-unknown/release/*.wasm` 为准。

## 操作（与 WASM-4 运行时一致）

- **方向键**：虚拟手柄十字键（对应 `BUTTON_UP` / `DOWN` / `LEFT` / `RIGHT`）
- **X（手柄 1 键）**：Game Over 后重新开始（`BUTTON_1`）

## 概念说明

`#![no_std]` + `alloc::Vec`；每帧读 `GAMEPAD1` 边沿；`DRAW_COLORS` 设索引后调用 `Framebuffer::rect`。与在 PC 上开窗口不同，这是「掌机规格」的 WASM 卡带，用 `w4 run` 在桌面或浏览器里跑。
