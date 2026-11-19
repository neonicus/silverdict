#!/usr/bin/env python3
"""Generates the mindict sample StarDict dictionary in examples/mindict/.

Files produced: mindict.ifo, mindict.idx, mindict.dict, res.zip (star.png + beep.wav).
Articles are simple definitions with one embedded image and one audio link
(gdau://beep.wav) so the full render pipeline is exercised.
"""
import io
import json
import struct
import wave
import zipfile
import math
import os

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "examples", "mindict")
os.makedirs(OUT, exist_ok=True)

WORDS = [
    ("hello", "interjection", "Used when meeting someone or attracting attention."),
    ("world", "noun", "The planet we live on; the whole of human society."),
    ("dictionary", "noun", "A book or electronic resource listing words and their meanings."),
    ("language", "noun", "A system of communication using words and sounds."),
    ("rust", "noun", "A brownish coating formed on iron by oxidation. A systems programming language."),
    ("silver", "noun", "A shiny grey-white metal, symbol Ag."),
    ("gold", "noun", "A precious yellow metal, symbol Au."),
    ("code", "noun", "Systematic instructions; a bunch of symbols representing letters or numbers."),
    ("program", "noun", "A set of instructions that a computer carries out."),
    ("freedom", "noun", "The power or right to act, speak, or think as one wants."),
]

articles = []
offsets = []
pos = 0
dict_data = io.BytesIO()
for word, pos_, definition in WORDS:
    html = (
        f'<div class="xdxf_k">{word}</div> '
        f"<b>{pos_}</b><br>{definition}<br>"
        f'<a href="gdau://beep.wav">&#9654; {word}.wav</a><br>'
        f'<img src="bres://star.png" alt="star" width="64" height="64">'
    )
    body = html.encode("utf-8")
    offsets.append(pos)
    articles.append((word, body))
    dict_data.write(body)
    pos += len(body)

dict_bytes = dict_data.getvalue()

idx_bytes = io.BytesIO()
for word, (off, body) in zip([w for w, _, _ in WORDS], zip(offsets, [a[1] for a in articles])):
    idx_bytes.write(word.encode("utf-8") + b"\x00")
    idx_bytes.write(struct.pack(">I", off))
    idx_bytes.write(struct.pack(">I", len(body)))

ifo = f"""StarDict's dict ifo file
version=2.4.2
wordcount={len(WORDS)}
synwordcount=0
idxfilesize={idx_bytes.getbuffer().nbytes}
sametypesequence=h
bookname=Mindict (SilverDict sample)
author=SilverDict
date=2026-11-19
website=https://github.com/goldendict/goldendict
"""
with open(os.path.join(OUT, "mindict.ifo"), "w", encoding="utf-8") as f:
    f.write(ifo)
with open(os.path.join(OUT, "mindict.idx"), "wb") as f:
    f.write(idx_bytes.getvalue())
with open(os.path.join(OUT, "mindict.dict"), "wb") as f:
    f.write(dict_bytes)

# res.zip: star.png (small drawn star) + beep.wav (440 Hz, 0.4 s)
png_io = io.BytesIO()
try:
    from PIL import Image, ImageDraw

    img = Image.new("RGBA", (96, 96), (255, 255, 255, 0))
    draw = ImageDraw.Draw(img)
    points = []
    for i in range(10):
        angle = math.radians(i * 36 - 90)
        radius = 40 if i % 2 == 0 else 17
        points.append((48 + radius * math.cos(angle), 48 + radius * math.sin(angle)))
    draw.polygon(points, fill=(255, 205, 60, 255), outline=(180, 130, 20, 255))
    img.save(png_io, "PNG")
except ImportError:
    # Fallback: 1x1 transparent PNG if Pillow is unavailable
    png_io.write(
        bytes.fromhex(
            "89504e470d0a1a0a0000000d494844520000000100000001080600000"
            "01f15c4890000000d49444154789c626001000000ffff030000060005"
            "57bfabd40000000049454e44ae426082"
        )
    )
png_bytes = png_io.getvalue()

wav_io = io.BytesIO()
with wave.open(wav_io, "wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(44100)
    frames = io.BytesIO() if False else None
    samples = []
    for n in range(int(44100 * 0.4)):
        samples.append(int(32767 * 0.3 * math.sin(2 * math.pi * 440 * n / 44100)))
    wav.writeframes(struct.pack("<%dh" % len(samples), *samples))

with zipfile.ZipFile(os.path.join(OUT, "res.zip"), "w", zipfile.ZIP_DEFLATED) as zf:
    zf.writestr("star.png", png_bytes)
    zf.writestr("beep.wav", wav_io.getvalue())

print("mindict written to", OUT)
