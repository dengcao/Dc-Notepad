#!/usr/bin/env python3
"""Dc-Notepad macOS packager.

Assembles .app bundles from cross-compiled Mach-O binaries (built with
`cargo zigbuild --target x86_64-apple-darwin|aarch64-apple-darwin`) and writes
zip archives to ./release:
  - Dc-Notepad_v<ver>_macos-x64.zip    Intel Macs
  - Dc-Notepad_v<ver>_macos-arm64.zip  Apple Silicon Macs

Usage:
    py -3.12 scripts/package_macos.py [--only x64|arm64]

Binaries are read from target/<apple-triple>/release/dc-notepad.
The bundles are unsigned; first launch needs right-click Open or `xattr -cr`.
"""

from __future__ import annotations

import argparse
import shutil
import stat
import zipfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
RELEASE = ROOT / "release"
BUNDLE_ROOT = ROOT / "target" / "macos"

TARGETS = {
    "x64": "x86_64-apple-darwin",
    "arm64": "aarch64-apple-darwin",
}

INFO_PLIST = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>zh_CN</string>
    <key>CFBundleExecutable</key>
    <string>dc-notepad</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>cn.d5300.dcnotepad</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Dc-Notepad</string>
    <key>CFBundleDisplayName</key>
    <string>Dc-Notepad</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.13</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.developer-tools</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>Copyright © 邓振华（邓草）. GPL-3.0-or-later. http://d.5300.cn</string>
</dict>
</plist>
"""


def cargo_version() -> str:
    for line in (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("version ="):
            return line.split('"')[1]
    raise SystemExit("version not found in Cargo.toml")


def make_icns(dest: Path) -> None:
    src = Image.open(ROOT / "assets" / "icons" / "app_icon.png").convert("RGBA")
    dest.parent.mkdir(parents=True, exist_ok=True)
    src.save(
        dest,
        format="ICNS",
        sizes=[(16, 16), (32, 32), (64, 64), (128, 128), (256, 256), (512, 512), (1024, 1024)],
    )


def build_bundle(arch: str, triple: str, version: str) -> Path:
    binary = ROOT / "target" / triple / "release" / "dc-notepad"
    if not binary.is_file():
        raise SystemExit(f"binary not found (build first with cargo zigbuild): {binary}")

    app = BUNDLE_ROOT / arch / "Dc-Notepad.app"
    if app.exists():
        shutil.rmtree(app)
    macos_dir = app / "Contents" / "MacOS"
    res_dir = app / "Contents" / "Resources"
    macos_dir.mkdir(parents=True)
    res_dir.mkdir(parents=True)

    shutil.copy2(binary, macos_dir / "dc-notepad")
    (macos_dir / "dc-notepad").chmod(0o755)
    make_icns(res_dir / "AppIcon.icns")
    (app / "Contents" / "Info.plist").write_text(
        INFO_PLIST.format(version=version), encoding="utf-8"
    )
    (app / "Contents" / "PkgInfo").write_text("APPL????", encoding="ascii")
    return app


def zip_app(app: Path, zip_path: Path) -> None:
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        root = app.parent
        for path in sorted(app.rglob("*")):
            arc = path.relative_to(root).as_posix()
            if path.is_dir():
                continue
            info = zipfile.ZipInfo(arc)
            executable = path.suffix == "" and path.parent.name == "MacOS"
            mode = 0o755 if executable else 0o644
            info.external_attr = (stat.S_IFREG | mode) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            zf.writestr(info, path.read_bytes())


def main() -> None:
    parser = argparse.ArgumentParser(description="Package Dc-Notepad .app bundles")
    parser.add_argument("--only", choices=sorted(TARGETS), help="build only one architecture")
    args = parser.parse_args()

    version = cargo_version()
    name = f"Dc-Notepad_v{version}"
    RELEASE.mkdir(parents=True, exist_ok=True)

    for arch, triple in TARGETS.items():
        if args.only and arch != args.only:
            continue
        print(f"==> bundling macOS {arch}")
        app = build_bundle(arch, triple, version)
        zip_path = RELEASE / f"{name}_macos-{arch}.zip"
        zip_app(app, zip_path)
        print(f"    {zip_path.name}  {zip_path.stat().st_size / (1024 * 1024):.1f} MB")


if __name__ == "__main__":
    main()
