#!/usr/bin/env python3
"""Generate assets/icons/tawadu.ico (taskbar/exe icon) from the brand mark.

The brand mark is the arch (upper semicircle + verticals) over a dot — the
"niche". Geometry mirrors design/logo-mark.svg and crates/tawadu-app/src/tray.rs
(icon_rgba). Pure stdlib; no third-party assets, no licence entry needed.
"""
import math
import struct
import zlib

ACCENT = (0x2E, 0x5C, 0x4E)

def dist_to_segment(p, a, b):
    abx, aby = b[0] - a[0], b[1] - a[1]
    apx, apy = p[0] - a[0], p[1] - a[1]
    len_sq = abx * abx + aby * aby
    t = 0.0 if len_sq == 0.0 else max(0.0, min(1.0, (apx * abx + apy * aby) / len_sq))
    cx, cy = a[0] + t * abx, a[1] + t * aby
    return math.hypot(p[0] - cx, p[1] - cy)

def dist_to_arch(p):
    cx, cy = 32.0, 30.0
    dx, dy = p[0] - cx, p[1] - cy
    theta = math.atan2(dy, dx)
    theta_norm = theta + 2.0 * math.pi if theta < 0.0 else theta
    if math.pi <= theta_norm <= 2.0 * math.pi:
        arc_dist = abs(math.hypot(dx, dy) - 16.0)
    else:
        arc_dist = min(math.hypot(p[0] - 16.0, p[1] - 30.0),
                       math.hypot(p[0] - 48.0, p[1] - 30.0))
    return min(
        arc_dist,
        dist_to_segment(p, (16.0, 30.0), (16.0, 52.0)),
        dist_to_segment(p, (48.0, 30.0), (48.0, 52.0)),
        math.hypot(p[0] - 16.0, p[1] - 52.0),
        math.hypot(p[0] - 48.0, p[1] - 52.0),
    )

def render(size):
    rows = []
    for y in range(size):
        row = bytearray()
        for x in range(size):
            px = (x + 0.5) * 64.0 / size
            py = (y + 0.5) * 64.0 / size
            in_arch = dist_to_arch((px, py)) <= 2.25
            in_dot = math.hypot(px - 32.0, py - 45.0) <= 4.6
            if in_arch or in_dot:
                row.extend([ACCENT[0], ACCENT[1], ACCENT[2], 255])
            else:
                row.extend([0, 0, 0, 0])
        rows.append(row)
    return rows

def png(size, rgba_rows):
    # PNG with RGBA, filter type 0 per scanline.
    raw = bytearray()
    for row in rgba_rows:
        raw.append(0)
        raw.extend(row)
    def chunk(tag, data):
        c = tag + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", ihdr)
            + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
            + chunk(b"IEND", b""))

def ico(pngs):
    # pngs: list of (size, png_bytes)
    header = struct.pack("<HHH", 0, 1, len(pngs))
    entries = bytearray()
    data = bytearray()
    offset = 6 + 16 * len(pngs)
    for size, png_bytes in pngs:
        w = 0 if size == 256 else size
        h = 0 if size == 256 else size
        entries += struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(png_bytes), offset)
        data += png_bytes
        offset += len(png_bytes)
    return header + bytes(entries) + bytes(data)

if __name__ == "__main__":
    out_dir = "C:/Users/XBY/Projects/tawadu/assets/icons"
    pngs = []
    for size in (16, 32, 48, 256):
        pngs.append((size, png(size, render(size))))
        print(f"{size}px: {len(pngs[-1][1])} bytes")
    with open(f"{out_dir}/tawadu.ico", "wb") as f:
        f.write(ico(pngs))
    # 128px preview PNG for the README/preview
    with open(f"{out_dir}/tawadu-logo.png", "wb") as f:
        f.write(png(128, render(128)))
    print("wrote tawadu.ico + tawadu-logo.png")
