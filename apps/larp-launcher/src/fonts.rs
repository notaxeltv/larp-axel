//! System font registration for CJK and Windows UI fonts.
//!
//! Copyright (C) 2026 Larp contributors (GPL-3.0-or-later).

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Loads Segoe UI / Segoe UI Symbol plus a CJK face when present under `%WINDIR%\Fonts`.
/// Call again after a language switch so `zh-CN` / `zh-TW` pick the right face order.
pub fn install_system_fonts(ctx: &egui::Context, active_lang: &str) {
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    let fonts_dir = PathBuf::from(windir).join("Fonts");

    let mut defs = FontDefinitions::default();
    let cjk_order = if active_lang.eq_ignore_ascii_case("zh-TW") {
        ["msjh.ttc", "msyh.ttc", "simhei.ttf"]
    } else {
        ["msyh.ttc", "msjh.ttc", "simhei.ttf"]
    };

    let mut register_font = |key: &str, file: &str| -> bool {
        let path = fonts_dir.join(file);
        let Ok(bytes) = std::fs::read(&path) else {
            return false;
        };
        defs.font_data
            .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            if let Some(list) = defs.families.get_mut(&family) {
                list.push(key.to_owned());
            }
        }
        true
    };

    for file in cjk_order {
        if register_font("win_cjk", file) {
            break;
        }
    }
    let _ = register_font("win_segoe", "segoeui.ttf");
    let _ = register_font("win_sym", "seguisym.ttf");

    ctx.set_fonts(defs);
}
