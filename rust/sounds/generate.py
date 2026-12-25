#!/usr/bin/env python3
"""Gera os sons que só a versão em Rust tem, com a biblioteca padrão: a caneca que quebra, o
grampeador que cai, os do confronto com a pistola de grampos e o fogo. Uso: python3 sounds/generate.py (grava ao lado deste arquivo)."""
import math
import os
import random
import struct
import wave

RATE = 22050


def save(name: str, samples: list[float], loops: bool = False) -> None:
    peak = max(map(abs, samples))
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".wav")
    with wave.open(path, "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", ""))
        file.writeframes(b"".join(struct.pack("<h", int(s / peak * 0.85 * 32767)) for s in samples))
    if loops:
        mark_as_loop(path, len(samples))


def mark_as_loop(path: str, count: int) -> None:
    """O bloco smpl diz que o som se repete inteiro."""
    chunk = struct.pack("<9I6I", 0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, 0, count - 1, 0, 0)
    with open(path, "r+b") as file:
        data = file.read() + b"smpl" + struct.pack("<I", len(chunk)) + chunk
        file.seek(0)
        file.write(data[:4] + struct.pack("<I", len(data) - 8) + data[8:])


def mug() -> list[float]:
    """Um estalo seco e os cacos de louça que tilintam depois."""
    rng = random.Random(7)
    out = [0.0] * int(RATE * 0.8)
    for i in range(int(RATE * 0.05)):
        out[i] += rng.uniform(-1, 1) * math.exp(-i / RATE * 90)
    for _ in range(22):
        start = int(RATE * rng.uniform(0.0, 0.05) if rng.random() < 0.4 else RATE * abs(rng.gauss(0.0, 0.16)))
        tone, fall, loud = rng.uniform(1900, 6200), rng.uniform(25, 70), rng.uniform(0.1, 0.45)
        for i in range(min(int(RATE * 0.2), len(out) - start)):
            t = i / RATE
            out[start + i] += loud * math.exp(-t * fall) * (math.sin(math.tau * tone * t) + 0.4 * math.sin(math.tau * tone * 1.52 * t))
    return out


def stapler() -> list[float]:
    """Plástico e metal: três quiques, cada um mais fraco e mais perto do outro."""
    rng = random.Random(11)
    out = [0.0] * int(RATE * 0.6)
    for at, loud in ((0.0, 1.0), (0.16, 0.5), (0.25, 0.28), (0.31, 0.15)):
        start = int(RATE * at)
        for i in range(int(RATE * 0.12)):
            t = i / RATE
            body = math.sin(math.tau * 210 * t) * math.exp(-t * 45) + 0.5 * math.sin(math.tau * 1730 * t) * math.exp(-t * 70)
            out[start + i] += loud * (body + 0.6 * rng.uniform(-1, 1) * math.exp(-t * 120))
    return out


def shot() -> list[float]:
    """A mola da pistola de grampos: um estalo, o ar comprimido e o clique da volta."""
    rng = random.Random(21)
    out = [0.0] * int(RATE * 0.32)
    for i in range(len(out)):
        t = i / RATE
        out[i] += math.sin(math.tau * (150 - 260 * t) * t) * math.exp(-t * 26) + 0.9 * rng.uniform(-1, 1) * math.exp(-t * 48)
        if t > 0.13:
            out[i] += 0.3 * math.sin(math.tau * 1450 * t) * math.exp(-(t - 0.13) * 120)
    return out


def hit() -> list[float]:
    """Baque surdo e respingos."""
    rng = random.Random(22)
    out = [0.0] * int(RATE * 0.45)
    low = 0.0
    for i in range(len(out)):
        t = i / RATE
        low += (rng.uniform(-1, 1) - low) * 0.18
        out[i] = 0.9 * math.sin(math.tau * 95 * t) * math.exp(-t * 28) + 2.2 * low * math.exp(-t * 17) * (0.6 + 0.4 * math.sin(math.tau * 23 * t))
    return out


def fall() -> list[float]:
    """Joelhos, corpo e o celular que quica no chão."""
    rng = random.Random(23)
    out = [0.0] * int(RATE * 1.5)
    for at, loud, tone in ((0.3, 0.5, 80), (0.66, 1.0, 55), (0.78, 0.35, 70)):
        start, low = int(RATE * at), 0.0
        for i in range(int(RATE * 0.35)):
            t = i / RATE
            low += (rng.uniform(-1, 1) - low) * 0.12
            out[start + i] += loud * (math.sin(math.tau * tone * t) * math.exp(-t * 13) + 1.6 * low * math.exp(-t * 20))
    for at, loud in ((0.95, 0.2), (1.1, 0.12), (1.19, 0.07)):
        start = int(RATE * at)
        for i in range(int(RATE * 0.08)):
            t = i / RATE
            out[start + i] += loud * math.sin(math.tau * 1250 * t) * math.exp(-t * 60)
    return out


def victory() -> list[float]:
    """Quatro notas de console antigo e um acorde que fica."""
    out = [0.0] * int(RATE * 2.6)
    notes = [(0.0, 0.16, 392.0), (0.16, 0.16, 523.25), (0.32, 0.16, 659.25)]
    notes += [(0.5, 2.0, tone) for tone in (392.0, 523.25, 659.25, 783.99)]
    for at, long, tone in notes:
        start = int(RATE * at)
        for i in range(int(RATE * long)):
            t = i / RATE
            wave_ = sum(math.sin(math.tau * tone * k * t) / k for k in (1, 3, 5))
            out[start + i] += 0.3 * wave_ * min(1.0, t * 200, (long - t) * 40) * math.exp(-t * (1.6 if long > 1 else 3))
    return out


def fire() -> list[float]:
    """Um ronco grave que ondula e estalos por cima; o fim se emenda com o começo."""
    rng = random.Random(31)
    count, blend = int(RATE * 3.0), int(RATE * 0.3)
    raw, low, lower = [], 0.0, 0.0
    for i in range(count + blend):
        low += (rng.uniform(-1, 1) - low) * 0.09
        lower += (low - lower) * 0.05
        raw.append((1.5 * low + 3.0 * lower) * (0.8 + 0.2 * math.sin(math.tau * i / RATE)))
    out = raw[:count]
    for i in range(blend):
        out[i] = raw[i] * i / blend + raw[count + i] * (1 - i / blend)
    for _ in range(46):
        start, loud, fall = rng.randrange(count), rng.uniform(0.15, 0.8), rng.uniform(150, 700)
        for i in range(int(RATE * 0.03)):
            out[(start + i) % count] += loud * rng.uniform(-1, 1) * math.exp(-i / RATE * fall)
    return out


if __name__ == "__main__":
    save("mug_break", mug())
    save("stapler_drop", stapler())
    save("staple_shot", shot())
    save("staple_hit", hit())
    save("body_fall", fall())
    save("victory", victory())
    save("fire", fire(), loops=True)
