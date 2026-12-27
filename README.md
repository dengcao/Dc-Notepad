<div align="center">

# Dc-Notepad

**一款使用 Rust 开发的 Notepad++ 风格开源文本 / 源代码编辑器**  
**An open-source Notepad++-style text & source code editor built with Rust**

[简体中文](#简体中文) · [English](#english)

作者 / Author：邓振华（网名：邓草）  
官方网站 / Website：<http://d.5300.cn>  
GitHub：<https://github.com/dengcao/Dc-Notepad>  
Gitee：<https://gitee.com/dengzhenhua/Dc-Notepad>

</div>

![Dc-Notepad 界面截图](assets/screenshot.png)

---

## 简体中文

### 项目简介

**Dc-Notepad** 是作者 **邓振华（网名：邓草）** 使用 Rust 从零编写的一款桌面文本与源代码编辑器。项目在功能与交互上参考经典开源编辑器 [Notepad++](https://github.com/notepad-plus-plus/notepad-plus-plus)，但代码完全独立实现，界面基于 `eframe / egui` 渲染，语法高亮基于 `syntect`。

- 默认显示**简体中文**界面，可通过菜单「设置 → 界面语言」一键切换为 English。
- 界面字体优先使用系统自带的微软雅黑（Microsoft YaHei UI），辅以内置中文字体与等宽编程字体（Cascadia Mono），开箱即用。
- 关于界面、状态栏、源码注释均保留项目名、作者、官网与仓库信息。

### 功能特性

- **Notepad++ 风格界面**：经典浅色配色；工具栏沿用 Notepad++ 标准主题的 16×16 图标与按钮顺序（新建 / 打开 / 保存 / 打印 / 剪切 / 复制 / 粘贴 / 撤销 / 查找 / 缩放 / 同步滚动 / 自动换行 / 显示所有字符 / 缩进参考线 / 文档结构图 / 侧边栏 / 文件监控 / 宏录制播放），悬停与激活呈浅蓝高亮；带软盘图标、橙色顶条与红色关闭按钮的文档标签；状态栏分段（类型 / 长度行数 / 行列位置 / 换行符 / 编码 / INS）与 Notepad++ 一致。
- **菜单与对话框**：菜单选中项不使用深色背景，而是与 Notepad++ 一致在左侧浅蓝底上显示 `√`（开关项）或 `•`（单选互斥项）；所有弹出的设置 / 提示对话框均支持拖动标题栏移动。
- **应用图标**：记事本风格图标，已嵌入 Windows 可执行文件、窗口标题栏、任务栏、安装程序及快捷方式。
- **多标签文档**：新建、打开、保存、另存为、全部保存、关闭、关闭全部、关闭其他、关闭已保存的文档；未保存文档显示 `*` 标记；标签右键可保存、复制完整路径、打开所在文件夹。
- **编码识别与转换**：自动检测并支持 UTF-8、UTF-8-BOM、UTF-16 LE/BE、GB18030、GBK、Big5、Shift-JIS、EUC-KR、Windows-1252、ISO-8859-1；含 `chardetng` 编码猜测与 GBK 回退。
- **换行符**：自动识别 CRLF / LF / CR，可在状态栏或「编码 → 转换换行符」中随时转换。
- **语法高亮与括号匹配**：基于 `syntect` 内置多语言语法，可在菜单「语言(L)」中手动切换语言；光标位于括号旁时高亮配对括号，并支持跳转到配对括号（`Ctrl+B`）。
- **查找与替换**：紧凑的底部查找栏（`Ctrl+F` / `Ctrl+H`），支持区分大小写、全词匹配、正则表达式、循环查找；高亮全部匹配与当前匹配，可统计匹配数。
- **在文件中查找 / 替换**：指定目录、文件过滤（如 `*.txt;*.rs;*.py`）、正则选项；结果输出到编辑器下方的「搜索结果」面板（按文件分组，点击条目跳转到对应文件与行）。
- **行操作**：复制当前行、删除当前行、上移/下移当前行、切换行注释（`Ctrl+Q`）、切换块注释（`Ctrl+Shift+Q`）、合并行（`Ctrl+J`）、按字典序升序 / 降序排序、反转行顺序、删除重复行 / 连续重复行 / 空行（含仅空白字符行）、清除行尾空白。
- **大小写转换**：大写、小写、词首大写（Proper Case）、句首大写（Sentence case）、反转大小写、随机大小写（编辑 → 大小写转换）。
- **空白字符操作**：TAB 转空格、空格转 TAB、清除行首 / 行尾 / 首尾空白（编辑 → 空白字符操作）。
- **编辑增强**：撤销 / 重做、Tab / Shift+Tab 缩进与反缩进、回车自动缩进、插入日期时间。
- **书签**：切换书签、跳转到下一 / 上一书签，行号栏显示书签圆点并支持点击切换。
- **字数统计**：统计行数、单词数、中文字符、字符数（含/不含空白）、字节数、选中字符与单词数。
- **宏**：录制、播放、保存（导出 `.dcmacro`）、清空宏，工具栏提供与 Notepad++ 相同的录制 / 停止 / 播放 / 保存四个按钮。
- **视图增强**：显示所有字符（空格圆点、制表符箭头、CRLF/LF/CR 行尾标记）、缩进参考线、文档结构图（右侧缩略图，可点击跳转）、同步滚动开关。
- **文件监控（tail -f）**：开启后自动检测磁盘上的文件变化并重新载入未修改的文档。
- **打印**：工具栏打印按钮或 `Ctrl+P` 调用系统默认打印机打印当前文档。
- **插件**：内置「插件 → MIME Tools」子菜单，提供选区或全文的 Base64 编码 / 解码、URL 编码 / 解码。
- **运行命令（F5）**：在当前文档所在目录执行命令，支持 Notepad++ 变量 `$(FULL_CURRENT_PATH)`、`$(CURRENT_DIRECTORY)`、`$(FILE_NAME)`、`$(NAME_PART)`、`$(EXT_PART)`、`$(CURRENT_WORD)`、`$(CURRENT_LINE)`、`$(CURRENT_COLUMN)`；自动记录命令历史，底部「命令输出」面板显示标准输出与错误输出。
- **侧边栏**：文件夹工作区（带图标的目录树，点击打开文件）、文档列表（切换与右键关闭）、函数列表（Rust / Python / JS / TS / Go / C / C++ / Java / C# / PHP 等常见语言）。
- **主题与外观**：6 套配色（经典浅色 Classic Light、黑曜石暗色、八十年代暗色、摩卡暗色、Solarized 浅色/暗色）；可调字号、制表符宽度、空格缩进、自动换行、行号、当前行高亮、括号匹配高亮、工具栏、状态栏、窗口置顶、全屏。
- **双语界面**：默认简体中文，菜单「设置 → 界面语言」可随时切换 English / 中文。
- **会话恢复**：退出时保存打开的文档与未保存内容备份，下次启动自动恢复；记录最近打开的文件。
- **其他**：拖拽文件到窗口打开、命令行参数打开文件、关闭前未保存确认、Ctrl + 鼠标滚轮缩放。

### 快捷键

| 功能 | 快捷键 |
| --- | --- |
| 新建 / 打开 / 保存 / 另存为 / 全部保存 | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` / `Ctrl+Alt+S` |
| 打开文件夹为工作区 | `Ctrl+Shift+O` |
| 关闭 / 关闭全部 | `Ctrl+W` / `Ctrl+Shift+W` |
| 撤销 / 重做 | `Ctrl+Z` / `Ctrl+Y`（或 `Ctrl+Shift+Z`） |
| 剪切 / 复制 / 粘贴 / 全选 | `Ctrl+X` / `Ctrl+C` / `Ctrl+V` / `Ctrl+A` |
| 查找 / 替换 / 在文件中查找 | `Ctrl+F` / `Ctrl+H` / `Ctrl+Shift+F` |
| 查找下一个 / 上一个 | `F3` / `Shift+F3` |
| 转到行 | `Ctrl+G` |
| 复制当前行 / 删除当前行 | `Ctrl+D` / `Ctrl+L` |
| 上移 / 下移当前行 | `Alt+↑` / `Alt+↓` |
| 合并行 | `Ctrl+J` |
| 切换行注释 / 块注释 | `Ctrl+Q` / `Ctrl+Shift+Q` |
| 转到匹配的括号 | `Ctrl+B` |
| 转为大写 / 小写 | `Ctrl+Shift+U` / `Ctrl+U` |
| 插入日期时间 | `Ctrl+Alt+D` |
| 切换书签 / 下一个 / 上一个 | `Ctrl+F2` / `F2` / `Shift+F2` |
| 下一个 / 上一个文档 | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| 放大 / 缩小 / 重置缩放 | `Ctrl++` / `Ctrl+-` / `Ctrl+0` |
| 运行命令 / 全屏 | `F5` / `F11` |
| 开始或停止录制宏 / 播放宏 | `Ctrl+Shift+R` / `Ctrl+Shift+P` |

### 构建与运行

环境要求：Rust **1.81+**（stable）。Windows 推荐使用 MSVC 工具链（Visual Studio Build Tools）；也可使用 MinGW-w64 GNU 工具链。Linux 需安装 X11 / Wayland 与 OpenGL 相关开发库。

```bash
# 调试运行
cargo run

# 发布构建（Windows 可执行文件位于 target/release/dc-notepad.exe）
cargo build --release

# 也可以直接用命令行打开文件
cargo run -- path/to/file.txt
```

> 说明：仓库内 `.cargo/config.toml` 已配置国内 crates 镜像与 `windows-gnu` 目标的额外链接搜索目录（`.cargo/gnu-libs`），便于在缺少完整 MinGW 工具链的环境下完成链接。使用 MSVC 工具链或其他环境时该配置不会产生影响，可按需删除或替换为你的镜像源。

### 打包发布

```bash
# 构建 release 并生成全部发布包到 ./release
python scripts/package.py
```

打包脚本（`scripts/package.py`）会执行 `cargo build --release --locked`，并在 `./release` 中生成（Windows）：

- `Dc-Notepad_v<版本>_windows-x64_portable/` 与同名 `.zip`：绿色便携版（可执行文件 + README + LICENSE）；
- `Dc-Notepad_v<版本>_windows-x64_standalone.exe`：单文件版（字体、图标、主题全部内嵌）；
- `Dc-Notepad_v<版本>_windows-x64_setup.exe`：Windows 安装程序（当前用户安装，创建开始菜单 / 桌面快捷方式，在任意文件（含代码、Markdown 等文本类型）的右键菜单添加「以 Dc-Notepad 编辑」，并登记卸载信息）；
- `Dc-Notepad_v<版本>_source.zip`：完整源代码包（不含 `target/` 与 `release/`）；
- `SHA256SUMS.txt` 与 `RELEASE_NOTES.md`：校验值与发布说明。

发布包同时提供 Linux 与 macOS 构建，由对应脚本生成到 `./release`：

- `Dc-Notepad_v<版本>_linux-x64.tar.gz`：Linux 绿色便携版（解压后运行 `./dc-notepad`）；
- `Dc-Notepad_v<版本>_linux-x64.deb`：Debian / Ubuntu 安装包（安装到 `/usr/bin/dc-notepad`，登记桌面菜单与图标；`sudo apt install ./Dc-Notepad_v<版本>_linux-x64.deb` 安装，`sudo apt remove dc-notepad` 卸载）；
- `Dc-Notepad_v<版本>_macos-x64.zip` / `Dc-Notepad_v<版本>_macos-arm64.zip`：macOS 应用包（Intel / Apple Silicon，内含 `Dc-Notepad.app`，要求 macOS 10.13+）。

> **Windows 安装程序**：双击 `*_windows-x64_setup.exe` 按向导安装即可，无需管理员权限，默认安装到 `%LOCALAPPDATA%\Programs\Dc-Notepad`；安装后在任意文件（包括 `.txt`、`.md`、各类代码与配置文件）上右键可看到「以 Dc-Notepad 编辑」；可在 Windows「设置 → 应用 → 应用和功能」或安装目录下的 `uninstall.exe` 卸载。支持静默安装：`setup.exe --silent [--dir <安装目录>]`。

```bash
# Linux（建议 Ubuntu 18.04 环境构建，glibc 2.27 兼容更多发行版；
# 需先安装：pkg-config libx11-dev libxkbcommon-dev libegl1-mesa-dev libgl1-mesa-dev）
bash scripts/package_linux.sh <项目根目录> <release 目录>

# macOS 二进制：可在 macOS 上直接 cargo build --release；
# 也可在 Windows / Linux 上用 zig 交叉编译（pip install cargo-zigbuild + zig）
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo zigbuild --release --locked --target x86_64-apple-darwin
cargo zigbuild --release --locked --target aarch64-apple-darwin
python scripts/package_macos.py

# 汇总三平台产物：重算 SHA256SUMS.txt 与 RELEASE_NOTES.md
python scripts/package.py --finalize
```

> **macOS 应用包未使用 Apple 开发者证书签名**：首次启动请按住 Control 点击（或右键）应用图标并选择「打开」；如仍被系统拦截，可执行 `xattr -cr /Applications/Dc-Notepad.app`。

### 项目结构

```text
Dc-Notepad/
├─ Cargo.toml / Cargo.lock
├─ build.rs                  # Windows 图标等资源编译
├─ assets/
│  ├─ fonts/                 # Noto Sans SC（内置中文界面字体）与 Cascadia Mono（编辑区）
│  ├─ icons/                 # 记事本图标：app_icon.png（256px 源图）、app_icon_64.rgba（窗口图标）
│  ├─ app.ico / app.rc / app.res / app_res.o  # 多尺寸图标；资源对象链接进主程序 / 安装程序
│  └─ screenshot.png         # 界面截图
├─ scripts/
│  ├─ package.py             # Windows 打包（便携版 / 单文件版 / 安装程序 / 源码包），--finalize 汇总三平台校验与说明
│  ├─ package_linux.sh       # Linux 打包（tar.gz / .deb，建议 Ubuntu 18.04 环境以兼容 glibc 2.27）
│  └─ package_macos.py       # macOS 打包（组装 .app 应用包与 zip，支持 x64 与 arm64）
├─ installer/                # Windows 安装 / 卸载程序（注册右键菜单、快捷方式与卸载登记）
│  ├─ Cargo.toml
│  ├─ build.rs               # 为安装程序链接 assets/app_res.o 图标资源
│  ├─ src/main.rs
│  └─ payload/               # 由 package.py 生成的待打包文件（dc-notepad.exe、README、LICENSE）
├─ src/
│  ├─ main.rs                # 程序入口与窗口初始化
│  ├─ app.rs                 # 应用状态、菜单、工具栏、标签、对话框、动作分发
│  ├─ editor.rs              # 编辑区渲染、行号栏、当前行、缩进与按键处理
│  ├─ document.rs            # 文档模型、撤销重做、行操作、编码/换行状态
│  ├─ encoding.rs            # 编码检测与解码/编码、换行符处理
│  ├─ syntax.rs              # syntect 语法高亮、主题映射、函数列表提取
│  ├─ search.rs              # 查找/替换、在文件中查找与替换
│  ├─ icons.rs               # Notepad++ 标准工具栏图标（PNG 纹理）与侧边栏矢量图标
│  ├─ theme.rs               # 6 套配色主题、内置字体与 egui 样式
│  ├─ config.rs              # 设置、会话与备份持久化
│  └─ i18n.rs                # 中英文界面文案与项目信息常量
└─ README.md
```

### 许可协议

本项目基于 **GPL-3.0-or-later** 协议开源，详见 `LICENSE` 与 <https://www.gnu.org/licenses/gpl-3.0.txt>。

### 致谢

- 功能与交互设计参考：[Notepad++](https://github.com/notepad-plus-plus/notepad-plus-plus)（GPL-3.0）
- 界面渲染：[eframe / egui](https://github.com/emilk/egui)
- 语法高亮：[syntect](https://github.com/trishume/syntect)
- 字体：Noto Sans SC、Cascadia Mono

Dc-Notepad 为独立实现，与 Notepad++ 官方无任何隶属或合作关系。

---

## English

### Overview

**Dc-Notepad** is a desktop text and source code editor written from scratch in Rust by **Deng Zhenhua (Deng Cao / 邓振华)**. Its feature set and interaction model are inspired by the classic open-source editor [Notepad++](https://github.com/notepad-plus-plus/notepad-plus-plus), while the codebase is an independent implementation built on `eframe / egui` with `syntect` syntax highlighting.

- Ships with a **Simplified Chinese** UI by default. Click the **Language** button on the toolbar (or use the **Language** menu) to switch to English instantly.
- Bundles Noto Sans SC and Cascadia Mono fonts so it works out of the box, including on systems without CJK fonts installed.
- Project name, author, website and repository links are shown in the About dialog, status bar and source file headers.

### Features

- **Notepad++-style UI**: Classic light palette, vector icon toolbar, bordered document tabs with close buttons and right-click menus, and clickable status bar segments (zoom / encoding / EOL / line-column / syntax).
- **Menus & dialogs**: Selected menu items avoid a dark row background and instead show a `√` (toggles) or `•` (radio choices) on a light-blue left gutter, matching Notepad++; all settings / prompt dialogs can be dragged by their title bar.
- **Application icon**: Notepad icon embedded in the Windows executables, window title bar, taskbar, installer and shortcuts.
- **Multi-tab documents**: New, Open, Save, Save As, Save All, Close, Close All, Close Others, Close Saved Tabs; unsaved tabs are marked with `*`; tab context menu offers Save, Copy Full Path and Open Containing Folder.
- **Encoding detection & conversion**: UTF-8, UTF-8-BOM, UTF-16 LE/BE, GB18030, GBK, Big5, Shift-JIS, EUC-KR, Windows-1252 and ISO-8859-1, with `chardetng` guessing and a GBK fallback.
- **Line endings**: Detects CRLF / LF / CR and converts between them from the status bar or Encoding → Convert to EOL menu.
- **Syntax highlighting & brace matching**: Multi-language highlighting powered by `syntect`; switch languages from the Syntax menu or the status bar syntax segment; matching brackets are highlighted and you can jump to the matching brace (`Ctrl+B`).
- **Find & Replace**: Compact bottom find bar (`Ctrl+F` / `Ctrl+H`) with match case, whole word, regular expressions and wrap-around; highlights all matches and the current one, and can count matches.
- **Find / Replace in Files**: Search a folder with file filters (e.g. `*.txt;*.rs;*.py`) and optional regex; results appear in the Search Results panel below the editor, grouped by file, and clicking a hit opens the file at that line.
- **Line operations**: Duplicate, delete, move line up/down, toggle line comment (`Ctrl+Q`), toggle block comment (`Ctrl+Shift+Q`), join lines (`Ctrl+J`), sort ascending/descending, reverse line order, remove duplicate / consecutive duplicate / empty lines (optionally including blank-character lines), trim trailing whitespace.
- **Case conversion**: UPPERCASE, lowercase, Proper Case, Sentence case, Invert Case and Random Case (Edit → Convert Case).
- **Whitespace operations**: TAB to Space, Space to TAB, trim trailing / leading / leading-and-trailing whitespace (Edit → Whitespace Operations).
- **Editing helpers**: Undo / redo, Tab / Shift+Tab indent and unindent, auto-indent on Enter, insert date and time.
- **Bookmarks**: Toggle, next and previous bookmarks; bookmarks appear as dots in the gutter and can be toggled by clicking the gutter.
- **Word count**: Lines, words, CJK characters, characters with/without whitespace, bytes, and selected characters/words.
- **Macros**: Record, play and clear macros.
- **Run command (F5)**: Executes a command in the current document's folder with Notepad++ variables `$(FULL_CURRENT_PATH)`, `$(CURRENT_DIRECTORY)`, `$(FILE_NAME)`, `$(NAME_PART)`, `$(EXT_PART)`, `$(CURRENT_WORD)`, `$(CURRENT_LINE)` and `$(CURRENT_COLUMN)`; keeps a command history and shows stdout/stderr in the Command Output panel.
- **Sidebar**: Folder as Workspace (icon directory tree), Document List (switch or right-click to close), and Function List (Rust / Python / JS / TS / Go / C / C++ / Java / C# / PHP, etc.).
- **Themes & appearance**: 6 color themes (Classic Light, Obsidian Dark, Eighties Dark, Mocha Dark, Solarized Light/Dark); adjustable font size, tab size, spaces-for-tabs, word wrap, line numbers, current-line highlight, brace match highlight, toolbar, status bar, always-on-top and full screen.
- **Bilingual UI**: Simplified Chinese by default; toggle English / 中文 with one click on the **Language** button or from the Language menu.
- **Session restore**: Saves open documents (including unsaved backup content) on exit and restores them on the next launch; also keeps a recent-files list.
- **Misc**: Drag and drop files onto the window, open files from command-line arguments, unsaved-changes confirmation on close, Ctrl + mouse wheel zoom.

### Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New / Open / Save / Save As / Save All | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` / `Ctrl+Alt+S` |
| Open Folder as Workspace | `Ctrl+Shift+O` |
| Close / Close All | `Ctrl+W` / `Ctrl+Shift+W` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` (or `Ctrl+Shift+Z`) |
| Cut / Copy / Paste / Select All | `Ctrl+X` / `Ctrl+C` / `Ctrl+V` / `Ctrl+A` |
| Find / Replace / Find in Files | `Ctrl+F` / `Ctrl+H` / `Ctrl+Shift+F` |
| Find Next / Find Previous | `F3` / `Shift+F3` |
| Go to Line | `Ctrl+G` |
| Duplicate Line / Delete Line | `Ctrl+D` / `Ctrl+L` |
| Move Line Up / Down | `Alt+↑` / `Alt+↓` |
| Join Lines | `Ctrl+J` |
| Toggle Line Comment / Block Comment | `Ctrl+Q` / `Ctrl+Shift+Q` |
| Go to Matching Brace | `Ctrl+B` |
| UPPERCASE / lowercase | `Ctrl+Shift+U` / `Ctrl+U` |
| Insert Date/Time | `Ctrl+Alt+D` |
| Toggle / Next / Previous Bookmark | `Ctrl+F2` / `F2` / `Shift+F2` |
| Next / Previous Document | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Zoom In / Out / Reset | `Ctrl++` / `Ctrl+-` / `Ctrl+0` |
| Run Command / Full Screen | `F5` / `F11` |
| Start or Stop Macro Recording / Play Macro | `Ctrl+Shift+R` / `Ctrl+Shift+P` |

### Build & Run

Requirements: Rust **1.81+** (stable). On Windows the MSVC toolchain (Visual Studio Build Tools) is recommended; MinGW-w64 (GNU) is also supported. On Linux, X11 / Wayland and OpenGL development libraries are required.

```bash
# Run in debug mode
cargo run

# Release build (Windows binary: target\release\dc-notepad.exe)
cargo build --release

# Open a file from the command line
cargo run -- path/to/file.txt
```

> Note: `.cargo/config.toml` sets up a crates.io mirror and an extra native library search path (`.cargo/gnu-libs`) for the `windows-gnu` target, so linking works even without a full MinGW installation. It has no effect with the MSVC toolchain or other environments; adjust or remove it for your own setup.

### Packaging a Release

```bash
# Build release and generate all distribution packages into ./release
python scripts/package.py
```

The script runs `cargo build --release --locked` and writes to `./release` (Windows):

- `Dc-Notepad_v<version>_windows-x64_portable/` and the matching `.zip` — portable edition (exe + README + LICENSE);
- `Dc-Notepad_v<version>_windows-x64_standalone.exe` — single-file edition (fonts, icons and themes embedded);
- `Dc-Notepad_v<version>_windows-x64_setup.exe` — Windows installer (per-user install, Start Menu / Desktop shortcuts, adds **以 Dc-Notepad 编辑** to the right-click menu of any file — text, source code, Markdown, config files — and registers an uninstall entry);
- `Dc-Notepad_v<version>_source.zip` — full source archive (excluding `target/` and `release/`);
- `SHA256SUMS.txt` and `RELEASE_NOTES.md` — checksums and release notes.

Linux and macOS builds are produced by the companion scripts into `./release`:

- `Dc-Notepad_v<version>_linux-x64.tar.gz` — portable Linux archive (run `./dc-notepad` after extraction);
- `Dc-Notepad_v<version>_linux-x64.deb` — Debian / Ubuntu package (installs `/usr/bin/dc-notepad`, desktop entry and icon; `sudo apt install ./Dc-Notepad_v<version>_linux-x64.deb`; uninstall with `sudo apt remove dc-notepad`);
- `Dc-Notepad_v<version>_macos-x64.zip` / `Dc-Notepad_v<version>_macos-arm64.zip` — macOS app bundles for Intel / Apple Silicon (`Dc-Notepad.app`, macOS 10.13+).

> **Windows installer**: run `*_windows-x64_setup.exe` and follow the wizard — no administrator rights required (default location `%LOCALAPPDATA%\Programs\Dc-Notepad`). After installation, right-clicking any file (including `.txt`, `.md`, source code and config files) shows **以 Dc-Notepad 编辑**; uninstall from Windows Settings → Apps or via `uninstall.exe` in the install folder. Silent install: `setup.exe --silent [--dir <path>]`.

```bash
# Linux (built on Ubuntu 18.04 so glibc 2.27 keeps wide distro compatibility;
# install first: pkg-config libx11-dev libxkbcommon-dev libegl1-mesa-dev libgl1-mesa-dev)
bash scripts/package_linux.sh <project-root> <release-dir>

# macOS binaries: `cargo build --release` on a Mac, or cross-compile with zig
# from Windows / Linux (pip install cargo-zigbuild + zig)
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo zigbuild --release --locked --target x86_64-apple-darwin
cargo zigbuild --release --locked --target aarch64-apple-darwin
python scripts/package_macos.py

# Aggregate all platforms: recompute SHA256SUMS.txt and RELEASE_NOTES.md
python scripts/package.py --finalize
```

> **The macOS bundles are not signed with an Apple Developer certificate**: on first launch, Control-click (or right-click) the app and choose **Open**; if it is still blocked, run `xattr -cr /Applications/Dc-Notepad.app`.

### Project Layout

```text
Dc-Notepad/
├─ Cargo.toml / Cargo.lock
├─ build.rs                  # Windows resources (icon, etc.)
├─ assets/
│  ├─ fonts/                 # Noto Sans SC (bundled UI fallback) and Cascadia Mono (editor)
│  ├─ icons/                 # Notepad icon: app_icon.png (256px source), app_icon_64.rgba (window icon)
│  ├─ app.ico / app.rc / app.res / app_res.o  # Multi-size icon; resource object is linked into the exe / installer
│  └─ screenshot.png         # UI screenshot
├─ scripts/
│  ├─ package.py             # Windows packager (portable / standalone / installer / source); --finalize aggregates all platforms
│  ├─ package_linux.sh       # Linux packager (tar.gz / .deb, run on Ubuntu 18.04 for glibc 2.27 compatibility)
│  └─ package_macos.py       # macOS packager (assembles .app bundles and zips for x64 and arm64)
├─ installer/                # Windows setup / uninstaller (right-click menu, shortcuts, uninstall entry)
│  ├─ Cargo.toml
│  ├─ build.rs               # Links assets/app_res.o icon resource into the installer
│  ├─ src/main.rs
│  └─ payload/               # staged files generated by package.py (dc-notepad.exe, README, LICENSE)
├─ src/
│  ├─ main.rs                # Entry point and window setup
│  ├─ app.rs                 # State, menus, toolbar, tabs, dialogs, action dispatch
│  ├─ editor.rs              # Editor rendering, gutter, current line, indentation, keys
│  ├─ document.rs            # Document model, undo/redo, line ops, encoding/EOL state
│  ├─ encoding.rs            # Encoding detection, decode/encode, line endings
│  ├─ syntax.rs              # syntect highlighting, theme mapping, function list
│  ├─ search.rs              # Find/replace and find/replace in files
│  ├─ icons.rs               # Vector toolbar & sidebar icons painted with egui
│  ├─ theme.rs               # 6 color themes, bundled fonts, egui styling
│  ├─ config.rs              # Settings, session and backup persistence
│  └─ i18n.rs                # Chinese/English strings and project info constants
└─ README.md
```

### License

Released under **GPL-3.0-or-later**. See `LICENSE` and <https://www.gnu.org/licenses/gpl-3.0.txt>.

### Credits

- Feature and UX inspiration: [Notepad++](https://github.com/notepad-plus-plus/notepad-plus-plus) (GPL-3.0)
- GUI: [eframe / egui](https://github.com/emilk/egui)
- Syntax highlighting: [syntect](https://github.com/trishume/syntect)
- Fonts: Noto Sans SC, Cascadia Mono

Dc-Notepad is an independent implementation and is not affiliated with or endorsed by the Notepad++ project.
