//! Multi-language i18n pack loader for FluidScale.
//!
//! Ships 4 built-in, strictly typed language packs compiled directly into the binary
//! (`locales/zh-CN.toml`, `locales/zh-TW.toml`, `locales/en.toml`, `locales/ja.toml`),
//! while also supporting optional external overrides in `<exe_dir>/locales/<code>.toml`.

use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;
use tracing::warn;

const LOCALE_ZH_CN: &str = include_str!("../locales/zh-CN.toml");
const LOCALE_ZH_TW: &str = include_str!("../locales/zh-TW.toml");
const LOCALE_EN: &str = include_str!("../locales/en.toml");
const LOCALE_JA: &str = include_str!("../locales/ja.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    ZhCn,
    ZhTw,
    En,
    Ja,
}

impl Language {
    pub const ALL: [Language; 4] = [Language::ZhCn, Language::ZhTw, Language::En, Language::Ja];

    pub fn code(self) -> &'static str {
        match self {
            Language::ZhCn => "zh-CN",
            Language::ZhTw => "zh-TW",
            Language::En => "en",
            Language::Ja => "ja",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::ZhCn => "简体中文",
            Language::ZhTw => "繁體中文",
            Language::En => "English",
            Language::Ja => "日本語",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Language::ZhCn => "简中",
            Language::ZhTw => "繁中",
            Language::En => "EN",
            Language::Ja => "日本語",
        }
    }

    pub fn from_code(raw: &str) -> Self {
        let norm = raw.trim().to_ascii_lowercase().replace('_', "-");
        match norm.as_str() {
            "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" | "tw" | "hant" => Language::ZhTw,
            "en" | "en-us" | "en-gb" | "english" => Language::En,
            "ja" | "ja-jp" | "jp" | "japanese" => Language::Ja,
            _ => Language::ZhCn,
        }
    }

    /// Return the static parsed language pack (with optional `<exe_dir>/locales/<code>.toml` override).
    pub fn strings(self) -> &'static LocaleStrings {
        static ZH_CN: OnceLock<LocaleStrings> = OnceLock::new();
        static ZH_TW: OnceLock<LocaleStrings> = OnceLock::new();
        static EN: OnceLock<LocaleStrings> = OnceLock::new();
        static JA: OnceLock<LocaleStrings> = OnceLock::new();

        match self {
            Language::ZhCn => ZH_CN.get_or_init(|| load_pack(self, LOCALE_ZH_CN)),
            Language::ZhTw => ZH_TW.get_or_init(|| load_pack(self, LOCALE_ZH_TW)),
            Language::En => EN.get_or_init(|| load_pack(self, LOCALE_EN)),
            Language::Ja => JA.get_or_init(|| load_pack(self, LOCALE_JA)),
        }
    }
}

fn load_pack(lang: Language, embedded: &str) -> LocaleStrings {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let override_path = dir.join("locales").join(format!("{}.toml", lang.code()));
            if let Some(loaded) = try_load_file(&override_path) {
                return loaded;
            }
        }
    }
    toml::from_str(embedded).expect("embedded locale TOML must match LocaleStrings schema")
}

fn try_load_file(path: &Path) -> Option<LocaleStrings> {
    if !path.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    match toml::from_str::<LocaleStrings>(&text) {
        Ok(parsed) => Some(parsed),
        Err(e) => {
            warn!(path = %path.display(), error = %e, "Ignoring invalid external locale override");
            None
        }
    }
}

