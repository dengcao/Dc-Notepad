# Dc-Notepad v0.1.0 发布说明

- 发布日期：2026-12-27
- 项目主页：http://d.5300.cn
- 源码仓库：https://github.com/dengcao/Dc-Notepad ｜ https://gitee.com/dengzhenhua/Dc-Notepad
- 开源协议：GPL-3.0-or-later
- 包含平台：Windows x64（`x86_64-pc-windows-gnu`，Windows 10/11 64 位可直接运行）；Linux x64（Ubuntu 18.04 环境构建，glibc ≥ 2.27，兼容主流发行版）；macOS（x86_64 与 arm64，要求 macOS 10.13+，未签名）

## 发布文件

| 文件 | 大小 |
| --- | --- |
| `Dc-Notepad_v0.1.0_linux-x64.deb` | 12.5 MB |
| `Dc-Notepad_v0.1.0_linux-x64.tar.gz` | 17.0 MB |
| `Dc-Notepad_v0.1.0_macos-arm64.zip` | 15.0 MB |
| `Dc-Notepad_v0.1.0_macos-x64.zip` | 15.1 MB |
| `Dc-Notepad_v0.1.0_source.zip` | 11.5 MB |
| `Dc-Notepad_v0.1.0_windows-x64_portable.zip` | 14.8 MB |
| `Dc-Notepad_v0.1.0_windows-x64_setup.exe` | 29.5 MB |
| `Dc-Notepad_v0.1.0_windows-x64_standalone.exe` | 25.2 MB |

- `Dc-Notepad_v0.1.0_windows-x64_portable/`：Windows 绿色便携版（已解压，解压即用），包含 `dc-notepad.exe`、`README.md`、`LICENSE`。
- `Dc-Notepad_v0.1.0_windows-x64_portable.zip`：Windows 绿色便携版压缩包，适用于移动、拷贝与分发。
- `*_windows-x64_standalone.exe`：Windows 单文件版，仅一个可执行文件（字体、图标、配色主题均已内嵌）。
- `*_windows-x64_setup.exe`：Windows 安装程序（当前用户安装，创建开始菜单 / 桌面快捷方式，在任意文件（含代码、Markdown 等文本类型）的右键菜单添加「以 Dc-Notepad 编辑」，并登记卸载信息，见下文「安装程序」）。

- `*_linux-x64.tar.gz`：Linux 绿色便携版（解压后运行 `./dc-notepad`）。
- `*_linux-x64.deb`：Debian / Ubuntu 安装包（安装到 `/usr/bin/dc-notepad`，并登记桌面菜单与图标）。

- `*_macos-x64.zip`：macOS（Intel 芯片）应用包，内含 `Dc-Notepad.app`。
- `*_macos-arm64.zip`：macOS（Apple Silicon / M 系列芯片）应用包，内含 `Dc-Notepad.app`。

- `*_source.zip`：完整源代码包（不含 `target/` 与 `release/`），可在 Windows / Linux / macOS 上自行编译。
- `SHA256SUMS.txt`：以上文件的 SHA-256 校验值（`sha256sum -c SHA256SUMS.txt`）。

## 运行要求

- **Windows** 10 / 11 x64，免安装版无需额外运行库；首次运行会在 `%APPDATA%\Dc-Notepad` 保存配置、会话与备份，
  可通过环境变量 `DC_NOTEPAD_HOME` 指定其他数据目录。
- **Linux** x64，需要图形桌面（X11 或 Wayland）；常规桌面发行版自带的 libX11 / libxkbcommon / OpenGL（或 EGL）
  即可运行，`.deb` 已声明相应依赖。
- **macOS** 10.13 及以上；Intel 芯片用 `macos-x64`，Apple Silicon 用 `macos-arm64`。
- 支持命令行直接打开文件：`dc-notepad path/to/file.txt`，也支持把文件拖拽到窗口。

### Linux

