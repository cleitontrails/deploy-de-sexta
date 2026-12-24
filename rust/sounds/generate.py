#!/usr/bin/env python3
"""Gera os sons que só a versão em Rust tem, com a biblioteca padrão: a caneca que quebra e o
grampeador que cai. Uso: python3 sounds/generate.py (grava ao lado deste arquivo)."""
import math
import os
import random
import struct
import wave

RATE = 22050


def save(name: str, samples: list[float]) -> None:
    peak = max(map(abs, samples))
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".wav")
    with wave.open(path, "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", ""))
        file.writeframes(b"".join(struct.pack("<h", int(s / peak * 0.85 * 32767)) for s in samples))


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


if __name__ == "__main__":
    save("mug_break", mug())
    save("stapler_drop", stapler())
