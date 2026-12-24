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
    i = Img(64, 64, (176, 178, 174), 3)
    i.noise(12)
    for _ in range(140):
        i.set(i.rng.randrange(64), i.rng.randrange(64), (140, 142, 138))
    i.stains(2, 11, -18)
    for k in range(64):
        for e in (0, 1, 32, 33):
            i.set(k, e, (112, 114, 112))
            i.set(e, k, (112, 114, 112))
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
    """Tecido do blazer: cinza-claro, com trama."""
    i = Img(32, 32, (122, 124, 130), 9)
    for y in range(32):
        for x in range(32):
            if (x + y) % 4 == 0:
                i.set(x, y, (106, 108, 114))
    i.noise(8)
    i.save("suit.png")


def shirt():
    """Frente do tronco do Gerente: blazer claro aberto, camisa branca de colarinho aberto."""
    i = Img(32, 32, (122, 124, 130), 10)
    i.noise(8)
    for y in range(27):
        half = max(2, (30 - y) // 3)
        i.rect(16 - half, y, half * 2, 1, (232, 232, 226))
        i.set(16 - half - 1, y, (78, 80, 86))
        i.set(16 + half, y, (78, 80, 86))
    for y in range(8):  # pele no colarinho aberto
        half = max(1, (9 - y) // 2)
        i.rect(16 - half, y, half * 2, 1, (186, 160, 136))
        i.set(16 - half - 1, y, (250, 250, 246))
        i.set(16 + half, y, (250, 250, 246))
    for y in range(10, 27, 5):
        i.set(16, y, (150, 150, 146))
    i.rect(16, 27, 1, 5, (112, 114, 120))
    i.rect(17, 28, 2, 2, (74, 74, 78))
    i.rect(23, 9, 6, 1, (118, 120, 126))
    i.save("shirt.png")


SKIN = (196, 172, 148)
BEARD_BLACK = (30, 26, 26)


def eyes(i, y, white, iris, x0s=(7, 19), w=6, h=3):
    """Olhos parados, com a pupila pequena demais."""
    for x0 in x0s:
        i.rect(x0, y, w, h, white)
        i.rect(x0 + w // 2 - 1, y, 2, h, iris)
        i.rect(x0, y - 1, w, 1, (92, 66, 56))


def face():
    """O Gerente: órbitas fundas, bigode grosso, tufo sob o lábio e um sorriso largo demais."""
    i = Img(32, 32, (198, 172, 146), 11)
    i.noise(8)
    i.rect(0, 0, 32, 4, (40, 36, 36))
    i.rect(0, 4, 2, 11, (138, 138, 140))
    i.rect(30, 4, 2, 11, (138, 138, 140))
    for x0 in (5, 19):
        i.rect(x0, 7, 8, 2, (44, 38, 38))
        i.rect(x0, 9, 8, 6, (104, 76, 68))
        i.rect(x0 + 1, 10, 6, 4, (14, 10, 12))
        i.rect(x0 + 3, 11, 2, 2, (244, 240, 214))
    i.rect(15, 13, 2, 4, (156, 128, 106))
    i.rect(3, 22, 26, 1, (70, 26, 28))
    i.rect(3, 23, 26, 4, (232, 226, 204))
    i.rect(4, 27, 24, 1, (70, 26, 28))
    for x in range(5, 28, 3):
        i.rect(x, 23, 1, 4, (132, 114, 98))
    for x in (2, 29):
        i.rect(x, 20, 1, 4, (70, 26, 28))
    i.rect(7, 17, 18, 4, BEARD_BLACK)
    i.rect(5, 19, 3, 3, BEARD_BLACK)
    i.rect(24, 19, 3, 3, BEARD_BLACK)
    i.rect(14, 28, 4, 3, BEARD_BLACK)
    i.save("face.png")


def face_hooded():
    """Colega de capuz: barba cheia castanho-escura."""
    i = Img(32, 32, SKIN, 31)
    i.noise(8)
    brown = (58, 38, 28)
    i.rect(6, 7, 8, 1, brown)
    i.rect(18, 7, 8, 1, brown)
    eyes(i, 10, (222, 220, 210), (50, 34, 26))
    i.rect(15, 12, 2, 5, (168, 138, 116))
    for y in range(16, 32):
        for x in range(32):
            if y >= 18 or x < 4 or x > 27:
                i.set(x, y, i.rng.choice((brown, brown, (72, 48, 34), (44, 30, 24))))
    i.rect(11, 21, 10, 2, (120, 66, 60))
    i.rect(12, 22, 8, 1, (40, 16, 18))
    i.save("face_hooded.png")


def face_stubble():
    """Colega de barba por fazer."""
    i = Img(32, 32, SKIN, 32)
    i.noise(8)
    i.rect(0, 0, 32, 3, (36, 30, 28))
    i.rect(6, 7, 8, 2, (40, 32, 30))
    i.rect(18, 7, 8, 2, (40, 32, 30))
    eyes(i, 11, (222, 220, 210), (46, 34, 28))
    i.rect(15, 13, 2, 5, (168, 138, 116))
    for y in range(17, 32):
        for x in range(32):
            if (x + y) % 2 and (y > 19 or x < 5 or x > 26):
                i.set(x, y, (104, 88, 80))
    i.rect(10, 23, 12, 1, (112, 54, 50))
    i.rect(12, 24, 8, 1, (60, 24, 24))
    i.save("face_stubble.png")


def face_longbeard():
    """Colega da barba muito longa: o bigode emenda na barba."""
    i = Img(32, 32, (202, 172, 146), 33)
    i.noise(8)
    brown = (104, 66, 40)
    i.rect(0, 0, 32, 3, (96, 60, 38))
    i.rect(0, 3, 3, 13, (96, 60, 38))
    i.rect(29, 3, 3, 13, (96, 60, 38))
    i.rect(6, 8, 8, 2, brown)
    i.rect(18, 8, 8, 2, brown)
    eyes(i, 11, (222, 220, 210), (60, 70, 66))
    i.rect(15, 13, 2, 4, (172, 138, 114))
    for y in range(17, 32):
        for x in range(32):
            i.set(x, y, i.rng.choice((brown, brown, (122, 80, 48), (84, 52, 32))))
    i.rect(12, 21, 8, 1, (70, 30, 28))
    i.save("face_longbeard.png")


def face_young():
    """O colega mais novo: rosto liso e olhos grandes."""
    i = Img(32, 32, (208, 180, 156), 34)
    i.noise(6)
    i.rect(0, 0, 32, 4, (92, 60, 38))
    i.rect(7, 8, 6, 1, (92, 60, 38))
    i.rect(19, 8, 6, 1, (92, 60, 38))
    eyes(i, 11, (232, 230, 222), (72, 50, 34), h=5)
    i.rect(15, 16, 2, 3, (178, 146, 122))
    i.rect(13, 23, 6, 3, (96, 40, 40))
    i.rect(14, 24, 4, 1, (40, 14, 16))
    i.rect(5, 20, 3, 2, (212, 156, 138))
    i.rect(24, 20, 3, 2, (212, 156, 138))
    i.save("face_young.png")


def plaid():
    """Xadrez azul, branco e preto do moletom."""
    i = Img(32, 32, (52, 92, 168), 35)
    for y in range(32):
        for x in range(32):
            a, b = x % 16 < 6, y % 16 < 6
            if a and b:
                i.set(x, y, (18, 20, 28))
            elif a or b:
                i.set(x, y, (32, 52, 98))
            if x % 16 == 11 or y % 16 == 11:
                i.set(x, y, (226, 228, 230))
    i.noise(6)
    i.save("plaid.png")


def vest():
    """Frente do colete de couro: camiseta preta no meio e retângulos brancos sem texto."""
    i = Img(32, 32, (34, 30, 30), 36)
    i.noise(8)
    i.rect(13, 0, 6, 32, (14, 14, 16))
    i.rect(12, 0, 1, 32, (74, 68, 66))
    i.rect(19, 0, 1, 32, (74, 68, 66))
    for x, y, w, h in ((3, 5, 7, 4), (22, 5, 7, 3), (22, 10, 7, 3), (3, 12, 6, 3)):
        i.rect(x, y, w, h, (226, 224, 216))
    i.save("vest.png")


def leaf():
    """Folha larga em cinza-claro: a cor vem do vértice (verde ou vermelha)."""
    i = Img(16, 16, (190, 190, 190), 37)
    i.noise(14)
    i.rect(7, 0, 2, 16, (236, 236, 236))
    for k in range(2, 16, 4):
        for d in range(6):
            i.set(6 - d, k - d // 2, (150, 150, 150))
            i.set(9 + d, k - d // 2, (150, 150, 150))
    i.save("leaf.png")


def balloon():
    """Preto, com um brilho pequeno que lê como borracha."""
    i = Img(32, 16, (16, 16, 20), 38)
    for x0 in (3, 14, 25):
        i.rect(x0, 4, 3, 2, (112, 118, 132))
        i.set(x0 + 1, 6, (60, 64, 74))
    i.save("balloon.png")


def night_window():
    """Janela à noite: quase preta, com luzes distantes e um reflexo fraco do teto."""
    i = Img(64, 64, (5, 7, 13), 39)
    for y in range(64):
        for x in range(64):
            if 10 < (x + y) % 40 < 15:
                i.set(x, y, (10, 13, 21))
    for _ in range(26):
        x, y = i.rng.randrange(3, 61), i.rng.randrange(34, 56)
        i.set(x, y, i.rng.choice(((120, 100, 52), (70, 78, 96), (110, 60, 40))))
    i.rect(12, 9, 16, 1, (24, 30, 38))
    i.rect(40, 13, 12, 1, (20, 26, 34))
    for k in range(64):
        i.rect(k, 0, 1, 2, (48, 50, 54))
        i.rect(0, k, 2, 1, (48, 50, 54))
    i.save("night_window.png")


def glass():
    """Opacidade das divisórias: quase nada, reflexos diagonais e uma faixa jateada."""
    i = Img(64, 64, (26, 26, 26), 40)
    for y in range(64):
        for x in range(64):
            if (x + y) % 64 in (20, 21, 22, 23, 27):
                i.set(x, y, (62, 62, 62))
    for y in range(34, 39):
        for x in range(64):
            if y in (34, 38) or x % 4 < 2:
                i.set(x, y, (92, 92, 92))
    i.save("glass.png")


def planks():
    """Piso de madeira clara do corredor."""
    i = Img(64, 64, (186, 152, 108), 41)
    for y in range(64):
        plank = y // 8
        d = ((plank * 37) % 5 - 2) * 7
        for x in range(64):
            i.px[y][x] = tuple(clamp(v + d + i.rng.choice((-4, 0, 0, 4))) for v in i.px[y][x])
        if y % 8 == 0:
            i.rect(0, y, 64, 1, (120, 92, 62))
    for plank in range(8):
        i.rect((plank * 29) % 64, plank * 8, 1, 8, (120, 92, 62))
    i.save("planks.png")


def panelling():
    """Ripas verticais da parede de madeira."""
    i = Img(32, 32, (164, 120, 76), 42)
    for x in range(32):
        d = i.rng.choice((-8, 0, 0, 6))
        for y in range(32):
            i.px[y][x] = tuple(clamp(v + d) for v in i.px[y][x])
    i.noise(6)
    for x in range(0, 32, 8):
        i.rect(x, 0, 1, 32, (84, 56, 34))
    i.save("panelling.png")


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
    """Cartaz: um gráfico que cai em cima e espaço para o texto embaixo."""
    i = Img(32, 32, (206, 200, 180), 14)
    i.noise(6)
    i.rect(2, 2, 28, 13, (44, 66, 98))
    y = 4
    for x in range(4, 28):
        y = min(12, max(4, y + i.rng.choice((0, 0, 1, 1, -1))))
        i.rect(x, y, 1, 2, (222, 70, 52))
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
    i = Img(23, 9, (120, 14, 12), 17)
    glyphs = {
        "S": ("111", "100", "111", "001", "111"), "A": ("111", "101", "111", "101", "101"),
        "I": ("111", "010", "010", "010", "111"), "D": ("110", "101", "101", "101", "110"),
    }
    for k, ch in enumerate("SAIDA"):
        for y, row in enumerate(glyphs[ch]):
            for x, on in enumerate(row):
                if on == "1":
                    i.rect(2 + k * 4 + x, 2 + y, 1, 1, (255, 226, 214))
    i.save("exit_sign.png")


def badge():
    i = Img(16, 16, (226, 224, 212), 18)
    i.rect(0, 0, 16, 4, (34, 74, 170))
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


def icon(name, rects):
    """Ícone de 16x16 do HUD; o fundo é quase preto, como o do crachá some no escuro."""
    i = Img(16, 16, (22, 24, 28), 0)
    for x, y, w, h, c in rects:
        i.rect(x, y, w, h, c)
    i.save(name)


def icons():
    ink, paper = (70, 70, 78), (228, 226, 212)
    icon("icon_receipt.png", [(4, 1, 8, 13, paper), (5, 14, 1, 1, paper), (7, 14, 1, 1, paper),
                              (9, 14, 1, 1, paper), (11, 14, 1, 1, paper), (6, 3, 4, 1, ink),
                              (5, 6, 6, 1, ink), (5, 8, 5, 1, ink), (8, 11, 3, 1, (190, 50, 40))])
    icon("icon_light.png", [(1, 6, 6, 4, (120, 124, 134)), (7, 5, 3, 6, (170, 174, 184)),
                            (10, 5, 1, 6, (255, 244, 190)), (12, 3, 1, 1, (255, 226, 120)),
                            (12, 7, 3, 1, (255, 226, 120)), (12, 11, 1, 1, (255, 226, 120)),
                            (13, 2, 1, 1, (255, 226, 120)), (13, 12, 1, 1, (255, 226, 120))])
    icon("icon_phone.png", [(3, 2, 4, 4, (210, 60, 50)), (3, 2, 3, 12, (210, 60, 50)),
                            (3, 10, 4, 4, (210, 60, 50)), (10, 5, 1, 6, (240, 210, 200)),
                            (12, 3, 1, 10, (240, 210, 200))])
    icon("icon_door.png", [(3, 1, 9, 14, (150, 106, 70)), (4, 2, 7, 13, (112, 76, 50)),
                           (9, 8, 1, 2, (230, 200, 90)), (12, 6, 3, 3, (90, 220, 120)),
                           (13, 5, 1, 5, (90, 220, 120))])


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for fn in (carpet, wall, ceiling, wood, metal, fabric, tile, door, suit, shirt, face,
               face_hooded, face_stubble, face_longbeard, face_young, plaid, vest, leaf, balloon,
               night_window, glass, planks, panelling, skin, monitor, poster, whiteboard, vending, exit_sign, badge, plain, plant, icons):
        fn()
    print(f"{len(list(OUT.glob('*.png')))} texturas em {OUT}")
