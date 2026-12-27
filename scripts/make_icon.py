#!/usr/bin/env python3
"""Dc-Notepad icon generator.

Draws the notepad app icon at high resolution and exports:
  assets/icons/app_icon.png       256x256 master
  assets/icons/app_icon_64.rgba   raw RGBA for the runtime window icon
  assets/app.ico                  multi-size Windows icon
  assets/app.res                  compiled resource (RT_ICON + RT_GROUP_ICON)
  assets/app_res.o                COFF object with the .rsrc section (linked)

Usage:
    python scripts/make_icon.py            # export final assets
    python scripts/make_icon.py preview    # write preview PNGs to target/
"""

from __future__ import annotations

import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SIZES = [256, 128, 64, 48, 40, 32, 24, 20, 16]

PAPER = (255, 255, 255)
PAPER_BOTTOM = (235, 241, 249)
EDGE = (196, 206, 220)
BACK = (214, 223, 236)
BACK_EDGE = (176, 189, 207)
LINE = (176, 196, 222)
MARGIN = (231, 128, 147)
RING_DARK = (108, 118, 132)
RING_LIGHT = (226, 231, 238)
RING_EDGE = (84, 94, 108)
SHADOW = (23, 43, 77)


def vgrad(size: tuple[int, int], top: tuple, bottom: tuple) -> Image.Image:
    w, h = size
    grad = Image.new("RGB", (1, h))
    px = grad.load()
    for y in range(h):
        t = y / max(1, h - 1)
        px[0, y] = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
    return grad.resize((w, h))


def draw_icon(size: int, detailed: bool) -> Image.Image:
    """Render the notepad icon at `size` px with 4x supersampling."""
    ss = 4
    s = size * ss
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))

    def u(v: float) -> int:
        return round(v * s)

    d = ImageDraw.Draw(img)

    # --- soft drop shadow
    shadow = Image.new("L", (s, s), 0)
    sd = ImageDraw.Draw(shadow)
    pad = u(0.08)
    sd.rounded_rectangle(
        [pad + u(0.010), pad + u(0.040), s - pad + u(0.010), s - pad + u(0.040)],
        radius=u(0.090),
        fill=140,
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(u(0.032)))
    img.paste(Image.new("RGBA", (s, s), SHADOW + (255,)), (0, 0), shadow)

    # --- page geometry
    px0, py0 = u(0.080), u(0.080)
    px1, py1 = s - u(0.080), s - u(0.085)
    radius = u(0.075)
    fold = u(0.235) if detailed else 0  # folded bottom-right corner

    paper_mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(paper_mask).rounded_rectangle(
        [px0, py0, px1, py1], radius=radius, fill=255
    )
    img.paste(vgrad((s, s), PAPER, PAPER_BOTTOM), (0, 0), paper_mask)

    # --- folded corner: shade the turned-up triangle and crease it
    if fold:
        tri_mask = Image.new("L", (s, s), 0)
        ImageDraw.Draw(tri_mask).polygon(
            [(px1 - fold, py1), (px1, py1 - fold), (px1, py1)], fill=255
        )
        tri_mask = Image.composite(tri_mask, Image.new("L", (s, s), 0), paper_mask)
        img.paste(Image.new("RGBA", (s, s), (219, 229, 243, 255)), (0, 0), tri_mask)
        d.line(
            [(px1 - fold, py1 - u(0.002)), (px1 - u(0.002), py1 - fold)],
            fill=EDGE,
            width=max(1, u(0.0060)),
        )

    # page outline (on top of band so the rounded corners stay crisp)
    d.rounded_rectangle(
        [px0, py0, px1, py1], radius=radius, outline=EDGE, width=max(1, u(0.0055))
    )

    # --- blue binding band at the top of the page
    band_h = u(0.135 if detailed else 0.150)
    band_mask = Image.new("L", (s, s), 0)
    bm = ImageDraw.Draw(band_mask)
    bm.rounded_rectangle([px0, py0, px1, py0 + band_h], radius=radius, fill=255)
    bm.rectangle([px0, py0 + band_h - radius, px1, py0 + band_h], fill=255)
    img.paste(vgrad((s, s), (64, 120, 235), (28, 78, 190)), (0, 0), band_mask)
    d.line(
        [(px0 + u(0.002), py0 + band_h), (px1 - u(0.002), py0 + band_h)],
        fill=(23, 63, 158),
        width=max(1, u(0.004)),
    )

    # punched holes on the band
    holes = 5 if detailed else 4
    hy = py0 + band_h * 0.52
    hx0 = px0 + (px1 - px0) * 0.14
    hx1 = px1 - (px1 - px0) * 0.14
    hr = u(0.030 if detailed else 0.036)
    for i in range(holes):
        cx = hx0 + (hx1 - hx0) * i / (holes - 1)
        d.ellipse([cx - hr, hy - hr, cx + hr, hy + hr], fill=(250, 252, 255, 255))
        d.ellipse([cx - hr, hy - hr, cx + hr, hy + hr], outline=(24, 70, 170, 120), width=max(1, u(0.004)))

    # --- ruled lines + red margin
    left = u(0.160)
    right = px1 - u(0.050)
    top = py0 + band_h + u(0.115)
    bottom = py1 - u(0.095)
    rows = 6 if detailed else 4
    lw = max(2, u(0.0085))
    for i in range(rows):
        y = top + (bottom - top) * i / (rows - 1)
        x_end = right - (fold * 1.2 if (fold and i == rows - 1) else 0)
        d.line([left, y, x_end, y], fill=(168, 192, 224), width=lw)
    mw = max(2, u(0.0075))
    mx = u(0.225)
    d.line([mx, top - u(0.030), mx, bottom + u(0.030)], fill=(234, 130, 150), width=mw)

    return img.resize((size, size), Image.LANCZOS)


