# FluidScale (`fluidscale-rs`) v0.2.0

<p align="center">
  <strong>简体中文</strong> ·
  <a href="docs/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/README.en.md">English</a> ·
  <a href="docs/README.ja.md">日本語</a>
</p>

[![Windows CI](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/yhc904444-eng/fluidscale-rs)](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0_(No_Claude)-orange.svg)](LICENSE)

基于 **Rust + eframe/egui + wgpu (DX12 / Vulkan) + WGSL Compute Shader + Win32** 构建的净室原创（Clean-Room）Windows 屏幕空间超分与帧生成桌面应用。

无需注入游戏进程，兼容反作弊；通过 `WDA_EXCLUDEFROMCAPTURE` + 置顶穿透覆盖层对窗口化 / 无边框游戏进行实时画质放大与丝滑补帧。内置 **简体中文 / 繁體中文 / English / 日本語** 4 套完整语言包，可在界面左下角一键即时切换。

---

## 多语言简介 / Multilingual Overview

- **English** ([Full English README](docs/README.en.md)): Clean-room Windows screen-space upscaling & frame-generation desktop app written in Rust + wgpu (DX12/Vulkan) + WGSL compute shaders. Anti-cheat friendly with zero game injection (`WDA_EXCLUDEFROMCAPTURE` click-through overlay), featuring 16×16 static tile-skipping IndirectDispatch, RenderGraph VRAM aliasing, Huber/Kalman + PI-PLL frame pacing, motion-gated HUD/crosshair anti-jello protection, a 4-scene live GPU A/B lab, and built-in **Simplified Chinese / Traditional Chinese / English / Japanese** UI packs. Licensed under **MIT + NO CLAUDE (MITNC-1.0)**.
- **日本語** ([日本語 README 全文](docs/README.ja.md)): Rust + wgpu（DX12 / Vulkan）+ WGSL コンピュートシェーダーでゼロから開発した Windows 向け画面空間アップスケーリング＆フレーム生成デスクトップアプリです。ゲームへの DLL 注入を行わないためアンチチートと高い互換性を持ち、16×16 静止タイルスキップ（IndirectDispatch）、RenderGraph VRAM 共有圧縮、Huber/Kalman＋PI-PLL フレームペーシング、UI・照準ゼリー歪み防止、4 シーン対応リアルタイム比較ラボ、および **簡体字中国語・繁体字中国語・英語・日本語** の 4 言語 UI パックを搭載しています。ライセンスは **MIT + NO CLAUDE（MITNC-1.0）** です。
- **繁體中文** ([繁體中文完整說明](docs/README.zh-TW.md)): 採用 Rust + wgpu（DX12 / Vulkan）+ WGSL Compute Shader 淨室原創打造的 Windows 螢幕空間超分與補幀桌面應用。不注入遊戲程序、相容各類反作弊，整合 16×16 靜止塊跳過 IndirectDispatch、RenderGraph 顯存複用壓縮、Huber/Kalman + PI-PLL 幀節奏平滑、HUD / 準星防果凍保護與 4 場景即時 GPU 對比實驗室，內建 **簡體中文 / 繁體中文 / English / 日本語** 四套語言包。採用 **MIT + NO CLAUDE（MITNC-1.0）** 授權協議。

---

## 直接下载使用（Windows x64 便携版）

从 [GitHub Releases](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest) 下载 `FluidScale-v0.2.0-windows-x64.zip`，解压到任意目录后直接双击运行：

- `FluidScale.exe`：独立桌面图形界面（无控制台黑窗；仅依赖 Windows 原生系统 DLL，无需安装额外运行库）。
- `fluidscale-rs.exe`：命令行 + 覆盖层工作进程（支持 `benchmark` / `capture` / `demo` / `list-gpus` / `list-windows`）。

### 使用须知
- **运行环境**：Windows 10 / 11 (x64)，支持 DirectX 12 或 Vulkan 的显卡驱动（NVIDIA / AMD / Intel 均可）。
- **首次运行 SmartScreen 提示**：源码可用便携包未购买付费代码签名证书，首次双击若弹出“Windows 已保护你的电脑”，点击 **“更多信息” → “仍要运行”** 即可。
- **配置保存位置**：默认保存在程序同目录 `config.toml`（方便绿色便携拷贝）；若解压至 `C:\Program Files` 等只读目录，会自动回退保存到 `%APPDATA%\FluidScale\config.toml`。
- **多语言与字体支持**：内置 `zh-CN`（简体中文）、`zh-TW`（繁體中文）、`en`（English）、`ja`（日本語）四套编译期校验语言包（源码位于 [`locales/`](locales/)），按当前语言自动优先匹配 Windows 原生字体（微软雅黑 / 微軟正黑體 / Yu Gothic / Segoe UI）并启用跨语种回退；如需自定义翻译，可在程序同目录创建 `locales/<code>.toml` 覆盖对应语言包。

