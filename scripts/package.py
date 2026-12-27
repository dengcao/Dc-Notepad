#!/usr/bin/env python3
"""Dc-Notepad release packager.

Builds the optimized binary and writes all distribution packages to ./release:
  - <name>_windows-x64_portable/      extracted, run-ready folder
  - <name>_windows-x64_portable.zip   portable edition archive
  - <name>_windows-x64_standalone.exe single-file edition
  - <name>_windows-x64_setup.exe      Windows installer (per-user install + right-click menu)
  - <name>_source.zip                 source code archive
  - SHA256SUMS.txt                    checksums of all archives
  - RELEASE_NOTES.md                  release notes

Usage:
    python scripts/package.py
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import subprocess
import zipfile
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ARCH = "windows-x64"
SKIP_SOURCE_DIRS = {"target", "release", ".git", "__pycache__", ".idea", ".vscode", "payload"}


def cargo_version() -> str:
    for line in (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("version ="):
            return line.split('"')[1]
    raise SystemExit("version not found in Cargo.toml")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def human_size(path: Path) -> str:
    size = path.stat().st_size
    if size >= 1024 * 1024:
        return f"{size / (1024 * 1024):.1f} MB"
    return f"{size / 1024:.1f} KB"


def zip_folder(zf: zipfile.ZipFile, folder: Path, arc_root: str) -> None:
    for path in sorted(folder.rglob("*")):
        if path.is_file():
            arc = path.relative_to(folder).as_posix()
            zf.write(path, f"{arc_root}/{arc}")


def build_release() -> Path:
    print("==> cargo build --release --locked")
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    exe_name = "dc-notepad.exe" if os.name == "nt" else "dc-notepad"
    exe = ROOT / "target" / "release" / exe_name
    if not exe.is_file():
        raise SystemExit(f"release binary not found: {exe}")
    return exe


def build_installer(exe: Path) -> Path:
    payload = ROOT / "installer" / "payload"
    payload.mkdir(parents=True, exist_ok=True)
    print("==> staging installer payload")
    for src, name in ((exe, "dc-notepad.exe"), (ROOT / "README.md", "README.md"), (ROOT / "LICENSE", "LICENSE")):
        shutil.copy2(src, payload / name)
    print("==> cargo build --release --locked --manifest-path installer/Cargo.toml")
    subprocess.run(
        [
            "cargo",
            "build",
            "--release",
            "--locked",
            "--manifest-path",
            str(ROOT / "installer" / "Cargo.toml"),
            "--target-dir",
            str(ROOT / "target"),
        ],
        cwd=ROOT,
        check=True,
    )
    installer = ROOT / "target" / "release" / "dc-notepad-installer.exe"
    if not installer.is_file():
        raise SystemExit(f"installer binary not found: {installer}")
    return installer


def collect_artifacts(release_dir: Path) -> list[Path]:
    skip = {"SHA256SUMS.txt", "RELEASE_NOTES.md"}
    return sorted(
        (p for p in release_dir.iterdir() if p.is_file() and p.name not in skip),
        key=lambda p: p.name,
    )


def write_notes(release_dir: Path, version: str, artifacts: list[Path]) -> None:
    name = f"Dc-Notepad_v{version}"
    names = {p.name for p in artifacts}
    portable_folder = f"{name}_windows-x64_portable"
    has_win = any("windows-x64" in n for n in names)
    has_linux_tar = f"{name}_linux-x64.tar.gz" in names
    has_linux_deb = f"{name}_linux-x64.deb" in names
    has_mac = any("macos-" in n for n in names)

    rows = "\n".join(f"| `{p.name}` | {human_size(p)} |" for p in artifacts)

    platforms = []
    if has_win:
        platforms.append("Windows x64（`x86_64-pc-windows-gnu`，Windows 10/11 64 位可直接运行）")
    if has_linux_tar or has_linux_deb:
        platforms.append("Linux x64（Ubuntu 18.04 环境构建，glibc ≥ 2.27，兼容主流发行版）")
    if has_mac:
        platforms.append("macOS（x86_64 与 arm64，要求 macOS 10.13+，未签名）")
    platform_line = "；".join(platforms) if platforms else "无"

    files_section = ""
    if has_win:
        files_section += f"""
