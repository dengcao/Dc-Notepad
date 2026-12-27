//! Dc-Notepad — vector toolbar, sidebar, and tree icons drawn with the egui painter.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::theme::ThemeSpec;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Shape,
    Stroke, Ui,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    SaveAll,
    Close,
    Cut,
    Copy,
    Paste,
    Undo,
    Redo,
    Find,
    Replace,
    FindInFiles,
    ZoomIn,
    ZoomOut,
    Wrap,
    Sidebar,
    Run,
    Record,
    Play,
    Settings,
    Folder,
    FolderOpen,
    File,
    Function,
}

pub fn paint_icon(
    painter: &egui::Painter,
    rect: Rect,
    icon: Icon,
    color: Color32,
    accent: Color32,
) {
    let s = (rect.width().min(rect.height()) / 16.0).max(0.6);
    let o = rect.center() - egui::vec2(8.0 * s, 8.0 * s);
    let pt = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    let bx = |x: f32, y: f32| Rect::from_min_size(pt(x, y), egui::vec2(0.0, 0.0));
    let _ = bx;
    let line = |points: Vec<Pos2>| Shape::line(points, Stroke::new(1.4_f32 * s, color));
    let cline = |points: Vec<Pos2>| Shape::closed_line(points, Stroke::new(1.4_f32 * s, color));
    let seg = |a: Pos2, b: Pos2, c: Color32| {
        Shape::line_segment([a, b], Stroke::new(1.4_f32 * s, c))
    };
    let st = Stroke::new(1.4_f32 * s, color);
    let boxi = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let r = Rect::from_min_max(pt(x0, y0), pt(x1, y1));
        Shape::rect_stroke(r, CornerRadius::same(1), st, egui::StrokeKind::Inside)
    };
    let bxf = |x0: f32, y0: f32, x1: f32, y1: f32, c: Color32| {
        let r = Rect::from_min_max(pt(x0, y0), pt(x1, y1));
        Shape::rect_filled(r, CornerRadius::same(1), c)
    };
    let mag = |cx: f32, cy: f32, r: f32| {
        vec![
            Shape::circle_stroke(pt(cx, cy), r * s, st),
            Shape::line_segment(
                [pt(cx + r * 0.72, cy + r * 0.72), pt(13.6, 13.6)],
                Stroke::new(1.8_f32 * s, color),
            ),
        ]
    };
    let folder_path = |open: bool| {
        let pts = if open {
            vec![
                pt(2.0, 12.8),
                pt(2.0, 4.0),
                pt(6.0, 4.0),
                pt(7.4, 5.6),
                pt(12.6, 5.6),
                pt(12.6, 8.2),
            ]
        } else {
            vec![
                pt(2.0, 12.8),
                pt(2.0, 4.0),
                pt(6.0, 4.0),
                pt(7.4, 5.6),
                pt(13.6, 5.6),
                pt(13.6, 12.8),
            ]
        };
        if open {
            vec![
                Shape::closed_line(
                    vec![
                        pt(2.0, 12.8),
                        pt(2.0, 4.0),
                        pt(6.0, 4.0),
                        pt(7.4, 5.6),
                        pt(12.6, 5.6),
                        pt(12.6, 12.8),
                        pt(4.2, 12.8),
                    ],
                    Stroke::new(1.4_f32 * s, color),
                ),
                Shape::line_segment(
                    [pt(4.2, 12.8), pt(5.4, 8.4)],
                    Stroke::new(1.4_f32 * s, color),
                ),
                Shape::line_segment(
                    [pt(5.4, 8.4), pt(14.6, 8.4)],
                    Stroke::new(1.4_f32 * s, color),
                ),
                Shape::line_segment(
                    [pt(14.6, 8.4), pt(13.0, 12.8)],
                    Stroke::new(1.4_f32 * s, color),
                ),
            ]
        } else {
            vec![Shape::closed_line(
                pts,
                Stroke::new(1.4_f32 * s, color),
            )]
        }
    };
    match icon {
        Icon::New => {
            painter.add(boxi(4.0, 2.2, 12.0, 13.8));
            painter.add(seg(pt(8.0, 6.2), pt(8.0, 10.6), accent));
            painter.add(seg(pt(5.8, 8.4), pt(10.2, 8.4), accent));
        }
        Icon::Open => {
            for sh in folder_path(true) {
                painter.add(sh);
            }
        }
        Icon::Save => {
            painter.add(boxi(2.4, 2.4, 13.6, 13.6));
            painter.add(boxi(5.0, 2.4, 10.6, 6.4));
            painter.add(boxi(4.6, 8.8, 11.6, 13.6));
        }
        Icon::SaveAll => {
            painter.add(boxi(5.4, 1.8, 14.0, 10.4));
            painter.add(boxi(2.0, 5.6, 10.6, 14.2));
            painter.add(boxi(4.0, 5.6, 8.0, 8.4));
            painter.add(boxi(3.8, 10.2, 9.0, 14.2));
        }
        Icon::Close => {
            painter.add(seg(pt(4.0, 4.0), pt(12.0, 12.0), color));
            painter.add(seg(pt(12.0, 4.0), pt(4.0, 12.0), color));
        }
        Icon::Cut => {
            painter.add(Shape::circle_stroke(pt(4.8, 4.0), 1.9 * s, st));
            painter.add(Shape::circle_stroke(pt(4.8, 12.0), 1.9 * s, st));
            painter.add(seg(pt(6.4, 5.2), pt(13.4, 11.8), color));
            painter.add(seg(pt(6.4, 10.8), pt(13.4, 4.2), color));
        }
        Icon::Copy => {
            painter.add(boxi(5.2, 2.2, 13.8, 10.8));
            painter.add(boxi(2.2, 5.2, 10.8, 13.8));
        }
        Icon::Paste => {
            painter.add(boxi(3.2, 3.8, 12.8, 13.8));
            painter.add(boxi(6.0, 1.8, 10.0, 4.4));
            painter.add(seg(pt(5.8, 7.4), pt(10.2, 7.4), color));
            painter.add(seg(pt(5.8, 10.0), pt(10.2, 10.0), color));
        }
        Icon::Undo => {
            painter.add(line(vec![
                pt(12.4, 13.0),
                pt(12.4, 9.2),
                pt(11.4, 7.0),
                pt(9.2, 5.6),
                pt(5.2, 5.4),
            ]));
            painter.add(line(vec![pt(8.0, 2.6), pt(5.2, 5.4), pt(8.0, 8.2)]));
        }
        Icon::Redo => {
            painter.add(line(vec![
                pt(3.6, 13.0),
                pt(3.6, 9.2),
                pt(4.6, 7.0),
                pt(6.8, 5.6),
                pt(10.8, 5.4),
            ]));
            painter.add(line(vec![pt(8.0, 2.6), pt(10.8, 5.4), pt(8.0, 8.2)]));
        }
        Icon::Find => {
            for sh in mag(6.8, 6.8, 4.0) {
                painter.add(sh);
            }
        }
        Icon::Replace => {
            for sh in mag(6.4, 7.0, 3.6) {
                painter.add(sh);
            }
            painter.add(seg(pt(10.4, 3.6), pt(14.2, 3.6), accent));
            painter.add(line(vec![pt(12.4, 1.8), pt(14.2, 3.6), pt(12.4, 5.4)]));
        }
        Icon::FindInFiles => {
            painter.add(cline(vec![
                pt(2.0, 12.6),
                pt(2.0, 3.6),
                pt(6.0, 3.6),
                pt(7.4, 5.2),
                pt(12.8, 5.2),
                pt(12.8, 7.2),
            ]));
            painter.add(Shape::circle_stroke(
                pt(10.4, 10.4),
                2.5 * s,
                Stroke::new(1.5_f32 * s, accent),
            ));
            painter.add(Shape::line_segment(
                [pt(12.2, 12.2), pt(14.2, 14.2)],
                Stroke::new(1.8_f32 * s, accent),
            ));
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            for sh in mag(6.8, 6.8, 3.9) {
                painter.add(sh);
            }
            painter.add(seg(pt(4.8, 6.8), pt(8.8, 6.8), color));
            if icon == Icon::ZoomIn {
                painter.add(seg(pt(6.8, 4.8), pt(6.8, 8.8), color));
            }
        }
        Icon::Wrap => {
            painter.add(seg(pt(2.6, 3.8), pt(12.6, 3.8), color));
            painter.add(line(vec![
                pt(2.6, 7.6),
                pt(10.6, 7.6),
                pt(12.2, 9.2),
                pt(10.6, 10.8),
                pt(4.8, 10.8),
            ]));
            painter.add(line(vec![pt(6.6, 8.8), pt(4.8, 10.8), pt(6.6, 12.8)]));
            painter.add(seg(pt(2.6, 13.2), pt(9.0, 13.2), color));
        }
        Icon::Sidebar => {
            painter.add(boxi(2.0, 2.8, 14.0, 13.2));
            painter.add(seg(pt(6.2, 2.8), pt(6.2, 13.2), color));
        }
        Icon::Run => {
            painter.add(boxi(1.8, 3.2, 14.2, 12.8));
            painter.add(line(vec![pt(4.2, 5.8), pt(6.6, 8.0), pt(4.2, 10.2)]));
            painter.add(seg(pt(8.0, 10.2), pt(11.6, 10.2), color));
        }
        Icon::Record => {
            painter.add(Shape::circle_filled(pt(8.0, 8.0), 4.4 * s, accent));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![pt(4.8, 3.2), pt(12.8, 8.0), pt(4.8, 12.8)],
                accent,
                Stroke::NONE,
            ));
        }
        Icon::Settings => {
            painter.add(Shape::circle_stroke(pt(8.0, 8.0), 2.7 * s, st));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = (a.sin(), a.cos());
                painter.add(Shape::line_segment(
                    [
                        pt(8.0 + cos * 4.4, 8.0 + sin * 4.4),
                        pt(8.0 + cos * 6.2, 8.0 + sin * 6.2),
                    ],
                    Stroke::new(1.8_f32 * s, color),
                ));
            }
        }
        Icon::Folder => {
            for sh in folder_path(false) {
                painter.add(sh);
            }
        }
        Icon::FolderOpen => {
            for sh in folder_path(true) {
                painter.add(sh);
            }
        }
        Icon::File => {
            painter.add(cline(vec![
                pt(3.6, 2.2),
                pt(9.2, 2.2),
                pt(12.6, 5.6),
                pt(12.6, 13.8),
                pt(3.6, 13.8),
            ]));
            painter.add(line(vec![
                pt(9.2, 2.2),
                pt(9.2, 5.6),
                pt(12.6, 5.6),
            ]));
            painter.add(seg(pt(5.8, 8.0), pt(10.4, 8.0), color));
            painter.add(seg(pt(5.8, 10.4), pt(10.4, 10.4), color));
        }
        Icon::Function => {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "f(x)",
                FontId::new(10.5 * s.min(1.2), FontFamily::Proportional),
                color,
            );
        }
    }
    let _ = bxf;
}

