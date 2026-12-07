#!/usr/bin/env python3
"""Build icons/silverdict.ico from icons/programicon.png.

Windows picks an icon frame by pixel size, so the file carries every size the
shell asks for: 16/20/24/32/40/48/64 (100%-400% DPI tray and Explorer views),
plus 128 and 256. Small frames are stored as 32bpp BMP with an AND mask, which
renders crisp at 16px; 128 and 256 stay PNG to keep the file small.

Usage: python tools/make_icons.py [source.png] [output.ico]
"""

import io
import struct
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "icons" / "programicon.png"
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "icons" / "silverdict.ico"

BMP_SIZES = (16, 20, 24, 32, 40, 48, 64)
PNG_SIZES = (128, 256)


def bmp_frame(image: Image.Image) -> bytes:
    """A 32bpp icon frame: BITMAPINFOHEADER, BGRA pixels bottom-up, AND mask."""
    width, height = image.size
    pixels = image.load()
    header = struct.pack(
        "<IiiHHIIiiII", 40, width, height * 2, 1, 32, 0, width * height * 4, 0, 0, 0, 0
    )
    xor = bytearray()
    for y in range(height - 1, -1, -1):
        for x in range(width):
            r, g, b, a = pixels[x, y]
            xor += bytes((b, g, r, a))
    mask_row = ((width + 31) // 32) * 4
    mask = bytearray()
    for y in range(height - 1, -1, -1):
        row = bytearray(mask_row)
        for x in range(width):
            if pixels[x, y][3] == 0:
                row[x // 8] |= 0x80 >> (x % 8)
        mask += row
    return header + bytes(xor) + bytes(mask)


def png_frame(image: Image.Image) -> bytes:
    buffer = io.BytesIO()
    image.save(buffer, format="PNG", optimize=True)
    return buffer.getvalue()


def main() -> None:
    source = Image.open(SRC).convert("RGBA")
    frames = []
    for size in BMP_SIZES:
        frames.append((size, bmp_frame(source.resize((size, size), Image.LANCZOS))))
    for size in PNG_SIZES:
        frames.append((size, png_frame(source.resize((size, size), Image.LANCZOS))))

    offset = 6 + 16 * len(frames)
    directory = bytearray(struct.pack("<HHH", 0, 1, len(frames)))
    payload = bytearray()
    for size, data in frames:
        dimension = 0 if size >= 256 else size
        directory += struct.pack(
            "<BBBBHHII", dimension, dimension, 0, 0, 1, 32, len(data), offset
        )
        payload += data
        offset += len(data)

    OUT.write_bytes(bytes(directory + payload))
    print(f"{OUT}: {len(frames)} frames, {OUT.stat().st_size} bytes")


if __name__ == "__main__":
    main()