/// Strictly typed UI string bundle — every language pack must populate every field.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleStrings {
    pub nav_scaling: String,
    pub nav_live_lab: String,
    pub nav_hud_editor: String,
    pub nav_capture: String,
    pub nav_diagnostics: String,

    pub default_profile: String,
    pub no_dgpu_detected: String,
    pub live_lab_init_failed: String,
    pub no_gpu_context: String,
    pub unsaved_marker: String,

    pub status_idle: String,
    pub status_countdown: String,
    pub status_running: String,
    pub btn_start_scaling: String,
    pub btn_cancel_countdown: String,
    pub btn_stop_scaling: String,
    pub btn_save: String,

    pub toast_saved: String,
    pub toast_save_failed: String,
    pub toast_stopped: String,
    pub toast_started_window: String,
    pub toast_hotkey_started: String,
    pub toast_countdown_started: String,
    pub toast_hotkey_updated: String,
    pub toast_hotkey_conflict: String,
    pub toast_auto_scale_attached: String,
    pub toast_auto_scale_failed: String,
    pub toast_bench_started: String,
    pub toast_bench_done: String,
    pub toast_bench_failed: String,
    pub toast_preset_applied: String,
    pub toast_reset_done: String,
    pub toast_lang_changed: String,

    pub overlay_fg_is_self: String,
    pub overlay_no_fg: String,
    pub overlay_spawn_failed: String,
    pub overlay_target_closed: String,
    pub overlay_crashed: String,
    pub overlay_attached: String,

    pub sidebar_profiles: String,
    pub sidebar_new_profile: String,
    pub sidebar_profile_name: String,
    pub sidebar_profile_pattern: String,
    pub btn_confirm: String,
    pub btn_cancel: String,
    pub tag_auto: String,
    pub sidebar_language: String,

    pub sc_presets_label: String,
    pub sc_preset_esports: String,
    pub sc_preset_esports_desc: String,
    pub sc_preset_cinematic: String,
    pub sc_preset_cinematic_desc: String,
    pub sc_preset_eco: String,
    pub sc_preset_eco_desc: String,
    pub sc_preset_reset: String,
    pub sc_pipeline_label: String,
    pub sc_tag_fg: String,
    pub sc_tag_upscale: String,
    pub sc_tag_aspect: String,
    pub sc_tag_ui: String,
    pub sc_tag_skip: String,

    pub val_off: String,
    pub val_on: String,
    pub val_enabled: String,
    pub val_fixed_mult: String,
    pub val_target_fps: String,
    pub val_no_scale: String,
    pub val_sharp_lanczos: String,
    pub val_sharp_bicubic: String,
    pub val_aspect_keep: String,
    pub val_aspect_stretch: String,

    pub sc_fg_title: String,
    pub sc_fg_desc: String,
    pub sc_fg_mode: String,
    pub sc_fg_mode_off: String,
    pub sc_fg_mode_fixed: String,
    pub sc_fg_mode_adaptive: String,
    pub sc_fg_mult_label: String,
    pub sc_fg_mult_2: String,
    pub sc_fg_mult_3: String,
    pub sc_fg_mult_4: String,
    pub sc_fg_target_label: String,
    pub sc_fg_target_desc: String,
    pub sc_cut_label: String,
    pub sc_cut_desc: String,
    pub sc_cut_sensitive: String,
    pub sc_cut_standard: String,
    pub sc_cut_relaxed: String,

    pub sc_up_title: String,
    pub sc_up_desc: String,
    pub sc_up_algo: String,
    pub sc_up_off: String,
    pub sc_up_bicubic: String,
    pub sc_up_lanczos: String,
    pub sc_up_pixel: String,
    pub sc_up_nearest: String,
    pub sc_sharp_label: String,
    pub sc_sharp_desc: String,
    pub sc_aspect_label: String,
    pub sc_aspect_preserve: String,
    pub sc_aspect_stretch: String,
    pub sc_osd_label: String,
    pub sc_osd_desc: String,
    pub sc_osd_size: String,
    pub size_small: String,
    pub size_medium: String,
    pub size_large: String,

    pub sc_ui_title: String,
    pub sc_ui_desc: String,
    pub sc_ui_toggle: String,
    pub sc_ui_toggle_desc: String,
    pub sc_ui_strength: String,
    pub sc_ui_light: String,
    pub sc_ui_std: String,
    pub sc_ui_strong: String,

    pub sc_opt_title: String,
    pub sc_opt_desc: String,
    pub sc_opt_tile: String,
    pub sc_opt_tile_desc: String,
    pub sc_opt_flow: String,
    pub sc_opt_flow_desc: String,
    pub sc_opt_flow_eco: String,
    pub sc_opt_flow_bal: String,
    pub sc_opt_flow_high: String,
    pub sc_opt_vram: String,
    pub sc_opt_vram_desc: String,
    pub sc_opt_pacing: String,
    pub sc_opt_pacing_desc: String,

    pub sc_adv_header: String,
    pub sc_adv_backend: String,
    pub sc_adv_auto: String,
    pub sc_adv_dyn_flow: String,
    pub sc_adv_dyn_flow_desc: String,
    pub sc_adv_etw: String,
    pub sc_adv_etw_desc: String,
    pub sc_adv_queue: String,
    pub sc_adv_queue_desc: String,
    pub unit_frames: String,
    pub sc_adv_tile_thr: String,
    pub sc_adv_tile_thr_desc: String,

    pub lab_unavailable: String,
    pub lab_scene_label: String,
    pub lab_scene_0: String,
    pub lab_scene_1: String,
    pub lab_scene_2: String,
    pub lab_scene_3: String,
    pub lab_compare_label: String,
    pub lab_cmp_fg: String,
    pub lab_cmp_ui: String,
    pub lab_cmp_heat: String,
    pub lab_cmp_full: String,
    pub lab_input_fps: String,
    pub lab_motion_speed: String,
    pub spd_slow: String,
    pub spd_med: String,
    pub spd_fast: String,
    pub lab_btn_cut: String,
    pub lab_btn_resume: String,
    pub lab_btn_pause: String,
    pub lab_tag_status: String,
    pub lab_fg_is_off: String,
    pub lab_hint_0: String,
    pub lab_hint_1: String,
    pub lab_hint_2: String,
    pub lab_hint_3: String,
    pub lab_chip_native: String,
    pub lab_chip_fg: String,
    pub lab_chip_noui: String,
    pub lab_chip_ui: String,
    pub lab_chip_heat: String,
    pub lab_chip_normal: String,
    pub lab_telem_title: String,
    pub lab_telem_desc: String,
    pub stat_tile_skip: String,
    pub stat_tile_skip_sub: String,
    pub stat_fps_pair: String,
    pub stat_fps_pair_sub: String,
    pub stat_vram: String,
    pub stat_vram_saved: String,
    pub stat_gpu_ms: String,
    pub stat_gpu_sub: String,
    pub spark_skip_title: String,
    pub spark_ms_title: String,

    pub hud_title: String,
    pub hud_desc: String,
    pub hud_add_hp: String,
    pub hud_add_map: String,
    pub hud_add_aim: String,
    pub hud_add_sub: String,
    pub hud_clear: String,
    pub hud_tag_zones: String,
    pub hud_zone_n: String,
    pub hud_list_title: String,
    pub hud_list_desc: String,
    pub hud_list_empty: String,
    pub btn_remove: String,
    pub hud_pos_fmt: String,

    pub cap_title: String,
    pub cap_desc: String,
    pub cap_target_label: String,
    pub cap_target_fg: String,
    pub cap_target_explicit: String,
    pub cap_cd_label: String,
    pub unit_sec: String,
    pub cap_api_label: String,
    pub cap_api_dxgi: String,
    pub cap_api_gdi: String,
    pub cap_present_label: String,
    pub cap_present_mailbox: String,
    pub cap_present_fifo: String,
    pub cap_present_immediate: String,
    pub cap_hotkey_label: String,
    pub cap_hotkey_ok: String,
    pub cap_hotkey_busy: String,
    pub cap_hotkey_cur: String,
    pub cap_auto_title: String,
    pub cap_auto_desc: String,
    pub cap_auto_pattern: String,
    pub cap_auto_default_note: String,
    pub cap_auto_toggle: String,
    pub cap_auto_toggle_desc: String,
    pub cap_win_title: String,
    pub cap_win_desc: String,
    pub cap_win_refresh: String,
    pub cap_win_empty: String,

    pub diag_gpu_title: String,
    pub diag_gpu_desc: String,
    pub diag_gpu_auto: String,
    pub diag_vram_title: String,
    pub diag_vram_desc: String,
    pub diag_bench_title: String,
    pub diag_bench_desc: String,
    pub diag_bench_run: String,
    pub diag_bench_running: String,
    pub diag_bench_frames: String,
    pub diag_bench_skip_sub: String,
    pub diag_bench_vram_sub: String,
    pub diag_bench_ms: String,
    pub diag_bench_cap: String,
    pub diag_bench_cuts: String,
    pub diag_bench_cuts_val: String,
    pub diag_bench_cuts_sub: String,

    pub gantt_passes: [String; 9],
    pub gantt_slot_1: String,
    pub gantt_slot_2: String,
    pub gantt_slot_3: String,
    pub gantt_slot_4_shared: String,
    pub gantt_slot_4_indep: String,
    pub gantt_slot_5: String,
    pub gantt_slot_5_indep: String,
    pub gantt_slot_6: String,
    pub gantt_res_pyr_a: String,
    pub gantt_res_pyr_b: String,
    pub gantt_res_flow: String,
    pub gantt_res_ui: String,
    pub gantt_res_synth_shared: String,
    pub gantt_res_synth: String,
    pub gantt_res_out: String,
}