- `{portable_folder}/`：Windows 绿色便携版（已解压，解压即用），包含 `dc-notepad.exe`、`README.md`、`LICENSE`。
- `{portable_folder}.zip`：Windows 绿色便携版压缩包，适用于移动、拷贝与分发。
- `*_windows-x64_standalone.exe`：Windows 单文件版，仅一个可执行文件（字体、图标、配色主题均已内嵌）。
- `*_windows-x64_setup.exe`：Windows 安装程序（当前用户安装，创建开始菜单 / 桌面快捷方式，在任意文件（含代码、Markdown 等文本类型）的右键菜单添加「以 Dc-Notepad 编辑」，并登记卸载信息，见下文「安装程序」）。
"""
    if has_linux_tar or has_linux_deb:
        files_section += """
- `*_linux-x64.tar.gz`：Linux 绿色便携版（解压后运行 `./dc-notepad`）。
- `*_linux-x64.deb`：Debian / Ubuntu 安装包（安装到 `/usr/bin/dc-notepad`，并登记桌面菜单与图标）。
"""
    if has_mac:
        files_section += """
- `*_macos-x64.zip`：macOS（Intel 芯片）应用包，内含 `Dc-Notepad.app`。
- `*_macos-arm64.zip`：macOS（Apple Silicon / M 系列芯片）应用包，内含 `Dc-Notepad.app`。
"""
    files_section += """
- `*_source.zip`：完整源代码包（不含 `target/` 与 `release/`），可在 Windows / Linux / macOS 上自行编译。
- `SHA256SUMS.txt`：以上文件的 SHA-256 校验值（`sha256sum -c SHA256SUMS.txt`）。
"""

    install_section = ""
    if has_linux_deb:
        install_section += f"""
### Linux

```bash
# 方式一：.deb 安装（Debian / Ubuntu）
sudo apt install ./{name}_linux-x64.deb
dc-notepad                     # 或从应用菜单启动
sudo apt remove dc-notepad     # 卸载

# 方式二：绿色便携版
tar xzf {name}_linux-x64.tar.gz
cd {name}_linux-x64 && ./dc-notepad
```
"""
    if has_mac:
        install_section += """
### macOS

解压对应架构的 zip，将 `Dc-Notepad.app` 拖入「应用程序」文件夹。本构建未使用 Apple 开发者证书签名，
首次启动请按住 Control 点击（或右键）应用图标并选择「打开」；如仍被系统拦截，可执行：

```bash
xattr -cr /Applications/Dc-Notepad.app
```
"""

    win_installer = ""
    if has_win:
        win_installer = f"""## 安装程序

运行 `Dc-Notepad_v{version}_windows-x64_setup.exe` 即可安装（当前用户安装，默认目录
`%LOCALAPPDATA%\\Programs\\Dc-Notepad`，无需管理员权限）：

- 创建开始菜单快捷方式，可选创建桌面快捷方式；
- 在任意文件（`.txt`、`.md`、各类源代码与配置文件等）的右键菜单添加「以 Dc-Notepad 编辑」，选中后直接用 Dc-Notepad 打开；
- 登记「打开方式」列表；
- 在 Windows「设置 → 应用 → 应用和功能」中登记卸载信息（卸载程序为安装目录下的 `uninstall.exe`），
  卸载时一并移除快捷方式、右键菜单与登记项；
- 支持静默安装：`setup.exe --silent [--dir <安装目录>]`。

"""

    win_req = ""
    if has_win:
        win_req = """- **Windows** 10 / 11 x64，免安装版无需额外运行库；首次运行会在 `%APPDATA%\\Dc-Notepad` 保存配置、会话与备份，
  可通过环境变量 `DC_NOTEPAD_HOME` 指定其他数据目录。
"""

    linux_req = ""
    if has_linux_tar or has_linux_deb:
        linux_req = """- **Linux** x64，需要图形桌面（X11 或 Wayland）；常规桌面发行版自带的 libX11 / libxkbcommon / OpenGL（或 EGL）
  即可运行，`.deb` 已声明相应依赖。
"""

    mac_req = ""
    if has_mac:
        mac_req = """- **macOS** 10.13 及以上；Intel 芯片用 `macos-x64`，Apple Silicon 用 `macos-arm64`。
"""

    other_section = ""
    missing = []
    if not has_win:
        missing.append("Windows")
    if not (has_linux_tar or has_linux_deb):
        missing.append("Linux")
    if not has_mac:
        missing.append("macOS")
    if missing:
        other_section = f"""
## 其他平台

本次 `./release` 中未包含 {"、".join(missing)} 版本，可用同一份源码构建（`*_source.zip` 或仓库源码）：

```bash
cargo build --release --locked
# 可执行文件：target/release/dc-notepad
```

Linux 构建需安装开发库（Debian/Ubuntu：`pkg-config libx11-dev libxkbcommon-dev libegl1-mesa-dev
libgl1-mesa-dev`）。macOS 直接使用系统框架即可。
"""

    notes = f"""# Dc-Notepad v{version} 发布说明

