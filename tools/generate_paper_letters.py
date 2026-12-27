#!/usr/bin/env python3
"""Letras da planta de papel: `assets/fonts/papel/letras.png` e `letras.txt`, a partir das duas fontes da pasta.

O jogo não lê TTF; ele gira e carimba estas letras na folha. É o único script daqui que pede o Pillow:
    python3 tools/generate_paper_letters.py
Cada linha do texto: fonte, código da letra, x, y, largura, altura, recuo à esquerda, recuo do meio da linha, avanço.
"""
import pathlib

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).parent.parent / "assets/fonts/papel"
SIGNS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789ÁÂÃÀÇÉÊÍÓÔÕÚáâãàçéêíóôõú!?.,:-— "
WIDTH = 1024
GAP = 2


def main():
    sheet = Image.new("L", (WIDTH, 1024), 0)
    draw = ImageDraw.Draw(sheet)
    x, y, tall = GAP, GAP, 0
    lines = []
    for name, size in (("hand", 64), ("type", 36)):
        font = ImageFont.truetype(str(HERE / f"{name}.ttf"), size)
        lines.append(f"font {name} {size}")
        # Como o canvas com `textBaseline = middle`: o meio do quadrado da letra fica na linha.
        ascent, descent = font.getmetrics()
        middle = (ascent - descent) / 2
        for sign in SIGNS:
            left, top, right, bottom = font.getbbox(sign, anchor="ls")
            width, height = right - left, bottom - top
            if x + width + GAP > WIDTH:
                x, y, tall = GAP, y + tall + GAP, 0
            draw.text((x - left, y - top), sign, 255, font=font, anchor="ls")
            lines.append(f"{name} {ord(sign)} {x} {y} {width} {height} {left} {top + middle:.2f} {font.getlength(sign):.2f}")
            x += width + GAP
            tall = max(tall, height)
    sheet = sheet.crop((0, 0, WIDTH, y + tall + GAP))
    Image.merge("LA", (Image.new("L", sheet.size, 255), sheet)).save(HERE / "letras.png", optimize=True)
    (HERE / "letras.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
