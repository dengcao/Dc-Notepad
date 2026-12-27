//! Dc-Notepad — a Rust text and source code editor inspired by Notepad++.
//!
//! Project: Dc-Notepad
//! Author:  邓振华（网名：邓草）
//! Website: http://d.5300.cn
//! GitHub:  https://github.com/dengcao/Dc-Notepad
//! Gitee:   https://gitee.com/dengzhenhua/Dc-Notepad
//!
//! Copyright (c) 邓振华（邓草）. Licensed under GPL-3.0-or-later.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod document;
mod editor;
mod encoding;
mod i18n;
mod icons;
mod markdown;
mod search;
mod syntax;
mod theme;

use eframe::egui;

const ICON_RGBA: &[u8] = include_bytes!("../assets/icons/app_icon_64.rgba");
const ICON_SIZE: u32 = 64;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Dc-Notepad")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 560.0])
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: ICON_RGBA.to_vec(),
                width: ICON_SIZE,
                height: ICON_SIZE,
            })),
        ..Default::default()
    };
    let files: Vec<std::path::PathBuf> = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    eframe::run_native(
        "Dc-Notepad",
        options,
        Box::new(move |cc| {
            let mut app = app::DcNotepad::new(cc);
            for p in files {
                app.open_path(p, None);
            }
            Ok(Box::new(app))
        }),
    )
}