- 发布日期：{date.today().isoformat()}
- 项目主页：http://d.5300.cn
- 源码仓库：https://github.com/dengcao/Dc-Notepad ｜ https://gitee.com/dengzhenhua/Dc-Notepad
- 开源协议：GPL-3.0-or-later
- 包含平台：{platform_line}

## 发布文件

| 文件 | 大小 |
| --- | --- |
{rows}
{files_section}
## 运行要求

{win_req}{linux_req}{mac_req}- 支持命令行直接打开文件：`dc-notepad path/to/file.txt`，也支持把文件拖拽到窗口。
{install_section}{win_installer}## v{version} 主要特性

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
{other_section}"""
    (release_dir / "RELEASE_NOTES.md").write_text(notes, encoding="utf-8")


def write_checksums(release_dir: Path, artifacts: list[Path]) -> None:
    sums = "\n".join(f"{sha256(p)}  {p.name}" for p in artifacts)
    (release_dir / "SHA256SUMS.txt").write_bytes((sums + "\n").encode("utf-8"))


def print_listing(release_dir: Path) -> None:
    print("\n==> release artifacts:")
    for p in sorted(release_dir.iterdir()):
        if p.is_file():
            print(f"    {p.name:58} {human_size(p)}")
        else:
            print(f"    {p.name}/")


def write_source_zip(version: str, release_dir: Path) -> Path:
    source_zip = release_dir / f"Dc-Notepad_v{version}_source.zip"
    src_root = f"Dc-Notepad-{version}"
    with zipfile.ZipFile(source_zip, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for path in sorted(ROOT.rglob("*")):
            rel = path.relative_to(ROOT)
            if any(part in SKIP_SOURCE_DIRS for part in rel.parts):
                continue
            if path.is_file() and path.suffix not in {".pyc"}:
                zf.write(path, f"{src_root}/{rel.as_posix()}")
    return source_zip


def refresh_portable_docs(version: str, release_dir: Path) -> None:
    portable_dir = release_dir / f"Dc-Notepad_v{version}_{ARCH}_portable"
    if not portable_dir.is_dir():
        return
    for name in ("README.md", "LICENSE"):
        shutil.copy2(ROOT / name, portable_dir / name)
    zip_path = portable_dir.parent / f"{portable_dir.name}.zip"
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zip_folder(zf, portable_dir, portable_dir.name)


def main() -> None:
    parser = argparse.ArgumentParser(description="Dc-Notepad release packager")
    parser.add_argument(
        "--finalize",
        action="store_true",
        help="with existing release files: refresh source archive and portable docs, "
        "then recompute SHA256SUMS.txt and RELEASE_NOTES.md",
    )
    args = parser.parse_args()

    version = cargo_version()
    name = f"Dc-Notepad_v{version}"
    release_dir = ROOT / "release"

    if args.finalize:
        if not release_dir.is_dir():
            raise SystemExit("release/ not found; build the platform packages first")
        write_source_zip(version, release_dir)
        refresh_portable_docs(version, release_dir)
        artifacts = collect_artifacts(release_dir)
        write_checksums(release_dir, artifacts)
        write_notes(release_dir, version, artifacts)
        print_listing(release_dir)
        print("done.")
        return

    if release_dir.exists():
        shutil.rmtree(release_dir)
    release_dir.mkdir(parents=True)

    exe = build_release()
    exe_name = exe.name
    installer_exe = build_installer(exe)

    portable_name = f"{name}_{ARCH}_portable"
    portable_dir = release_dir / portable_name
    portable_dir.mkdir()
    shutil.copy2(exe, portable_dir / exe_name)
    shutil.copy2(ROOT / "README.md", portable_dir / "README.md")
    shutil.copy2(ROOT / "LICENSE", portable_dir / "LICENSE")

    portable_zip = release_dir / f"{portable_name}.zip"
    with zipfile.ZipFile(portable_zip, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zip_folder(zf, portable_dir, portable_name)

    standalone = release_dir / f"{name}_{ARCH}_standalone.exe"
    shutil.copy2(exe, standalone)

    setup = release_dir / f"{name}_{ARCH}_setup.exe"
    shutil.copy2(installer_exe, setup)

    source_zip = write_source_zip(version, release_dir)

    artifacts = collect_artifacts(release_dir)
    write_checksums(release_dir, artifacts)
    write_notes(release_dir, version, artifacts)

    print_listing(release_dir)
    print("done.")


if __name__ == "__main__":
    main()
