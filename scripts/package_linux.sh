#!/usr/bin/env bash
# Dc-Notepad Linux packager.
# Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
# GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad
#
# Runs inside Linux (e.g. WSL Ubuntu 18.04 for glibc 2.27 compatibility) and
# writes the Linux artifacts to the release directory:
#   - Dc-Notepad_v<ver>_linux-x64.tar.gz   portable archive
#   - Dc-Notepad_v<ver>_linux-x64.deb      Debian/Ubuntu package
#
# Usage: bash scripts/package_linux.sh [project-root] [release-out-dir]

set -euo pipefail

ROOT="${1:-/root/dc-notepad}"
OUT="${2:-/mnt/e/AI/Qoder/Dc-Notepad/release}"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)
[ -n "$VERSION" ] || { echo "version not found in Cargo.toml" >&2; exit 1; }
NAME="Dc-Notepad_v${VERSION}"
PORTABLE="${NAME}_linux-x64"

export PATH="$HOME/.cargo/bin:$PATH"
cd "$ROOT"

echo "==> cargo build --release --locked"
cargo build --release --locked

BIN=target/release/dc-notepad
[ -x "$BIN" ] || { echo "release binary not found: $BIN" >&2; exit 1; }

echo "==> sanity checks"
file "$BIN"
if ldd "$BIN" | grep -q "not found"; then
    echo "missing shared libraries:" >&2
    ldd "$BIN" | grep "not found" >&2
    exit 1
fi

mkdir -p "$OUT"
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

echo "==> portable tar.gz"
mkdir -p "$STAGE/$PORTABLE"
cp "$BIN" "$STAGE/$PORTABLE/"
cp README.md LICENSE "$STAGE/$PORTABLE/"
(cd "$STAGE" && tar czf "$OUT/${PORTABLE}.tar.gz" "$PORTABLE")

echo "==> .deb package"
DEBROOT="$STAGE/deb"
mkdir -p "$DEBROOT/DEBIAN" \
         "$DEBROOT/usr/bin" \
         "$DEBROOT/usr/share/applications" \
         "$DEBROOT/usr/share/icons/hicolor/256x256/apps" \
         "$DEBROOT/usr/share/doc/dc-notepad"
install -m755 "$BIN" "$DEBROOT/usr/bin/dc-notepad"
install -m644 assets/icons/app_icon.png \
    "$DEBROOT/usr/share/icons/hicolor/256x256/apps/dc-notepad.png"
install -m644 README.md LICENSE "$DEBROOT/usr/share/doc/dc-notepad/"

cat > "$DEBROOT/usr/share/applications/dc-notepad.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Dc-Notepad
GenericName=Text Editor
GenericName[zh_CN]=文本编辑器
Comment=Notepad++ style text and source code editor written in Rust
Comment[zh_CN]=Notepad++ 风格的文本与源代码编辑器（Rust）
Exec=dc-notepad %F
Icon=dc-notepad
Terminal=false
Categories=Utility;TextEditor;Development;
MimeType=text/plain;
StartupWMClass=Dc-Notepad
EOF

INSTALLED_SIZE=$(du -sk "$DEBROOT" | cut -f1)
cat > "$DEBROOT/DEBIAN/control" <<EOF
Package: dc-notepad
Version: ${VERSION}
Section: editors
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_SIZE}
Depends: libc6 (>= 2.27), libx11-6, libxkbcommon0, libgl1, libegl1
Maintainer: 邓振华（邓草）
Homepage: http://d.5300.cn
Description: Dc-Notepad - Notepad++ style text editor (Rust)
 Dc-Notepad is a Notepad++ style text and source code editor written in
 Rust. Multi-tab editing, syntax highlighting, find/replace, macros,
 document map and six color themes. UI in Chinese and English.
EOF

dpkg-deb --build --root-owner-group "$DEBROOT" "$OUT/${NAME}_linux-x64.deb"

echo "==> done"
ls -l "$OUT" | grep -i linux || true
sha256sum "$OUT/${PORTABLE}.tar.gz" "$OUT/${NAME}_linux-x64.deb"