/// A Notepad++-style flat toolbar button with hover/active feedback.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    tip: &str,
    active: bool,
    theme: &ThemeSpec,
) -> bool {
    let size = egui::vec2(32.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    if active {
        painter.rect_filled(rect.shrink(1.0), CornerRadius::same(3), ThemeSpec::c(theme.hover_bg));
        painter.rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(3),
            Stroke::new(1.0_f32, ThemeSpec::c(theme.accent).gamma_multiply(0.75)),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(rect.shrink(1.0), CornerRadius::same(3), ThemeSpec::c(theme.hover_bg));
        painter.rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(3),
            Stroke::new(1.0_f32, ThemeSpec::c(theme.accent).gamma_multiply(0.35)),
            egui::StrokeKind::Inside,
        );
    } else if resp.is_pointer_button_down_on() {
        painter.rect_filled(rect.shrink(1.0), CornerRadius::same(3), ThemeSpec::c(theme.border));
    }
    let icon_color = if active {
        ThemeSpec::c(theme.accent)
    } else {
        ThemeSpec::c(theme.text)
    };
    let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0));
    paint_icon(
        painter,
        icon_rect,
        icon,
        icon_color,
        ThemeSpec::c(theme.accent),
    );
    resp.on_hover_text(tip).clicked()
}