/// Simple `{key}` template substitution helper for localized messages.
pub fn fmt1(template: &str, k1: &str, v1: impl std::fmt::Display) -> String {
    template.replace(&format!("{{{k1}}}"), &v1.to_string())
}

pub fn fmt2(
    template: &str,
    k1: &str,
    v1: impl std::fmt::Display,
    k2: &str,
    v2: impl std::fmt::Display,
) -> String {
    template
        .replace(&format!("{{{k1}}}"), &v1.to_string())
        .replace(&format!("{{{k2}}}"), &v2.to_string())
}

pub fn fmt4(
    template: &str,
    k1: &str,
    v1: impl std::fmt::Display,
    k2: &str,
    v2: impl std::fmt::Display,
    k3: &str,
    v3: impl std::fmt::Display,
    k4: &str,
    v4: impl std::fmt::Display,
) -> String {
    template
        .replace(&format!("{{{k1}}}"), &v1.to_string())
        .replace(&format!("{{{k2}}}"), &v2.to_string())
        .replace(&format!("{{{k3}}}"), &v3.to_string())
        .replace(&format!("{{{k4}}}"), &v4.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_embedded_locale_packs_parse_cleanly() {
        for lang in Language::ALL {
            let s = lang.strings();
            assert!(!s.nav_scaling.is_empty(), "{lang:?} nav_scaling empty");
            assert!(!s.btn_start_scaling.is_empty(), "{lang:?} btn_start_scaling empty");
            assert!(!s.sc_fg_title.is_empty(), "{lang:?} sc_fg_title empty");
            assert!(!s.diag_bench_run.is_empty(), "{lang:?} diag_bench_run empty");
            assert_eq!(s.gantt_passes.len(), 9);
            assert!(s.gantt_passes.iter().all(|p| !p.trim().is_empty()));
        }
    }

    #[test]
    fn language_code_roundtrip_and_aliases() {
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), lang);
        }
        assert_eq!(Language::from_code("en-US"), Language::En);
        assert_eq!(Language::from_code("ja_JP"), Language::Ja);
        assert_eq!(Language::from_code("zh_HK"), Language::ZhTw);
        assert_eq!(Language::from_code("zh-Hant"), Language::ZhTw);
        assert_eq!(Language::from_code("zh-Hans"), Language::ZhCn);
        assert_eq!(Language::from_code("unknown"), Language::ZhCn);
    }
}