def render(size: int) -> Image.Image:
    return draw_icon(size, detailed=size >= 48)


def frame_blob(im: Image.Image) -> bytes:
    """Icon frame payload: PNG for 256px, uncompressed 32bpp DIB below."""
    import io

    w, h = im.size
    if w >= 256:
        buf = io.BytesIO()
        im.save(buf, "PNG")
        return buf.getvalue()
    hdr = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, w * h * 4, 0, 0, 0, 0)
    px = im.load()
    rows = bytearray()
    for y in range(h - 1, -1, -1):
        for x in range(w):
            r, g, b, a = px[x, y]
            rows += bytes((b, g, r, a))
    mask_stride = ((w + 31) // 32) * 4
    return hdr + bytes(rows) + b"\0" * (mask_stride * h)


def export(design_dir: Path) -> None:
    design_dir.mkdir(parents=True, exist_ok=True)
    frames: list[tuple[int, bytes]] = []
    for sz in SIZES:
        frames.append((sz, frame_blob(render(sz))))

    png_path = ASSETS / "icons" / "app_icon.png"
    png_path.parent.mkdir(parents=True, exist_ok=True)
    render(256).save(png_path, "PNG")

    rgba = render(64).tobytes()
    (ASSETS / "icons" / "app_icon_64.rgba").write_bytes(rgba)

    # --- .ico (DIB frames, PNG for 256)
    ico = bytearray()
    ico += struct.pack("<HHH", 0, 1, len(frames))
    offset = 6 + 16 * len(frames)
    for sz, blob in frames:
        b = 0 if sz >= 256 else sz
        ico += struct.pack("<BBBBHHII", b, b, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    for _, blob in frames:
        ico += blob
    (ASSETS / "app.ico").write_bytes(bytes(ico))

    # --- .res: 32-byte null-resource signature, then RT_ICON blocks +
    # RT_GROUP_ICON, each with dataSize/headerSize(0x20)/ids/res_info header.
    res = bytearray(
        bytes([0, 0, 0, 0, 0x20, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0])
        + bytes(16)
    )
    for i, (_, blob) in enumerate(frames, start=1):
        res += res_entry(3, i, blob)  # RT_ICON
    grp = struct.pack("<HHH", 0, 1, len(frames))
    for i, (sz, blob) in enumerate(frames, start=1):
        b = 0 if sz >= 256 else sz
        grp += struct.pack("<BBBBHHIH", b, b, 0, 0, 1, 32, len(blob), i)
    res += res_entry(14, 1, grp)  # RT_GROUP_ICON
    (ASSETS / "app.res").write_bytes(bytes(res))

    resources = [(3, i, blob) for i, (_, blob) in enumerate(frames, start=1)]
    resources.append((14, 1, grp))
    (ASSETS / "app_res.o").write_bytes(rsrc_coff(resources))
    print("exported", png_path, "app.ico", "app.res", "app_res.o")


def res_entry(rtype: int, name: int, data: bytes) -> bytes:
    header = struct.pack("<II", len(data), 0x20)
    header += struct.pack("<HHHH", 0xFFFF, rtype, 0xFFFF, name)
    header += struct.pack("<IHHII", 0, 0x0030, 0x0409, 0, 0)
    entry = bytearray(header) + data
    while len(entry) % 4:
        entry += b"\0"
    return bytes(entry)


def rsrc_coff(resources: list[tuple[int, int, bytes]]) -> bytes:
    """COFF object with a .rsrc section, like windres emits (ADDR32NB relocs
    on every IMAGE_RESOURCE_DATA_ENTRY.OffsetToData field)."""
    types: dict[int, list[tuple[int, bytes]]] = {}
    for rtype, name, data in resources:
        types.setdefault(rtype, []).append((name, data))

    off = 16 + 8 * len(types)
    type_dirs: dict[int, int] = {}
    for t in sorted(types):
        type_dirs[t] = off
        off += 16 + 8 * len(types[t])
    name_dirs: dict[tuple[int, int], int] = {}
    for t in sorted(types):
        for n, _ in sorted(types[t]):
            name_dirs[(t, n)] = off
            off += 16 + 8
    data_entries: dict[tuple[int, int], int] = {}
    for t in sorted(types):
        for n, _ in sorted(types[t]):
            data_entries[(t, n)] = off
            off += 16
    blob_offsets: dict[tuple[int, int], int] = {}
    for t in sorted(types):
        for n, blob in sorted(types[t]):
            off = (off + 3) & ~3
            blob_offsets[(t, n)] = off
            off += len(blob)
    total = (off + 3) & ~3

    sec = bytearray(total)
    struct.pack_into("<IIHHHH", sec, 0, 0, 0, 0, 0, 0, len(types))
    for i, t in enumerate(sorted(types)):
        struct.pack_into("<II", sec, 16 + 8 * i, t, 0x80000000 | type_dirs[t])
    for t in sorted(types):
        base = type_dirs[t]
        struct.pack_into("<IIHHHH", sec, base, 0, 0, 0, 0, 0, len(types[t]))
        for j, (n, _) in enumerate(sorted(types[t])):
            struct.pack_into("<II", sec, base + 16 + 8 * j,
                             n, 0x80000000 | name_dirs[(t, n)])
    for t in sorted(types):
        for n, _ in sorted(types[t]):
            base = name_dirs[(t, n)]
            struct.pack_into("<IIHHHH", sec, base, 0, 0, 0, 0, 0, 1)
            struct.pack_into("<II", sec, base + 16, 1033,
                             data_entries[(t, n)])
    reloc_offsets = []
    for t in sorted(types):
        for n, blob in sorted(types[t]):
            de = data_entries[(t, n)]
            struct.pack_into("<IIII", sec, de, blob_offsets[(t, n)],
                             len(blob), 0, 0)
            reloc_offsets.append(de)
            sec[blob_offsets[(t, n)]:blob_offsets[(t, n)] + len(blob)] = blob

    sym_index = 0
    n_reloc = len(reloc_offsets)
    raw_ptr = 20 + 40
    reloc_ptr = raw_ptr + total
    sym_ptr = reloc_ptr + 10 * n_reloc
    out = bytearray()
    out += struct.pack("<HHIIIHH", 0x8664, 1, 0, sym_ptr, 1, 0, 0)
    out += struct.pack("<8sIIIIIIHHI", b".rsrc", 0, 0, total, raw_ptr,
                       reloc_ptr, 0, n_reloc, 0, 0x40000040)
    out += sec
    for r in reloc_offsets:
        out += struct.pack("<IIH", r, sym_index, 0x0003)  # ADDR32NB
    out += struct.pack("<8sIhHBB", b".rsrc", 0, 1, 0, 3, 0)
    out += struct.pack("<I", 0)
    return bytes(out)


def preview() -> None:
    out = ROOT / "target"
    out.mkdir(exist_ok=True)
    for sz in (256, 32, 16):
        im = render(sz)
        im.save(out / f"_icon_new_{sz}.png", "PNG")
        im.resize((sz * 4, sz * 4), Image.NEAREST).save(out / f"_icon_new_{sz}_zoom.png", "PNG")
    grid = Image.new("RGBA", (256 * 2 + 60, 300), (246, 246, 246, 255))
    for i, sz in enumerate((32, 24, 20, 16)):
        im = render(sz)
        grid.alpha_composite(im, (10 + i * 60, 10))
        grid.alpha_composite(im.resize((sz * 2, sz * 2), Image.NEAREST), (10 + i * 60, 90))
    grid.alpha_composite(render(256), (280, 20))
    grid.save(out / "_icon_new_grid.png", "PNG")
    print("previews written to", out)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "preview":
        preview()
    else:
        export(ASSETS)