pub fn toolbar_separator(ui: &mut Ui, theme: &ThemeSpec) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(11.0, 28.0), Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(rect.center().x, rect.top() + 4.0),
            Pos2::new(rect.center().x, rect.bottom() - 4.0),
        ],
        Stroke::new(1.0_f32, ThemeSpec::c(theme.border).gamma_multiply(0.7)),
    );
}

/// Notepad++ standard toolbar icon textures (16x16, extracted from the GPL-3.0
/// Notepad++ standard icon set).
pub struct IconTextures {
    map: std::collections::HashMap<&'static str, egui::TextureHandle>,
}

impl IconTextures {
    pub fn load(ctx: &egui::Context) -> Self {
        let mut map = std::collections::HashMap::new();
        macro_rules! add {
            ($name:expr, $path:expr) => {{
                let bytes = include_bytes!($path);
                if let Ok(img) = image::load_from_memory(bytes) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color =
                        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    map.insert(
                        $name,
                        ctx.load_texture($name, color, egui::TextureOptions::NEAREST),
                    );
                }
            }};
        }
        add!("newfile", "../assets/icons/npp_newfile.png");
        add!("openfile", "../assets/icons/npp_openfile.png");
        add!("savefile", "../assets/icons/npp_savefile.png");
        add!("saveall", "../assets/icons/npp_saveall.png");
        add!("closefile", "../assets/icons/npp_closefile.png");
        add!("closeall", "../assets/icons/npp_closeall.png");
        add!("print", "../assets/icons/npp_print.png");
        add!("cut", "../assets/icons/npp_cut.png");
        add!("copy", "../assets/icons/npp_copy.png");
        add!("paste", "../assets/icons/npp_paste.png");
        add!("undo", "../assets/icons/npp_undo.png");
        add!("redo", "../assets/icons/npp_redo.png");
        add!("find", "../assets/icons/npp_find.png");
        add!("findreplace", "../assets/icons/npp_findreplace.png");
        add!("zoomin", "../assets/icons/npp_zoomin.png");
        add!("zoomout", "../assets/icons/npp_zoomout.png");
        add!("syncv", "../assets/icons/npp_syncv.png");
        add!("synch", "../assets/icons/npp_synch.png");
        add!("monitoring", "../assets/icons/npp_monitoring.png");
        add!("wrap", "../assets/icons/npp_wrap.png");
        add!("allchars", "../assets/icons/npp_allchars.png");
        add!("indentguide", "../assets/icons/npp_indentguide.png");
        add!("docmap", "../assets/icons/npp_docmap.png");
        add!("funclist", "../assets/icons/npp_funclist.png");
        add!("filebrowser", "../assets/icons/npp_filebrowser.png");
        add!("doclist", "../assets/icons/npp_doclist.png");
        add!("startrecord", "../assets/icons/npp_startrecord.png");
        add!("stoprecord", "../assets/icons/npp_stoprecord.png");
        add!("playrecord", "../assets/icons/npp_playrecord.png");
        add!("savrecord", "../assets/icons/npp_saverecord.png");
        add!("udl", "../assets/icons/npp_udl.png");
        macro_rules! add_gray {
            ($name:expr, $path:expr) => {{
                let bytes = include_bytes!($path);
                if let Ok(img) = image::load_from_memory(bytes) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let mut raw = rgba.into_raw();
                    for px in raw.chunks_exact_mut(4) {
                        let l = (px[0] as u32 * 299 + px[1] as u32 * 587 + px[2] as u32 * 114) / 1000;
                        let g = (l * 40 / 100 + 96).min(255) as u8;
                        px[0] = g;
                        px[1] = g;
                        px[2] = g;
                        px[3] = (px[3] as u16 * 90 / 100) as u8;
                    }
                    let color = egui::ColorImage::from_rgba_unmultiplied(size, &raw);
                    map.insert(
                        $name,
                        ctx.load_texture($name, color, egui::TextureOptions::NEAREST),
                    );
                }
            }};
        }
        add_gray!("stoprecord_g", "../assets/icons/npp_stoprecord.png");
        add_gray!("playrecord_g", "../assets/icons/npp_playrecord.png");
        add_gray!("savrecord_g", "../assets/icons/npp_saverecord.png");
        Self { map }
    }

    pub fn paint(&self, painter: &egui::Painter, rect: Rect, name: &str) {
        if let Some(tex) = self.map.get(name) {
            let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
            painter.image(tex.id(), rect, uv, Color32::WHITE);
        }
    }
}

