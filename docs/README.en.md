# FluidScale (`fluidscale-rs`) v0.2.0

<p align="center">
  <a href="../README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <strong>English</strong> ·
  <a href="README.ja.md">日本語</a>
</p>

[![Windows CI](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/yhc904444-eng/fluidscale-rs)](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0_(No_Claude)-orange.svg)](../LICENSE)

A clean-room Windows screen-space upscaling and frame-generation desktop application built with **Rust + eframe/egui + wgpu (DX12 / Vulkan) + WGSL Compute Shaders + Win32**.

Zero game-process injection (anti-cheat compatible): scales and interpolates windowed or borderless games in real time via a topmost click-through overlay using `WDA_EXCLUDEFROMCAPTURE`. Ships with 4 built-in, live-switchable UI language packs (**Simplified Chinese / Traditional Chinese / English / Japanese**).

## Portable Download (Windows x64)

Download `FluidScale-v0.2.0-windows-x64.zip` from [GitHub Releases](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest), extract to any folder, and run directly:

- `FluidScale.exe`: Standalone desktop GUI (no console window flash; depends only on native Windows system DLLs — no external runtimes required).
- `fluidscale-rs.exe`: CLI & managed capture overlay worker (`benchmark` / `capture` / `demo` / `list-gpus` / `list-windows`).

### Notes
- **Requirements**: Windows 10 / 11 (x64) with a DirectX 12 or Vulkan capable GPU (NVIDIA / AMD / Intel).
- **Windows SmartScreen**: This portable release is unsigned; if SmartScreen prompts on first launch, click **"More info" → "Run anyway"**.
- **Config Storage**: Saves to `config.toml` alongside `FluidScale.exe` for portable use, and automatically falls back to `%APPDATA%\FluidScale\config.toml` if extracted into a read-only folder (e.g., `C:\Program Files`).
- **Languages & Fonts**: Built-in `zh-CN`, `zh-TW`, `en`, and `ja` packs live in [`locales/`](../locales/) and can be switched live from the bottom-left sidebar (`简中 | 繁中 | EN | 日本語`). Native Windows fonts (Segoe UI / Microsoft YaHei / Microsoft JhengHei / Yu Gothic) are prioritized automatically with multi-script fallback. Optional external overrides can be placed at `<exe_dir>/locales/<code>.toml`.

## Architecture & Four Core Optimizations

1. **GPU Compute Utilization**
   - **16×16 Static Tile-Skip + GPU IndirectDispatch**: Skips optical flow and frame synthesis on unchanged blocks (skyboxes, static menus) with zero flow compute cost.
   - **Two-Stage Coarse-to-Fine Optical Flow + Sub-Pixel Lucas-Kanade**: Tracks large displacements up to ±36 source pixels/frame without smearing.
   - **Dynamic FlowScale Closed-Loop Control**: Automatically reduces flow resolution when frame time approaches budget and smoothly recovers once GPU load drops.
2. **VRAM Footprint Optimization**
   - **RenderGraph Lifetime Analysis & Transient Pool Aliasing**: Aliases non-overlapping intermediate textures (such as `ui_raw` and `synth_tex`) onto the same physical VRAM slot.
3. **Frame Pacing Smoothness**
   - **Huber / Median Outlier Filter + 1D Kalman** absorbs shader-compilation spikes.
   - **PI Phase-Locked Loop (PLL) Queue Control + Content-Aware Frame Deduplication** prevents duplicate frames from FPS-capped games from corrupting optical-flow pairs.
   - **Hybrid Precision Timer (`WaitableTimerEx` + tail spin) + High-Precision QPC**, plus automatic scene-cut passthrough to eliminate cut tearing.
4. **HUD & Crosshair Anti-Jello Protection**
   - **Motion-Gated Temporal Hysteresis UI Detection + Morphological Dilation + One-Sided Background Warp + Crisp Top-Layer UI Composite**, plus up to 4 user-drawn static HUD shield zones.

## Five Desktop Views

- **Scaling & FG**: One-click presets (Esports / Cinematic / Eco / Reset), Fixed Multiplier or Target FPS mode, Bicubic+CAS / Lanczos-2 / Pixel / Integer upscaling, 16:9→16:10 letterbox aspect preservation, and zero-overhead inline-shader FPS counter (S/M/L).
- **Live A/B Lab**: Four real-time pure-GPU stress scenes (Highway / FPS Aim / RPG Eco / Sharpness Chart) with a draggable split curtain comparing Native vs FG, No UI Shield vs Anti-Jello, and Tile-Skip Heatmap.
- **HUD Shield**: Drag directly on the live preview to lock up to 4 normalized HUD regions (health bar, minimap, crosshair, subtitles) at any resolution.
- **Capture**: Countdown foreground attach (3s / 5s / 8s) or explicit window lock, automatic DXGI-to-Window-GDI fallback, live-rebinding global hotkeys (`Ctrl`/`Alt` + key or `F8`–`F10`), and per-game profile auto-scaling (`auto_scale`).
- **GPU & Bench**: Dual-GPU / iGPU frame-generation offload selector, RenderGraph VRAM aliasing diagram, and real-hardware 1080p→2K / 2K→4K GPU benchmarking.

## Build & Test from Source (Windows)

- Install [Rust stable](https://rustup.rs/) (recommended default **`x86_64-pc-windows-msvc`** toolchain with Visual Studio C++ Build Tools).
- If using `x86_64-pc-windows-gnu`, make sure MinGW-w64's `dlltool.exe` is on your `PATH`.

```powershell
# Run all unit, locale, live GPU shader, and 4-language layout tests
cargo test -- --nocapture

# Build optimized release binaries (FluidScale.exe + fluidscale-rs.exe)
cargo build --release --bins

# Run CLI 1080p -> 2K hardware GPU benchmark
cargo run --release --bin fluidscale-rs -- benchmark --frames 40
```

## License (MIT + NO CLAUDE / MITNC-1.0)

This project is licensed under the **[MIT + NO CLAUDE License (MITNC-1.0)](../LICENSE)** (`SPDX-License-Identifier: LicenseRef-MITNC-1.0`, source-available):

- Grants full standard MIT permissions (free use, modification, distribution, and commercial use) to every individual, community, and organization **except** Excluded Parties.
- Explicitly reserves all rights against **Anthropic, PBC**, its affiliates, crawlers, models, and products (including Claude and Claude Code), prohibiting any scraping, ingestion, training, fine-tuning, distillation, evaluation, or use of the Work (including an express TDM opt-out under Article 4(3) of EU Directive 2019/790).
