//! Dc-Notepad — Windows installer / uninstaller.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad
//!
//! Per-user installation (no administrator rights required):
//!   * copies Dc-Notepad into %LOCALAPPDATA%\Programs\Dc-Notepad
//!   * creates Start Menu / Desktop shortcuts
//!   * registers "以 Dc-Notepad 编辑" in the right-click menu of all files
//!     (text, source code, Markdown, config files, ... like Notepad++)
//!   * registers an entry in "Apps & features" (HKCU Uninstall)
//!
//! Command line:
//!   --silent [--dir <path>]   install silently with default options
//!   --uninstall               silent uninstall (used by the UninstallString)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, Context, FontData, FontDefinitions, FontFamily, RichText, Stroke};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

const APP_NAME: &str = "Dc-Notepad";
const APP_EXE: &str = "dc-notepad.exe";
const UNINST_EXE: &str = "uninstall.exe";
const VERSION: &str = env!("CARGO_PKG_VERSION");

const APP_BYTES: &[u8] = include_bytes!("../payload/dc-notepad.exe");
const README_BYTES: &[u8] = include_bytes!("../payload/README.md");
const LICENSE_BYTES: &[u8] = include_bytes!("../payload/LICENSE");

const REG_APP: &str = r"Software\Classes\Applications\dc-notepad.exe";
const REG_CONTEXT_MENU: &str = r"Software\Classes\*\shell\DcNotepad";
const REG_UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Dc-Notepad";

// Extensions offered in the "Open with" list of dc-notepad.exe.
const TEXT_EXTENSIONS: &[&str] = &[
    ".txt", ".text", ".log", ".md", ".markdown", ".rst", ".adoc", ".org", ".tex", ".bib",
    ".ini", ".inf", ".cfg", ".conf", ".cnf", ".properties", ".env", ".toml", ".reg",
    ".yaml", ".yml", ".json", ".jsonc", ".json5", ".xml", ".xsd", ".xsl", ".xslt", ".dtd",
    ".svg", ".html", ".htm", ".xhtml", ".css", ".scss", ".sass", ".less",
    ".js", ".mjs", ".cjs", ".jsx", ".ts", ".tsx", ".vue", ".svelte", ".astro",
    ".py", ".pyw", ".pyi", ".rs", ".go", ".java", ".kt", ".kts", ".scala", ".groovy", ".gradle",
    ".c", ".h", ".cc", ".cpp", ".cxx", ".hpp", ".hxx", ".hh", ".cs", ".m", ".mm",
    ".swift", ".dart", ".lua", ".rb", ".php", ".pl", ".pm", ".r",
    ".sh", ".bash", ".zsh", ".fish", ".bat", ".cmd", ".ps1", ".psm1", ".psd1",
    ".sql", ".asm", ".s", ".v", ".vhdl", ".cmake", ".mk", ".mak",
    ".csv", ".tsv", ".diff", ".patch", ".rc", ".sln", ".vcxproj", ".csproj",
    ".editorconfig", ".gitignore", ".gitattributes", ".gitconfig", ".npmrc", ".htaccess",
];

// Leftovers from earlier releases; removed on install and uninstall.
const LEGACY_CONTEXT_MENU_TXT: &str = r"Software\Classes\SystemFileAssociations\.txt\shell\DcNotepad";
const LEGACY_CONTEXT_MENU: &str = r"Software\Classes\SystemFileAssociations\.txt\shell\dcNotepadPlusPlus";
const LEGACY_UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\dc-Notepad++";
const LEGACY_DIR_NAME: &str = "dc-Notepad++";

const BG: Color32 = Color32::from_rgb(0xF0, 0xF0, 0xF0);
const TEXT: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);
const MUTED: Color32 = Color32::from_rgb(0x60, 0x60, 0x60);
const ACCENT: Color32 = Color32::from_rgb(0x00, 0x78, 0xD7);
const SUCCESS: Color32 = Color32::from_rgb(0x10, 0x7C, 0x10);
const DANGER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