/// A Notepad++-style flat toolbar button: 24x24 cell with a 16x16 color icon,
/// light-blue hover/active box, no rounding.
pub fn npp_icon_button(
    ui: &mut Ui,
    tex: &IconTextures,
    icon: &str,
    tip: &str,
    active: bool,
    enabled: bool,
    theme: &ThemeSpec,
) -> bool {
    let size = egui::vec2(24.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let painter = ui.painter();
    if enabled && (active || resp.hovered()) {
        painter.rect_filled(rect, 0.0, ThemeSpec::c(theme.hover_bg));
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0_f32, ThemeSpec::c(theme.hover_border)),
            egui::StrokeKind::Inside,
        );
    }
    let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0));
    if enabled {
        tex.paint(painter, icon_rect, icon);
    } else {
        tex.paint(painter, icon_rect, &format!("{}_g", icon));
    }
    resp.on_hover_text(tip).clicked()
}

/// Thin vertical separator between Notepad++ toolbar groups.
pub fn npp_toolbar_separator(ui: &mut Ui, theme: &ThemeSpec) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 24.0), Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(rect.center().x.floor() + 0.5, rect.top() + 3.0),
            Pos2::new(rect.center().x.floor() + 0.5, rect.bottom() - 3.0),
        ],
        Stroke::new(1.0_f32, ThemeSpec::c(theme.border)),
    );
}

