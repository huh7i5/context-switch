"""Generate crisp Apple-style ContextSwitch icon assets (.ico and .png) using pure Python stdlib."""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

ASSETS_DIR = Path(__file__).resolve().parent / "assets"


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def _encode_rgba_png(width: int, height: int, rgba: bytearray) -> bytes:
    rows = bytearray()
    stride = width * 4
    for y in range(height):
        rows.append(0)  # filter type 0
        start = y * stride
        rows.extend(rgba[start : start + stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=9)
    return b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")


def _sd_rounded_rect(px: float, py: float, cx: float, cy: float, hw: float, hh: float, r: float) -> float:
    dx = abs(px - cx) - (hw - r)
    dy = abs(py - cy) - (hh - r)
    ox = max(dx, 0.0)
    oy = max(dy, 0.0)
    return math.hypot(ox, oy) + min(max(dx, dy), 0.0) - r


def _blend(dst: list[float], src: tuple[float, float, float, float]) -> None:
    sa = src[3]
    if sa <= 0.0:
        return
    inv = 1.0 - sa
    dst[0] = src[0] * sa + dst[0] * inv
    dst[1] = src[1] * sa + dst[1] * inv
    dst[2] = src[2] * sa + dst[2] * inv
    dst[3] = sa + dst[3] * inv


def _sample_pixel(nx: float, ny: float, px_size: float) -> tuple[int, int, int, int]:
    """Evaluate Apple-inspired layered context icon in normalized [0, 1] space."""
    aa = max(0.004, px_size * 1.15)

    def cov(sd: float) -> float:
        return max(0.0, min(1.0, 0.5 - sd / aa))

    col = [0.0, 0.0, 0.0, 0.0]

    # 1. Outer obsidian rounded square tile
    sd_tile = _sd_rounded_rect(nx, ny, 0.5, 0.5, 0.45, 0.45, 0.19)
    tile_alpha = cov(sd_tile)
    if tile_alpha <= 0.0:
        return (0, 0, 0, 0)

    # Subtle vertical obsidian gradient + top-left cool ambient highlight
    t = ny
    r_bg = (24.0 * (1.0 - t) + 14.0 * t) / 255.0
    g_bg = (26.0 * (1.0 - t) + 15.0 * t) / 255.0
    b_bg = (32.0 * (1.0 - t) + 19.0 * t) / 255.0
    glow = max(0.0, 1.0 - math.hypot(nx - 0.28, ny - 0.22) * 1.45)
    r_bg += 0.05 * glow
    g_bg += 0.09 * glow
    b_bg += 0.16 * glow
    _blend(col, (min(1.0, r_bg), min(1.0, g_bg), min(1.0, b_bg), tile_alpha))

    # Crisp hairline rim around tile
    rim_band = cov(abs(sd_tile + 0.008) - 0.008)
    if rim_band > 0.0:
        _blend(col, (1.0, 1.0, 1.0, 0.16 * rim_band * tile_alpha))

    # 2. Back interlocking context frame (muted frost)
    sd_back = _sd_rounded_rect(nx, ny, 0.405, 0.50, 0.195, 0.195, 0.062)
    sd_back_inner = _sd_rounded_rect(nx, ny, 0.405, 0.50, 0.158, 0.158, 0.036)
    back_ring = max(0.0, cov(sd_back) - cov(sd_back_inner))
    if back_ring > 0.0:
        _blend(col, (0.96, 0.96, 0.97, 0.84 * back_ring))

    # 3. Front interlocking context frame (frosted fill + crisp stroke)
    sd_front = _sd_rounded_rect(nx, ny, 0.595, 0.50, 0.195, 0.195, 0.062)
    sd_front_inner = _sd_rounded_rect(nx, ny, 0.595, 0.50, 0.158, 0.158, 0.036)
    front_fill = cov(sd_front)
    if front_fill > 0.0:
        _blend(col, (0.96, 0.97, 0.99, 0.16 * front_fill))
    front_ring = max(0.0, cov(sd_front) - cov(sd_front_inner))
    if front_ring > 0.0:
        _blend(col, (0.96, 0.96, 0.97, 0.96 * front_ring))

    # 4. Luminous status accents centered in front pane right pocket (Apple Blue + Apple Green)
    d_blue = math.hypot(nx - 0.672, ny - 0.442) - 0.038
    blue_cov = cov(d_blue)
    if blue_cov > 0.0:
        _blend(col, (10 / 255.0, 132 / 255.0, 255 / 255.0, blue_cov))

    d_green = math.hypot(nx - 0.672, ny - 0.558) - 0.038
    green_cov = cov(d_green)
    if green_cov > 0.0:
        _blend(col, (48 / 255.0, 209 / 255.0, 88 / 255.0, green_cov))

    return (
        max(0, min(255, int(round(col[0] * 255)))),
        max(0, min(255, int(round(col[1] * 255)))),
        max(0, min(255, int(round(col[2] * 255)))),
        max(0, min(255, int(round(col[3] * 255)))),
    )


def _render_rgba(size: int, supersample: int = 2) -> bytearray:
    buf = bytearray(size * size * 4)
    px_size = 1.0 / size
    ss = max(1, supersample)
    inv_n = 1.0 / (ss * ss)
    for y in range(size):
        for x in range(size):
            r_acc = g_acc = b_acc = a_acc = 0.0
            for sy in range(ss):
                for sx in range(ss):
                    nx = (x + (sx + 0.5) / ss) / size
                    ny = (y + (sy + 0.5) / ss) / size
                    r, g, b, a = _sample_pixel(nx, ny, px_size)
                    r_acc += r
                    g_acc += g
                    b_acc += b
                    a_acc += a
            idx = (y * size + x) * 4
            buf[idx] = int(round(r_acc * inv_n))
            buf[idx + 1] = int(round(g_acc * inv_n))
            buf[idx + 2] = int(round(b_acc * inv_n))
            buf[idx + 3] = int(round(a_acc * inv_n))
    return buf


def render_png(size: int, supersample: int = 2) -> bytes:
    return _encode_rgba_png(size, size, _render_rgba(size, supersample=supersample))


def _encode_ico_dib(size: int, rgba: bytearray) -> bytes:
    """Encode standard 32bpp bottom-up Windows ICO DIB + 1bpp AND mask for <=128px slots."""
    and_stride = ((size + 31) // 32) * 4
    xor_bytes = bytearray(size * size * 4)
    and_bytes = bytearray(and_stride * size)
    for y in range(size):
        src_y = size - 1 - y
        for x in range(size):
            si = (src_y * size + x) * 4
            di = (y * size + x) * 4
            r, g, b, a = rgba[si], rgba[si + 1], rgba[si + 2], rgba[si + 3]
            xor_bytes[di] = b
            xor_bytes[di + 1] = g
            xor_bytes[di + 2] = r
            xor_bytes[di + 3] = a
            if a == 0:
                and_bytes[y * and_stride + (x >> 3)] |= 0x80 >> (x & 7)
    header = struct.pack(
        "<IIIHHIIIIII",
        40,
        size,
        size * 2,
        1,
        32,
        0,
        len(xor_bytes),
        0,
        0,
        0,
        0,
    )
    return header + bytes(xor_bytes) + bytes(and_bytes)


def build_ico(sizes: tuple[int, ...] = (16, 32, 48, 64, 128, 256)) -> bytes:
    images: list[tuple[int, bytes]] = []
    for sz in sizes:
        rgba = _render_rgba(sz, supersample=3 if sz <= 64 else 2)
        payload_bytes = _encode_rgba_png(sz, sz, rgba) if sz >= 256 else _encode_ico_dib(sz, rgba)
        images.append((sz, payload_bytes))
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = bytearray()
    payload = bytearray()
    for sz, img_bytes in images:
        dim = 0 if sz >= 256 else sz
        entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(img_bytes), offset))
        payload.extend(img_bytes)
        offset += len(img_bytes)
    return header + bytes(entries) + bytes(payload)


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    ico_path = ASSETS_DIR / "context-switch.ico"
    png_path = ASSETS_DIR / "context-switch.png"
    ico_path.write_bytes(build_ico())
    png_path.write_bytes(render_png(256, supersample=2))
    print(f"Generated {ico_path} ({ico_path.stat().st_size} bytes)")
    print(f"Generated {png_path} ({png_path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