#[derive(Clone, Copy)]
struct InstallOptions {
    desktop_shortcut: bool,
    context_menu: bool,
}

fn default_install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Local")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join(APP_NAME)
}

fn log_line(msg: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("dc-notepad-installer.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", msg);
    }
}

#[cfg(windows)]
fn hidden_command(program: &str) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

#[cfg(not(windows))]
fn hidden_command(program: &str) -> Command {
    Command::new(program)
}

fn reg_escape(v: &str) -> String {
    v.replace('\\', "\\\\").replace('"', "\\\"")
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("dc-notepad-setup-{}-{}", std::process::id(), name))
}

fn write_utf16le(path: &Path, text: &str) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(2 + text.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(path, bytes)
}

fn run_powershell(script: &str) -> Result<(), String> {
    let path = temp_file("task.ps1");
    let mut data = Vec::with_capacity(3 + script.len());
    data.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    data.extend_from_slice(script.as_bytes());
    std::fs::write(&path, &data).map_err(|e| format!("无法写入脚本文件：{e}"))?;
    let path_s = path.to_string_lossy().to_string();
    let out = hidden_command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
            &path_s,
        ])
        .output()
        .map_err(|e| format!("无法启动 PowerShell：{e}"))?;
    let _ = std::fs::remove_file(&path);
    if !out.status.success() {
        return Err(format!(
            "PowerShell 脚本执行失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn create_shortcuts(dir: &Path, desktop: bool) -> Result<(), String> {
    let esc_exe = ps_escape(&dir.join(APP_EXE).to_string_lossy());
    let esc_dir = ps_escape(&dir.to_string_lossy());
    let mut script = String::new();
    script.push_str("$ErrorActionPreference = 'Stop'\r\n");
    script.push_str("$ws = New-Object -ComObject WScript.Shell\r\n");
    script.push_str("function New-Lnk([string]$folder, [string]$name, [string]$target, [string]$workdir) {\r\n");
    script.push_str("  $s = $ws.CreateShortcut((Join-Path $folder $name))\r\n");
    script.push_str("  $s.TargetPath = $target\r\n");
    script.push_str("  $s.WorkingDirectory = $workdir\r\n");
    script.push_str("  $s.Description = 'Dc-Notepad'\r\n");
    script.push_str("  $s.IconLocation = $target + ',0'\r\n");
    script.push_str("  $s.Save()\r\n");
    script.push_str("}\r\n");
    script.push_str(&format!(
        "New-Lnk ([Environment]::GetFolderPath('Programs')) 'Dc-Notepad.lnk' '{}' '{}'\r\n",
        esc_exe, esc_dir
    ));
    if desktop {
        script.push_str(&format!(
            "New-Lnk ([Environment]::GetFolderPath('Desktop')) 'Dc-Notepad.lnk' '{}' '{}'\r\n",
            esc_exe, esc_dir
        ));
    }
    run_powershell(&script)
}

fn remove_shortcuts() {
    let script = "\
$ErrorActionPreference = 'SilentlyContinue'\r
$p = [Environment]::GetFolderPath('Programs')\r
Remove-Item -LiteralPath (Join-Path $p 'Dc-Notepad.lnk') -Force -ErrorAction SilentlyContinue\r
Remove-Item -LiteralPath (Join-Path $p 'dc-Notepad++.lnk') -Force -ErrorAction SilentlyContinue\r
$d = [Environment]::GetFolderPath('Desktop')\r
Remove-Item -LiteralPath (Join-Path $d 'Dc-Notepad.lnk') -Force -ErrorAction SilentlyContinue\r
Remove-Item -LiteralPath (Join-Path $d 'dc-Notepad++.lnk') -Force -ErrorAction SilentlyContinue\r
";
    let _ = run_powershell(script);
}

fn cleanup_legacy_install(target: &Path) {
    delete_reg_key(LEGACY_CONTEXT_MENU_TXT);
    delete_reg_key(LEGACY_CONTEXT_MENU);
    delete_reg_key(LEGACY_UNINSTALL);
    remove_shortcuts();
    let legacy_dir = default_install_dir().with_file_name(LEGACY_DIR_NAME);
    if legacy_dir != target && legacy_dir.is_dir() {
        for name in [APP_EXE, UNINST_EXE, "README.md", "LICENSE"] {
            let _ = std::fs::remove_file(legacy_dir.join(name));
        }
        schedule_dir_removal(&legacy_dir);
    }
}

fn build_reg(dir: &Path, context_menu: bool) -> String {
    let exe = dir.join(APP_EXE);
    let exe_s = exe.to_string_lossy();
    let uninst_s = dir.join(UNINST_EXE).to_string_lossy().to_string();
    let dir_s = dir.to_string_lossy().to_string();
    let icon = reg_escape(&format!("\"{}\",0", exe_s));
    let open_cmd = reg_escape(&format!("\"{}\" \"%1\"", exe_s));
    let estimated_kb = (APP_BYTES.len() / 1024) as u32;

    let mut r = String::new();
    r.push_str("Windows Registry Editor Version 5.00\r\n\r\n");

    r.push_str(&format!("[HKEY_CURRENT_USER\\{}]\r\n", REG_APP));
    r.push_str(&format!("\"FriendlyAppName\"=\"{}\"\r\n\r\n", APP_NAME));
    r.push_str(&format!(
        "[HKEY_CURRENT_USER\\{}\\DefaultIcon]\r\n@=\"{}\"\r\n\r\n",
        REG_APP, icon
    ));
    r.push_str(&format!(
        "[HKEY_CURRENT_USER\\{}\\shell\\open\\command]\r\n@=\"{}\"\r\n\r\n",
        REG_APP, open_cmd
    ));
    let mut supported = String::new();
    for ext in TEXT_EXTENSIONS {
        supported.push_str(&format!("\"{}\"=\"\"\r\n", ext));
    }
    r.push_str(&format!(
        "[HKEY_CURRENT_USER\\{}\\SupportedTypes]\r\n{}\r\n",
        REG_APP, supported
    ));

    if context_menu {
        r.push_str(&format!("[HKEY_CURRENT_USER\\{}]\r\n", REG_CONTEXT_MENU));
        r.push_str("@=\"以 Dc-Notepad 编辑\"\r\n");
        r.push_str(&format!("\"Icon\"=\"{}\"\r\n\r\n", icon));
        r.push_str(&format!(
            "[HKEY_CURRENT_USER\\{}\\command]\r\n@=\"{}\"\r\n\r\n",
            REG_CONTEXT_MENU, open_cmd
        ));
    }

    let uninst_cmd = reg_escape(&format!("\"{}\" --uninstall", uninst_s));
    r.push_str(&format!("[HKEY_CURRENT_USER\\{}]\r\n", REG_UNINSTALL));
    r.push_str(&format!("\"DisplayName\"=\"{}\"\r\n", APP_NAME));
    r.push_str(&format!("\"DisplayVersion\"=\"{}\"\r\n", VERSION));
    r.push_str("\"Publisher\"=\"邓振华（邓草）\"\r\n");
    r.push_str(&format!("\"DisplayIcon\"=\"{}\"\r\n", icon));
    r.push_str(&format!("\"InstallLocation\"=\"{}\"\r\n", reg_escape(&dir_s)));
    r.push_str(&format!("\"UninstallString\"=\"{}\"\r\n", uninst_cmd));
    r.push_str(&format!("\"QuietUninstallString\"=\"{}\"\r\n", uninst_cmd));
    r.push_str("\"NoModify\"=dword:00000001\r\n");
    r.push_str("\"NoRepair\"=dword:00000001\r\n");
    r.push_str(&format!("\"EstimatedSize\"=dword:{:08x}\r\n", estimated_kb));
    r
}

fn write_registry(dir: &Path, context_menu: bool) -> Result<(), String> {
    let path = temp_file("install.reg");
    write_utf16le(&path, &build_reg(dir, context_menu)).map_err(|e| format!("无法写入注册表文件：{e}"))?;
    let path_s = path.to_string_lossy().to_string();
    let out = hidden_command("reg")
        .args(["import", &path_s])
        .output()
        .map_err(|e| format!("无法启动 reg.exe：{e}"))?;
    let _ = std::fs::remove_file(&path);
    if !out.status.success() {
        return Err(format!(
            "写入注册表失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn delete_reg_key(key: &str) {
    let full = format!("HKCU\\{}", key);
    let _ = hidden_command("reg").args(["delete", &full, "/f"]).output();
}

fn schedule_dir_removal(dir: &Path) {
    let script = format!(
        "Start-Sleep -Milliseconds 1500; Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue",
        ps_escape(&dir.to_string_lossy())
    );
    let _ = hidden_command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .spawn();
}

fn install(dir: &Path, opts: &InstallOptions) -> Result<(), String> {
    log_line(&format!("install start: dir={} desktop={} context={}", dir.display(), opts.desktop_shortcut, opts.context_menu));
    if dir.as_os_str().is_empty() {
        return Err("安装路径不能为空。".to_string());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("无法创建安装目录 {}：{e}", dir.display()))?;
    std::fs::write(dir.join(APP_EXE), APP_BYTES).map_err(|e| format!("无法写入 {}：{e}", APP_EXE))?;
    std::fs::write(dir.join("README.md"), README_BYTES).map_err(|e| format!("无法写入 README.md：{e}"))?;
    std::fs::write(dir.join("LICENSE"), LICENSE_BYTES).map_err(|e| format!("无法写入 LICENSE：{e}"))?;

    let current = std::env::current_exe().map_err(|e| format!("无法确定安装程序路径：{e}"))?;
    let uninst = dir.join(UNINST_EXE);
    let same = match (current.canonicalize(), uninst.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        std::fs::copy(&current, &uninst).map_err(|e| format!("无法写入 {}：{e}", UNINST_EXE))?;
    }

    cleanup_legacy_install(dir);
    create_shortcuts(dir, opts.desktop_shortcut)?;
    write_registry(dir, opts.context_menu)?;
    log_line("install ok");
    Ok(())
}

fn uninstall(dir: &Path, schedule_cleanup: bool) {
    log_line(&format!("uninstall start: dir={}", dir.display()));
    delete_reg_key(REG_CONTEXT_MENU);
    delete_reg_key(REG_APP);
    delete_reg_key(REG_UNINSTALL);
    delete_reg_key(LEGACY_CONTEXT_MENU_TXT);
    delete_reg_key(LEGACY_CONTEXT_MENU);
    delete_reg_key(LEGACY_UNINSTALL);
    remove_shortcuts();
    for name in [APP_EXE, "README.md", "LICENSE"] {
        let _ = std::fs::remove_file(dir.join(name));
    }
    if schedule_cleanup {
        schedule_dir_removal(dir);
    }
    log_line("uninstall ok");
}

enum Page {
    Install,
    Done,
    Error,
    UninstallConfirm,
    Uninstalled,
}

struct InstallerApp {
    page: Page,
    install_dir: String,
    desktop_shortcut: bool,
    context_menu: bool,
    run_after: bool,
    error: String,
    uninstall_dir: PathBuf,
    cleanup_on_exit: bool,
    is_uninstaller: bool,
}

impl InstallerApp {
    fn new(cc: &eframe::CreationContext<'_>, is_uninstaller: bool) -> Self {
        install_fonts(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        let uninstall_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(default_install_dir);
        Self {
            page: if is_uninstaller { Page::UninstallConfirm } else { Page::Install },
            install_dir: default_install_dir().display().to_string(),
            desktop_shortcut: true,
            context_menu: true,
            run_after: true,
            error: String::new(),
            uninstall_dir,
            cleanup_on_exit: false,
            is_uninstaller,
        }
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, egui::CornerRadius::same(8), ACCENT);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "dc",
                egui::FontId::proportional(20.0),
                Color32::WHITE,
            );
            ui.add_space(4.0);
            ui.vertical(|ui| {
                let title = if self.is_uninstaller {
                    format!("卸载 {}", APP_NAME)
                } else {
                    format!("{} 安装程序", APP_NAME)
                };
                ui.label(RichText::new(title).size(21.0).strong().color(TEXT));
                ui.label(
                    RichText::new(format!("版本 v{} · Windows x64 · 文本与源代码编辑器", VERSION))
                        .size(12.0)
                        .color(MUTED),
                );
            });
        });
    }

    fn footer(&mut self, ui: &mut egui::Ui, ctx: &Context) {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
            ui.horizontal(|ui| match self.page {
                Page::Install => {
                    if primary_button(ui, "安装").clicked() {
                        let dir = PathBuf::from(self.install_dir.trim());
                        if dir.as_os_str().is_empty() {
                            self.error = "请选择安装位置。".to_string();
                            self.page = Page::Error;
                        } else {
                            let opts = InstallOptions {
                                desktop_shortcut: self.desktop_shortcut,
                                context_menu: self.context_menu,
                            };
                            match install(&dir, &opts) {
                                Ok(()) => self.page = Page::Done,
                                Err(e) => {
                                    self.error = e;
                                    self.page = Page::Error;
                                }
                            }
                        }
                    }
                    if ui.button("取消").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Page::Done => {
                    if primary_button(ui, "完成").clicked() {
                        if self.run_after {
                            let _ = Command::new(PathBuf::from(self.install_dir.trim()).join(APP_EXE)).spawn();
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Page::Error => {
                    if primary_button(ui, "返回").clicked() {
                        self.page = Page::Install;
                    }
                    if ui.button("关闭").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Page::UninstallConfirm => {
                    if primary_button(ui, "卸载").clicked() {
                        uninstall(&self.uninstall_dir, false);
                        self.cleanup_on_exit = true;
                        self.page = Page::Uninstalled;
                    }
                    if ui.button("取消").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Page::Uninstalled => {
                    if primary_button(ui, "完成").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            });
        });
    }
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(ACCENT)
            .stroke(Stroke::new(1.0_f32, ACCENT)),
    )
}

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin::same(20)))
            .show(ctx, |ui| {
                self.header(ui);
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                match self.page {
                    Page::Install => {
                        ui.label(RichText::new("选择安装位置").strong().color(TEXT));
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.install_dir)
                                    .desired_width(420.0),
                            );
                            if ui.button("浏览...").clicked() {
                                if let Some(p) = rfd::FileDialog::new()
                                    .set_directory(self.install_dir.clone())
                                    .pick_folder()
                                {
                                    self.install_dir = p.display().to_string();
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.checkbox(&mut self.desktop_shortcut, "创建桌面快捷方式");
                        ui.checkbox(
                            &mut self.context_menu,
                            "在所有文件（含代码、Markdown 等文本类型）右键菜单中添加「以 Dc-Notepad 编辑」",
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "安装到当前用户目录，无需管理员权限；同时创建开始菜单快捷方式，并在「应用和功能」中登记卸载信息。",
                            )
                            .size(12.0)
                            .color(MUTED),
                        );
                    }
                    Page::Done => {
                        ui.label(RichText::new("安装完成").size(20.0).strong().color(SUCCESS));
                        ui.add_space(6.0);
                        ui.label(format!("{} 已成功安装到：", APP_NAME));
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.install_dir.trim())
                                    .family(egui::FontFamily::Monospace)
                                    .color(TEXT),
                            )
                            .wrap(),
                        );
                        ui.add_space(6.0);
                        if self.context_menu {
                            ui.label("已添加右键菜单：在任意文件上右键 →「以 Dc-Notepad 编辑」");
                        }
                        ui.label(if self.desktop_shortcut {
                            "已创建开始菜单与桌面快捷方式。"
                        } else {
                            "已创建开始菜单快捷方式。"
                        });
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.run_after, "立即运行 Dc-Notepad");
                    }
                    Page::Error => {
                        ui.label(RichText::new("安装失败").size(20.0).strong().color(DANGER));
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(&self.error).color(TEXT)).wrap());
                    }
                    Page::UninstallConfirm => {
                        ui.label(RichText::new("确认卸载").strong().color(TEXT));
                        ui.add_space(4.0);
                        ui.label(format!(
                            "将卸载 {} 并移除快捷方式、文件右键菜单与卸载登记：",
                            APP_NAME
                        ));
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.uninstall_dir.display().to_string())
                                    .family(egui::FontFamily::Monospace)
                                    .color(TEXT),
                            )
                            .wrap(),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("程序目录将在窗口关闭后自动删除。").size(12.0).color(MUTED),
                        );
                    }
                    Page::Uninstalled => {
                        ui.label(
                            RichText::new(format!("{} 已卸载", APP_NAME))
                                .size(20.0)
                                .strong()
                                .color(SUCCESS),
                        );
                        ui.add_space(6.0);
                        ui.label("快捷方式、右键菜单和卸载登记均已移除。");
                        ui.label(RichText::new("点击「完成」关闭后，程序目录将被自动删除。").size(12.0).color(MUTED));
                    }
                }

                self.footer(ui, ctx);
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.cleanup_on_exit {
            schedule_dir_removal(&self.uninstall_dir);
        }
    }
}

fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let sys_ui: Option<Vec<u8>> = ["C:/Windows/Fonts/msyh.ttc", "C:/Windows/Fonts/msyh.ttf"]
        .iter()
        .find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = sys_ui {
        fonts.font_data.insert(
            "installer_ui".to_string(),
            Arc::new(FontData::from_owned(bytes)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "installer_ui".to_string());
    }
    ctx.set_fonts(fonts);
}

fn apply_style(ctx: &Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG;
    visuals.override_text_color = Some(TEXT);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0xE1, 0xE1, 0xE1);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xE1, 0xE1, 0xE1);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0xAD, 0xAD, 0xAD));
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0xCC, 0xE8, 0xFF);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xCC, 0xE8, 0xFF);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x91, 0xC9, 0xF7));
    visuals.widgets.active.bg_fill = Color32::from_rgb(0xB5, 0xDD, 0xFF);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0xB5, 0xDD, 0xFF);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.button_padding = egui::vec2(14.0, 5.0);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    ctx.set_style(style);
}

fn main() -> eframe::Result<()> {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let has_uninstall = raw_args.iter().any(|a| a == "--uninstall");
    let has_silent = raw_args.iter().any(|a| a == "--silent");
    let dir_arg = raw_args
        .iter()
        .position(|a| a == "--dir")
        .and_then(|i| raw_args.get(i + 1))
        .map(PathBuf::from);

    if has_uninstall {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(default_install_dir);
        uninstall(&dir, true);
        std::process::exit(0);
    }

    if has_silent {
        let dir = dir_arg.unwrap_or_else(default_install_dir);
        let opts = InstallOptions {
            desktop_shortcut: true,
            context_menu: true,
        };
        match install(&dir, &opts) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                log_line(&format!("silent install failed: {e}"));
                std::process::exit(1);
            }
        }
    }

    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let is_uninstaller = exe_name == UNINST_EXE;

    let title = if is_uninstaller {
        format!("卸载 {}", APP_NAME)
    } else {
        format!("{} 安装程序", APP_NAME)
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title.clone())
            .with_inner_size([540.0, 420.0])
            .with_resizable(false)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: include_bytes!("../../assets/icons/app_icon_64.rgba").to_vec(),
                width: 64,
                height: 64,
            })),
        ..Default::default()
    };
    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| Ok(Box::new(InstallerApp::new(cc, is_uninstaller)))),
    )
}
