#!/usr/bin/env python3
"""Gera as texturas do jogo (PNG, no máximo 64x64). Só usa a biblioteca padrão.

Uso: python3 tools/generate_textures.py
A saída é determinística: rodar de novo não muda os arquivos.
"""
import math
import random
import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "textures"


def clamp(v):
    return max(0, min(255, int(v)))


class Img:
    def __init__(self, w, h, color, seed=0):
        self.w, self.h = w, h
        self.px = [[tuple(color) for _ in range(w)] for _ in range(h)]
        self.rng = random.Random(seed)

    def set(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = tuple(c)

    def rect(self, x, y, w, h, c):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.set(i, j, c)

    def noise(self, amount, step=6):
        """Ruído quantizado em degraus, para parecer paleta curta."""
        for y in range(self.h):
            for x in range(self.w):
                d = round(self.rng.uniform(-amount, amount) / step) * step
                self.px[y][x] = tuple(clamp(v + d) for v in self.px[y][x])

    def stains(self, count, radius, delta):
        """Manchas que dão a volta nas bordas (a textura repete)."""
        for _ in range(count):
            cx, cy = self.rng.randrange(self.w), self.rng.randrange(self.h)
            r = self.rng.uniform(radius * 0.4, radius)
            for y in range(self.h):
                for x in range(self.w):
                    dx = min(abs(x - cx), self.w - abs(x - cx))
                    dy = min(abs(y - cy), self.h - abs(y - cy))
                    if math.hypot(dx, dy) < r * self.rng.uniform(0.7, 1.1):
                        self.px[y][x] = tuple(clamp(v + delta) for v in self.px[y][x])

    def save(self, name):
        assert self.w <= 64 and self.h <= 64, name
        raw = b"".join(b"\0" + bytes(v for p in row for v in p) for row in self.px)

        def chunk(tag, data):
            return (struct.pack(">I", len(data)) + tag + data
                    + struct.pack(">I", zlib.crc32(tag + data)))

        (OUT / name).write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", self.w, self.h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def carpet():
    i = Img(64, 64, (74, 78, 92), 1)
    for y in range(64):
        for x in range(64):
            if (x // 32 + y // 32) % 2:
                i.set(x, y, (66, 69, 84))
    i.noise(16)
    i.stains(5, 7, -12)
    for k in range(64):
        for e in (0, 32):
            i.set(k, e, (50, 52, 64))
            i.set(e, k, (50, 52, 64))
    i.save("carpet.png")


def wall():
    i = Img(64, 64, (150, 148, 132), 2)
    i.noise(8, 5)
    i.stains(6, 9, -8)
    for x in (0, 1):
        for y in range(64):
            i.set(x, y, (118, 116, 104))
    i.save("wall.png")


def ceiling():
    i = Img(64, 64, (128, 128, 122), 3)
    i.noise(12)
    for _ in range(140):
        i.set(i.rng.randrange(64), i.rng.randrange(64), (84, 84, 80))
    i.stains(2, 11, -18)
    for k in range(64):
        for e in (0, 1, 32, 33):
            i.set(k, e, (70, 70, 68))
            i.set(e, k, (70, 70, 68))
    i.save("ceiling.png")


def wood():
    i = Img(32, 32, (142, 102, 62), 4)
    for y in range(32):
        d = i.rng.choice((-14, -7, 0, 0, 7))
        for x in range(32):
            i.px[y][x] = tuple(clamp(v + d) for v in i.px[y][x])
    i.noise(7)
    i.save("wood.png")


def metal():
    i = Img(32, 32, (118, 126, 132), 5)
    i.noise(7)
    for y in range(32):
        i.set(0, y, (80, 86, 92))
        i.set(31, y, (150, 158, 164))
    for y in range(5, 14, 2):
        i.rect(9, y, 14, 1, (66, 70, 76))
    i.save("metal.png")


def fabric():
    i = Img(32, 32, (84, 100, 104), 6)
    for y in range(32):
        for x in range(32):
            if (x + y) % 2:
                i.set(x, y, (74, 90, 96))
    i.noise(9)
    i.save("fabric.png")


def tile():
    i = Img(32, 32, (150, 156, 150), 7)
    i.noise(8)
    i.stains(3, 5, -14)
    for k in range(32):
        for e in (0, 16):
            i.set(k, e, (84, 88, 86))
            i.set(e, k, (84, 88, 86))
    i.save("tile.png")


def door():
    i = Img(32, 64, (112, 78, 50), 8)
    for x in range(32):
        d = i.rng.choice((-9, -4, 0, 5))
        for y in range(64):
            i.px[y][x] = tuple(clamp(v + d) for v in i.px[y][x])
    i.noise(5, 4)
    for (x, y, w, h) in ((5, 6, 22, 22), (5, 36, 22, 22)):
        i.rect(x, y, w, 1, (70, 46, 28))
        i.rect(x, y, 1, h, (70, 46, 28))
        i.rect(x, y + h - 1, w, 1, (146, 106, 72))
        i.rect(x + w - 1, y, 1, h, (146, 106, 72))
    i.rect(28, 31, 3, 3, (190, 180, 140))
    i.save("door.png")


def suit():
    i = Img(32, 32, (40, 42, 54), 9)
    for x in range(0, 32, 4):
        for y in range(32):
            i.set(x, y, (54, 56, 70))
    i.noise(6)
    i.save("suit.png")


def shirt():
    """Frente do tronco: paletó, camisa e gravata."""
    i = Img(32, 32, (36, 38, 50), 10)
    i.noise(6)
    for y in range(22):
        half = max(1, (22 - y) // 3)
        i.rect(16 - half, y, half * 2, 1, (206, 204, 190))
    for y in range(21):
        half = 1 if y < 3 else (2 if y < 15 else 1)
        i.rect(16 - half, y, half * 2, 1, (150, 26, 24))
    i.rect(15, 25, 2, 2, (110, 104, 80))
    i.rect(21, 8, 6, 1, (90, 92, 104))
    i.save("shirt.png")


def face():
    """O Gerente: órbitas fundas e um sorriso largo demais."""
    i = Img(32, 32, (196, 176, 152), 11)
    i.noise(8)
    i.rect(0, 0, 32, 6, (34, 28, 26))
    i.rect(0, 6, 3, 8, (34, 28, 26))
    i.rect(29, 6, 3, 8, (34, 28, 26))
    for x0 in (6, 19):
        i.rect(x0, 10, 7, 6, (98, 72, 66))
        i.rect(x0 + 1, 11, 5, 4, (14, 10, 12))
        i.set(x0 + 3, 13, (240, 236, 210))
    i.rect(15, 15, 2, 5, (150, 126, 106))
    i.rect(5, 22, 22, 1, (70, 26, 28))
    i.rect(6, 23, 20, 3, (226, 220, 196))
    i.rect(7, 26, 18, 1, (70, 26, 28))
    for x in range(7, 26, 3):
        i.rect(x, 23, 1, 3, (130, 112, 96))
    i.set(4, 21, (70, 26, 28))
    i.set(27, 21, (70, 26, 28))
    i.save("face.png")


def skin():
    i = Img(16, 16, (186, 164, 142), 12)
    i.noise(10)
    i.save("skin.png")


def monitor():
    i = Img(32, 32, (12, 16, 26), 13)
    for y in range(3, 28, 3):
        x = 2 + i.rng.choice((0, 0, 3))
        color = (216, 62, 52) if y in (12, 15, 24) else (92, 168, 110)
        while x < 27:
            w = i.rng.randint(2, 6)
            i.rect(x, y, min(w, 29 - x), 1, color)
            x += w + 1
    i.save("monitor.png")


def poster():
    """Cartaz motivacional: um gráfico que cai."""
    i = Img(32, 32, (196, 186, 150), 14)
    i.noise(8)
    i.rect(3, 3, 26, 17, (44, 66, 98))
    y = 6
    for x in range(5, 27):
        y = min(18, max(5, y + i.rng.choice((0, 0, 1, 1, -1))))
        i.rect(x, y, 1, 2, (222, 70, 52))
    for y, w in ((23, 22), (26, 14)):
        for x in range(5, 5 + w, 2):
            i.set(x, y, (50, 46, 40))
    i.save("poster.png")


def whiteboard():
    i = Img(64, 32, (190, 194, 190), 15)
    i.noise(6)
    i.stains(3, 6, -10)
    for col, x0 in enumerate((4, 24, 44)):
        i.rect(x0, 3, 14, 1, (60, 64, 80))
        for row in range(4 - col):
            i.rect(x0 + 1, 7 + row * 6, 11, 4,
                   i.rng.choice(((214, 196, 84), (206, 110, 92), (110, 156, 196))))
    i.save("whiteboard.png")


def vending():
    i = Img(32, 64, (150, 34, 34), 16)
    i.noise(8)
    i.rect(3, 5, 20, 44, (16, 18, 24))
    for y in range(8, 46, 8):
        for x in range(5, 21, 4):
            i.rect(x, y, 3, 5, i.rng.choice(
                ((226, 186, 60), (70, 170, 200), (220, 90, 60), (120, 190, 90))))
        i.rect(3, y + 5, 20, 1, (110, 112, 116))
    i.rect(25, 18, 5, 8, (30, 200, 110))
    i.rect(5, 53, 16, 6, (10, 10, 12))
    i.save("vending.png")


def exit_sign():
    i = Img(32, 16, (10, 74, 38), 17)
    glyphs = {
        "S": ("111", "100", "111", "001", "111"), "A": ("111", "101", "111", "101", "101"),
        "I": ("111", "010", "010", "010", "111"), "D": ("110", "101", "101", "101", "110"),
    }
    for k, ch in enumerate("SAIDA"):
        for y, row in enumerate(glyphs[ch]):
            for x, on in enumerate(row):
                if on == "1":
                    i.rect(2 + k * 6 + x, 5 + y, 1, 1, (210, 255, 220))
    i.save("exit_sign.png")


def badge():
    i = Img(16, 16, (226, 224, 212), 18)
    i.rect(0, 0, 16, 4, (196, 44, 36))
    i.rect(2, 6, 5, 6, (120, 96, 80))
    i.rect(9, 7, 5, 1, (60, 60, 66))
    i.rect(9, 10, 4, 1, (60, 60, 66))
    i.save("badge.png")


def plain():
    i = Img(16, 16, (200, 200, 200), 19)
    i.noise(14)
    i.save("plain.png")


def plant():
    i = Img(32, 32, (38, 72, 40), 20)
    for _ in range(60):
        x, y = i.rng.randrange(32), i.rng.randrange(32)
        i.rect(x, y, 1, i.rng.randint(2, 6), i.rng.choice(((60, 104, 52), (24, 48, 30))))
    i.save("plant.png")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for fn in (carpet, wall, ceiling, wood, metal, fabric, tile, door, suit, shirt, face,
               skin, monitor, poster, whiteboard, vending, exit_sign, badge, plain, plant):
        fn()
    print(f"{len(list(OUT.glob('*.png')))} texturas em {OUT}")
