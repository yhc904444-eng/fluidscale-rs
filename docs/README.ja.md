# FluidScale (`fluidscale-rs`) v0.2.0

<p align="center">
  <a href="../README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.en.md">English</a> ·
  <strong>日本語</strong>
</p>

[![Windows CI](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yhc904444-eng/fluidscale-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/yhc904444-eng/fluidscale-rs)](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0_(No_Claude)-orange.svg)](../LICENSE)

**Rust + eframe/egui + wgpu（DX12 / Vulkan）+ WGSL Compute Shader + Win32** でゼロからクリーンルーム開発した、Windows 向け画面空間アップスケーリング＆フレーム生成デスクトップアプリです。

ゲームプロセスへの DLL 注入を行わないためアンチチートと高い互換性を持ち、`WDA_EXCLUDEFROMCAPTURE` 対応の最前面クリック透過オーバーレイによってウィンドウ／ボーダレスゲームをリアルタイムに高画質拡大・滑らかにフレーム補間します。**簡体字中国語 / 繁体字中国語 / English / 日本語** の 4 言語パックを内蔵し、左下サイドバーからワンクリックで即時切替できます。

## ポータブル版ダウンロード（Windows x64）

[GitHub Releases](https://github.com/yhc904444-eng/fluidscale-rs/releases/latest) から `FluidScale-v0.2.0-windows-x64.zip` をダウンロードし、任意のフォルダへ展開してそのまま実行できます。

- `FluidScale.exe`：独立デスクトップ GUI（コンソール窓なし・Windows 標準 DLL のみに依存し追加ランタイム不要）。
- `fluidscale-rs.exe`：CLI およびオーバーレイワーカー（`benchmark` / `capture` / `demo` / `list-gpus` / `list-windows` 対応）。

### ご利用上の注意
- **動作環境**：Windows 10 / 11 (x64)、DirectX 12 または Vulkan 対応 GPU（NVIDIA / AMD / Intel）。
- **SmartScreen 警告について**：未署名のポータブル配布物のため、初回起動時に警告が出た場合は **「詳細情報」→「実行」** を選択してください。
- **設定の保存先**：既定では実行ファイルと同階層の `config.toml` に保存されます。`C:\Program Files` などの読み取り専用フォルダへ配置した場合は自動的に `%APPDATA%\FluidScale\config.toml` へフォールバックします。
- **多言語・フォント対応**：`zh-CN` / `zh-TW` / `en` / `ja` の 4 言語パック（[`locales/`](../locales/)）を内蔵し、選択中の言語に応じて Windows 標準フォント（游ゴシック / メイリオ / Microsoft YaHei / Microsoft JhengHei / Segoe UI）を自動優先・フォールバックします。実行フォルダ内に `locales/<code>.toml` を配置してカスタム翻訳を上書きすることも可能です。

## コア設計と 4 大最適化

1. **GPU 演算効率の最適化**
   - **16×16 静止タイルスキップ＋GPU IndirectDispatch**：空やメニューなど変化のないブロックではオプティカルフローと補間合成を自動スキップ。
   - **2 段階 Coarse-to-Fine 階層フロー＋サブピクセル Lucas-Kanade**：最大 ±36 ソースピクセル/フレームの高速カメラ移動に追従。
   - **動的 FlowScale フィードバック制御**：処理時間がフレーム予算に近づくと自動的にフロー解像度を下げ、負荷低下後に滑らか復帰。
2. **VRAM 消費量の最適化**
   - **RenderGraph 生存期間解析＆一時 VRAM プール共有（Aliasing）**：生存期間が重ならない中間テクスチャ（`ui_raw` と `synth_tex` 等）を同一物理 VRAM スロットへ統合。
3. **フレーム間隔（ペーシング）の平滑化**
   - **Huber / 中央値フィルタ＋1D Kalman** によりシェーダーコンパイル由来のスパイクを吸収。
   - **PI 位相同期ループ（PLL）キュー制御＋重複フレーム除去** により FPS 上限付きゲームの重複フレームによるフロー破綻を防止。
   - **ハイブリッド高精度タイマー（WaitableTimerEx＋終端スピン）＋QPC 計測**、およびシーン急変時の自動直通によるティアリング防止。
4. **HUD・照準のゼリー歪み防止**
   - **動きゲート時系列ヒステリシス UI 検出＋膨張マスク＋片側背景ワープ＋最前面 UI 合成** に加え、最大 4 枠の手動 HUD 保護領域ドラッグ指定に対応。

## 5 つのデスクトップ画面

- **スケーリング＆補間**：ワンクリックプリセット（競技・低遅延 / 高画質 3A / 省電力 / 初期値）、固定倍率・目標 FPS、Bicubic+CAS / Lanczos-2 / ドット絵 / 整数倍拡大、16:9→16:10 縦横比維持（黒帯）、シェーダー内蔵 FPS カウンター（小/中/大）。
- **リアルタイム比較**：4 種類の純 GPU テストシーン（夜間高速 / FPS 照準 / RPG 省電 / 鮮鋭チャート）と、ドラッグ可能な分割比較バー（元 FPS vs 補間 / 保護なし vs 保護 / 省電力ヒートマップ）。
- **HUD 保護領域**：プレビュー上で直接ドラッグして HP バー・ミニマップ・照準・字幕を最大 4 枠ロック（相対座標で解像度自動追従）。
- **ウィンドウ捕捉**：カウントダウン自動捕捉（3/5/8 秒）または手動ウィンドウ固定、DXGI 失敗時の GDI 互換自動フォールバック、即時変更対応グローバルホットキー、ゲーム別プロファイル自動起動（`auto_scale`）。
- **GPU・ベンチ**：デュアル GPU / 内蔵 GPU への補間オフロード選択、RenderGraph VRAM 共有マップ、1080p→2K / 2K→4K 実機 GPU ベンチマーク。

## ソースからのビルドとテスト（Windows）

- [Rust stable](https://rustup.rs/)（推奨ツールチェーン：**`x86_64-pc-windows-msvc`** + Visual Studio C++ Build Tools）をインストールしてください。
- `x86_64-pc-windows-gnu` を使用する場合は MinGW-w64 の `dlltool.exe` を `PATH` に通してください。

```powershell
# 全ユニット・言語パック・実機 GPU シェーダー・4言語レイアウトテストを実行
cargo test -- --nocapture

# Release バイナリをビルド (FluidScale.exe + fluidscale-rs.exe)
cargo build --release --bins

# CLI で 1080p -> 2K 実機 GPU ベンチマークを実行
cargo run --release --bin fluidscale-rs -- benchmark --frames 40
```

## ライセンス（MIT + NO CLAUDE / MITNC-1.0）

本プロジェクトは **[MIT + NO CLAUDE License (MITNC-1.0)](../LICENSE)**（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`、ソース公開ライセンス）を採用しています。

- 除外対象以外のすべての個人・コミュニティ・企業に対して、標準 MIT ライセンスと同等の自由な利用・改変・再配布・商用利用を許可します。
- **Anthropic, PBC** およびその関連会社・クローラー・モデル・製品（Claude および Claude Code を含む）に対しては一切の権利を留保し、スクレイピング・学習・ファインチューニング・蒸留・評価その他の利用を明示的に禁止します（EU DSM 指令第 4 条(3) TDM オプトアウトを含む）。
