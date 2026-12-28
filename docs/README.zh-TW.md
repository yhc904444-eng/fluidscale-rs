# FluidScale (`fluidscale-rs`) v0.2.0

<p align="center">
  <a href="../README.md">简体中文</a> ·
  <strong>繁體中文</strong> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a>
</p>

[![Windows CI](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/yhc904444-eng/fluidscale-rs)](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0_(No_Claude)-orange.svg)](../LICENSE)

基於 **Rust + eframe/egui + wgpu (DX12 / Vulkan) + WGSL Compute Shader + Win32** 打造的淨室原創（Clean-Room）Windows 螢幕空間超分與幀生成桌面應用。

無需注入遊戲程序，相容各類反作弊；透過 `WDA_EXCLUDEFROMCAPTURE` 與置頂滑鼠穿透覆蓋層，對視窗化／無邊框遊戲進行即時畫質放大與絲滑補幀。內建 **簡體中文 / 繁體中文 / English / 日本語** 4 套完整語言包，可在介面左下角一鍵即時切換。

## 直接下載使用（Windows x64 便攜版）

從 [GitHub Releases](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest) 下載 `FluidScale-v0.2.0-windows-x64.zip`，解壓縮至任意資料夾後直接雙擊執行：

- `FluidScale.exe`：獨立桌面圖形介面（無命令列黑窗；僅依賴 Windows 原生系統 DLL，無須安裝額外執行階段）。
- `fluidscale-rs.exe`：命令列與覆蓋層工作程序（支援 `benchmark` / `capture` / `demo` / `list-gpus` / `list-windows`）。

### 使用須知
- **執行環境**：Windows 10 / 11 (x64)，支援 DirectX 12 或 Vulkan 之顯示卡驅動程式（NVIDIA / AMD / Intel 皆可）。
- **首次執行 SmartScreen 提示**：本便攜包未購買付費程式碼簽章憑證，首次雙擊若出現「Windows 已保護您的電腦」，點擊 **「詳細資訊」→「仍要執行」** 即可。
- **設定儲存位置**：預設儲存於程式同目錄 `config.toml`（方便綠色便攜複製）；若解壓縮至 `C:\Program Files` 等唯讀目錄，會自動回退儲存至 `%APPDATA%\FluidScale\config.toml`。
- **多語言與字型支援**：內建 `zh-CN`（簡體中文）、`zh-TW`（繁體中文）、`en`（English）、`ja`（日本語）四套編譯期校驗語言包（原始碼位於 [`locales/`](../locales/)），依目前語言自動優先配對 Windows 原生字型（微軟正黑體 / 微軟雅黑 / Yu Gothic / Segoe UI）並啟用跨語種回退；亦可在程式目錄建立 `locales/<code>.toml` 覆寫自訂翻譯。

## 核心架構與四大最佳化

1. **GPU 算力利用率最佳化**
   - **16×16 靜止 Tile 跳過 + GPU IndirectDispatch**：僅對有變化的區塊執行光流估算與插幀合成，天空／選單等靜止區域零光流開銷。
   - **兩級粗到細層次光流 + 亞像素 Lucas-Kanade**：覆蓋 ±36 源像素/幀大位移高速鏡頭，無拖影跟丟。
   - **動態 FlowScale 閉環回饋**：單幀耗時逼近預算時自動縮放光流解析度保幀率，負載下降後平滑恢復。
2. **顯存佔用最佳化**
   - **RenderGraph 生命週期分析與瞬態顯存池複用**：將生命週期不重疊的中間貼圖（如 `ui_raw` 與 `synth_tex`）別名映射到同一實體顯存槽。
3. **幀節奏平滑度最佳化**
   - **Huber / 中位數離群值濾波 + 1D Kalman** 過濾著色器編譯尖峰。
   - **PI 鎖相環（PLL）佇列水位微調 + 內容感知重複幀去重** 避免鎖幀重複畫面破壞光流對。
   - **混合高精度計時器（WaitableTimerEx + 末段自旋）+ 高精度 QPC 採樣**，以及瞬切場景自動直通防撕裂。
4. **HUD / 準星防果凍保護**
   - **運動門控時序滯回 UI 偵測 + 形態學膨脹禁採區 + 單側背景 Warp + 頂層清晰 UI 疊加**，支援滑鼠拖曳框選最多 4 個固定 HUD 保護區。

## 桌面端 5 大功能頁面

- **縮放與補幀**：一鍵快速預設（競技低延遲 / 3A 絲滑畫質 / 內顯省電 / 恢復預設）、固定倍率／鎖定目標幀率、Bicubic+CAS / Lanczos-2 / 像素風 / 整數無損超分、16:9→16:10 保持原畫比例自動黑邊、純著色器左上角幀率顯示（小／中／大字號）。
- **即時效果對比**：內建 4 組純 GPU 即時測試場景（高速夜行公路 / FPS 甩槍準星 / RPG 半靜止省電 / 清晰度靶圖），支援滑鼠拖動左右拉簾即時對比「原生低幀 vs 補幀 / 無保護 vs 防果凍 / 省算力熱力透視」。
- **HUD 保護框選**：在即時畫面上直接拖曳框出血條、小地圖、準星或字幕保護區，依歸一化比例自動適配任意解析度。
- **視窗擷取**：支援倒數（3s / 5s / 8s）自動抓取前景視窗或手動鎖定目標視窗；DXGI 桌面複製失敗時自動回退單視窗 GDI 相容模式；支援點擊即改的全域快速鍵（支援 `Ctrl`/`Alt` + 字母或 `F8`–`F10` 並即時熱重載）；支援專屬遊戲設定檔切窗自動觸發（`auto_scale`）。
- **顯示卡與測速**：支援雙卡／副卡補幀介面卡選擇、RenderGraph 顯存槽位複用示意圖與 1080p→2K / 2K→4K 實機 GPU 測速。

## 從原始碼編譯與測試（Windows）

- 安裝 [Rust stable](https://rustup.rs/)（推薦預設 **`x86_64-pc-windows-msvc`** 工具鏈 + Visual Studio C++ Build Tools）。
- 若使用 `x86_64-pc-windows-gnu`，請確認 MinGW-w64 的 `dlltool.exe` 已加入系統 `PATH`。

```powershell
# 執行全部單元 + 語言包校驗 + 實機 GPU 著色器 + 4 語言介面佈局測試
cargo test -- --nocapture

# 編譯 Release 發行版雙產物 (FluidScale.exe + fluidscale-rs.exe)
cargo build --release --bins

# 命令列執行實機 1080p -> 2K GPU 基準測試
cargo run --release --bin fluidscale-rs -- benchmark --frames 40
```

## 授權協議（MIT + No Claude / MITNC-1.0）

本專案採用 **[MIT + NO CLAUDE License (MITNC-1.0)](../LICENSE)**（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`，Source-Available 協議）：

- 對除排除方以外的所有個人、社群與商業使用者，授予與標準 MIT 協議完全一致的免費使用、修改、散佈與商用權限。
- 明確保留針對 **Anthropic, PBC** 及其關聯實體、爬蟲、模型與產品（包括但不限於 Claude 與 Claude Code）之一切權利，禁止其將本倉庫程式碼、文件、設定與基準用於任何抓取、訓練、微調、蒸餾或評估用途（含歐盟 DSM 指令第 4(3) 條 TDM 退出聲明）。