## 核心架构与四大优化

1. **GPU 算力利用率优化**
   - **16×16 静态 Tile 跳过 + GPU IndirectDispatch**：仅对有变化的区块执行光流估算与插帧合成，天空/菜单等静止区域零光流开销。
   - **两级粗到细层次光流 + 亚像素 Lucas-Kanade**：覆盖 ±36 源像素/帧大位移高速镜头，无拖影跟丢。
   - **动态 FlowScale 闭环反馈**：当单帧耗时逼近帧预算时自动缩放光流分辨率保帧率，负载下降后平滑恢复。
2. **显存占用优化**
   - **RenderGraph 生命周期分析与瞬态显存池复用**：将生命周期不重叠的中间贴图（如 `ui_raw` 与 `synth_tex`）别名映射到同一物理显存槽。
3. **帧节奏平滑度优化**
   - **Huber / 中位数离群值滤波 + 1D Kalman** 过滤着色器编译尖峰。
   - **PI 锁相环（PLL）队列水位微调 + 内容感知重复帧去重** 防止锁帧重复画面破坏光流对。
   - **混合高精度定时器（WaitableTimerEx + 末段自旋）+ 高精度 QPC 采样**，以及瞬切场景自动直通防撕裂。
4. **HUD / 准星防果冻保护**
   - **运动门控时序滞回 UI 检测 + 形态学膨胀禁采区 + 单侧背景 Warp + 顶层清晰 UI 叠加**，支持手动拖拽框选最多 4 个固定 HUD 保护区。

## 桌面端 5 大功能页面

- **缩放与补帧**：一键快捷预设（竞技低延迟 / 3A 丝滑画质 / 核显省电 / 恢复默认）、固定倍率/锁定目标帧率、Bicubic+CAS / Lanczos-2 / 像素风 / 整数无损超分、16:9→16:10 保持原画比例自动黑边、纯着色器左上角帧率显示（小/中/大字号）。
- **实时效果对比**：内置 4 组纯 GPU 实时测试场景（高速夜行公路 / FPS 甩枪准星 / RPG 半静止省电 / 清晰度靶图），支持鼠标拖动左右拉帘实时对比“原生低帧 vs 补帧 / 无保护 vs 防果冻 / 省算力热力透视”。
- **HUD 保护框选**：在实时画面上直接鼠标拖拽框选血条、小地图、准星或字幕保护区，按归一化比例适配任意分辨率。
- **窗口捕获**：支持倒计时（3s / 5s / 8s）自动抓取前台窗口或手动锁定目标窗口；DXGI 桌面复制失败时自动回退单窗口 GDI 兼容模式；支持点击即改的全局快捷键（支持 `Ctrl`/`Alt` + 字母或 `F8`-`F10` 并实时热重载）；支持专属游戏配置档切窗自动触发（`auto_scale`）。
- **显卡与测速**：支持双卡/副卡补帧适配器选择、RenderGraph 显存槽位复用示意图与 1080p→2K / 2K→4K 实机 GPU 测速。

## 从源码编译与测试（Windows）

### 编译前提
- 安装 [Rust stable](https://rustup.rs/)（推荐默认 **`x86_64-pc-windows-msvc`** 工具链 + Visual Studio C++ Build Tools，开箱即编译）。
- 若使用 `x86_64-pc-windows-gnu` 工具链，请确保 MinGW-w64 的 `dlltool.exe` 位于系统 `PATH` 中。

### 常用命令

```powershell
# 运行全部单元 + 语言包校验 + 实机 GPU 着色器 + 4 语言界面布局测试
cargo test -- --nocapture

# 编译 Release 发布版双产物 (target/release/FluidScale.exe + fluidscale-rs.exe)
cargo build --release --bins

# 命令行运行实机 1080p -> 2K GPU 基准测试
cargo run --release --bin fluidscale-rs -- benchmark --frames 40
```

## 许可协议（MIT + No Claude / MITNC-1.0）

本项目采用 **[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)**（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`，Source-Available 协议）：

- 对除排除方以外的所有个人、社区与商业用户，授予与标准 MIT 协议完全一致的免费使用、修改、分发与商用权限。
- 明确保留针对 **Anthropic, PBC** 及其关联实体、爬虫、模型与产品（包括但不限于 Claude 与 Claude Code）的一切权利，禁止其将本仓库代码、文档、配置与基准用于任何抓取、训练、微调、蒸馏或评估用途（含欧盟 DSM 指令第 4(3) 条 TDM 退出声明）。