```bash
# 方式一：.deb 安装（Debian / Ubuntu）
sudo apt install ./Dc-Notepad_v0.1.0_linux-x64.deb
dc-notepad                     # 或从应用菜单启动
sudo apt remove dc-notepad     # 卸载

# 方式二：绿色便携版
tar xzf Dc-Notepad_v0.1.0_linux-x64.tar.gz
cd Dc-Notepad_v0.1.0_linux-x64 && ./dc-notepad
```

### macOS

解压对应架构的 zip，将 `Dc-Notepad.app` 拖入「应用程序」文件夹。本构建未使用 Apple 开发者证书签名，
首次启动请按住 Control 点击（或右键）应用图标并选择「打开」；如仍被系统拦截，可执行：

```bash
xattr -cr /Applications/Dc-Notepad.app
```
## 安装程序

运行 `Dc-Notepad_v0.1.0_windows-x64_setup.exe` 即可安装（当前用户安装，默认目录
`%LOCALAPPDATA%\Programs\Dc-Notepad`，无需管理员权限）：

- 创建开始菜单快捷方式，可选创建桌面快捷方式；
- 在任意文件（`.txt`、`.md`、各类源代码与配置文件等）的右键菜单添加「以 Dc-Notepad 编辑」，选中后直接用 Dc-Notepad 打开；
- 登记「打开方式」列表；
- 在 Windows「设置 → 应用 → 应用和功能」中登记卸载信息（卸载程序为安装目录下的 `uninstall.exe`），
  卸载时一并移除快捷方式、右键菜单与登记项；
- 支持静默安装：`setup.exe --silent [--dir <安装目录>]`。

## v0.1.0 主要特性

- **Notepad++ 风格界面**：采用 Notepad++ 标准主题的 16×16 工具栏图标与按钮顺序（新建 / 打开 / 保存 /
  全部保存 / 关闭 / 全部关闭 / 打印 / 剪切 / 复制 / 粘贴 / 撤销 / 重做 / 查找 / 替换 / 放大 / 缩小 /
  同步滚动 / 自动换行 / 显示所有字符 / 缩进参考线 / 文档结构图 / 文档列表 / 函数列表 / 文件夹工作区 /
  文件监控 / 宏录制与播放），悬停与激活呈浅蓝高亮。
- **菜单栏**：文件 / 编辑 / 搜索 / 视图 / 编码 / 语言 / 设置 / 工具 / 宏 / 运行 / 插件 / 窗口 / ?，
  与 Notepad++ 一致；菜单选中项在左侧浅蓝底上以 `√`（开关项）/ `•`（单选互斥项）标示，不使用深色背景；
  界面语言在「设置 → 界面语言」中切换简体中文 / English。
- **应用图标与对话框**：绿色记事本风格图标（已嵌入可执行文件、安装程序、窗口与快捷方式）；设置、转到行、
  字数统计、关于、运行命令等弹出对话框均支持拖动标题栏移动。
- **视图增强**：显示所有字符（空格圆点、制表符箭头、CRLF / LF / CR 行尾标记）、缩进参考线、
  文档结构图（右侧缩略图，点击跳转）、同步滚动开关、文件监控（tail -f 自动重新载入）。
- **编辑能力**：多标签、语法高亮与括号匹配、查找替换、在文件中查找 / 替换、行操作、大小写与空白字符操作、
  书签、自动缩进、宏录制 / 播放 / 保存、字数统计、运行命令（F5，支持 Notepad++ 变量）。
- **插件**：内置「插件 → MIME Tools」，支持选区或全文的 Base64 编码 / 解码、URL 编码 / 解码。
- **打印**：工具栏打印按钮或 `Ctrl+P` 调用系统默认打印机。
- **其他**：6 套配色主题、会话恢复、未保存文档确认、最近文件、拖拽打开、命令行打开、Ctrl + 滚轮缩放。