/// A Notepad++-style tree row with an icon, hover/selection fill, and clipped text.
pub fn sidebar_row(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    theme: &ThemeSpec,
    selected: bool,
    indent: f32,
    strong: bool,
) -> Response {
    let width = ui.available_width().max(80.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 21.0), Sense::click());
    let painter = ui.painter_at(rect);
    if selected {
        painter.rect_filled(rect, 0.0, ThemeSpec::c(theme.hover_bg));
        painter.rect_filled(
            Rect::from_min_max(rect.min, Pos2::new(rect.left() + 2.0, rect.bottom())),
            0.0,
            ThemeSpec::c(theme.accent),
        );
    } else if resp.hovered() {
        painter.rect_filled(rect, 0.0, ThemeSpec::c(theme.hover_bg).gamma_multiply(0.6));
    }
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + indent + 9.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    let icon_color = if selected {
        ThemeSpec::c(theme.accent)
    } else {
        ThemeSpec::c(theme.muted)
    };
    paint_icon(
        &painter,
        icon_rect,
        icon,
        icon_color,
        ThemeSpec::c(theme.accent),
    );
    let color = if selected {
        ThemeSpec::c(theme.accent)
    } else {
        ThemeSpec::c(theme.text)
    };
    let galley = painter.layout_no_wrap(
        text.to_string(),
        FontId::new(if strong { 12.5 } else { 12.0 }, FontFamily::Proportional),
        color,
    );
    let text_x = rect.left() + indent + 20.0;
    let clip = Rect::from_min_max(
        Pos2::new(text_x, rect.top()),
        Pos2::new(rect.right() - 2.0, rect.bottom()),
    );
    let text_y = rect.center().y - galley.size().y * 0.5;
    painter
        .with_clip_rect(clip)
        .galley(Pos2::new(text_x, text_y), galley, color);
    resp
}
