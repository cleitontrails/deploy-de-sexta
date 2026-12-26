#!/usr/bin/env python3
"""Gera os sons que só a versão em Rust tem, com a biblioteca padrão: a caneca que quebra, o
grampeador que cai, os do confronto com a pistola, o fogo e os resmungos de quem fala. Uso: python3 sounds/generate.py (grava ao lado deste arquivo)."""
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
    """Um tiro de pistola: o estouro, o soco grave e o resto que volta das paredes."""
    rng = random.Random(21)
    out = [0.0] * int(RATE * 0.75)
    low = 0.0
    for i in range(len(out)):
        t = i / RATE
        noise = rng.uniform(-1, 1)
        low += (noise - low) * (0.05 + 0.6 * math.exp(-t * 14))
        out[i] = 1.3 * noise * math.exp(-t * 85) + 1.5 * low * math.exp(-t * 7.5)
        out[i] += 1.1 * math.sin(math.tau * (95 - 70 * t) * t) * math.exp(-t * 20)
    return [math.tanh(1.6 * s) for s in out]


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


# As vogais, pelos três primeiros picos da voz, em hertz.
VOWELS = {"a": (730, 1250, 2500), "e": (480, 1900, 2550), "i": (300, 2250, 3000), "o": (480, 880, 2450), "u": (320, 760, 2300)}
# De cada um: altura da voz, tamanho da boca, sílabas por segundo, quanto a altura sobe e desce e quanto sopra.
SPEAKERS = [
    (74, 0.82, 4.2, 0.10, 0.10),  # Daniel, grave e devagar
    (128, 1.0, 6.4, 0.16, 0.05),  # Leo
    (112, 0.97, 4.8, 0.08, 0.05),  # Gabriel, calmo
    (140, 1.04, 6.0, 0.26, 0.05),  # Michel, animado
    (98, 0.93, 5.0, 0.30, 0.05),  # Ben Hur, cantado
    (152, 1.07, 7.0, 0.18, 0.06),  # Brian, apressado
]


def murmur(speaker: tuple, seconds: float, seed: int) -> list[float]:
    """Um resmungo com a melodia de uma fala, sem palavras: a legenda diz quais são."""
    pitch, mouth, rate, swing, breath = speaker
    rng = random.Random(seed)
    out = [0.0] * int(RATE * seconds)
    at, phase = 0.04, 0.0
    while at < seconds - 0.16:
        long = rng.uniform(0.75, 1.25) / rate
        formants = [f * mouth for f in VOWELS[rng.choice("aaeeioou")]]
        tone = pitch * (1 + rng.uniform(-swing, swing)) * (1.06 - 0.16 * at / seconds)
        loud, start, count = rng.uniform(0.6, 1.0), int(RATE * at), int(RATE * long * 0.92)
        states = [[0.0, 0.0] for _ in formants]
        hiss = rng.random() < 0.45
        for i in range(min(count, len(out) - start)):
            t = i / count
            phase = (phase + tone * (1 + 0.04 * math.sin(math.pi * t)) / RATE) % 1.0
            # A garganta abre devagar e fecha de uma vez.
            throat = (phase / 0.6 if phase < 0.6 else (1 - phase) / 0.4) - 0.5 + breath * rng.uniform(-1, 1)
            sound = 0.0
            for state, f, width, part in zip(states, formants, (90, 120, 170), (1.0, 0.55, 0.22)):
                fall = math.exp(-math.pi * width / RATE)
                value = throat * (1 - fall) * 6 + 2 * fall * math.cos(math.tau * f / RATE) * state[0] - fall * fall * state[1]
                state[1], state[0] = state[0], value
                sound += part * value
            shape = min(1.0, t * 7, (1 - t) * 4)
            if hiss and t < 0.16:
                sound = sound * t / 0.16 + 0.5 * rng.uniform(-1, 1) * (1 - t / 0.16)
            out[start + i] += loud * shape * sound
        at += long + (rng.uniform(0.12, 0.25) if rng.random() < 0.13 else 0.0)
    return out


def spray() -> list[float]:
    """O sopro do extintor: ar que chia, com começo e fim macios para um emendar no outro."""
    rng, low, out = random.Random(41), 0.0, []
    count = int(RATE * 0.5)
    for i in range(count):
        t = i / count
        noise = rng.uniform(-1, 1)
        low += 0.35 * (noise - low)
        out.append((noise - low) * min(1.0, t * 9, (1 - t) * 6) * (0.8 + 0.2 * math.sin(math.tau * 31 * t)))
    return out


def gulp() -> list[float]:
    """Três goles: um tom que desce depressa, com um sopro antes de cada um."""
    rng, out = random.Random(42), [0.0] * int(RATE * 1.1)
    for start in (0.12, 0.45, 0.76):
        phase = 0.0
        for i in range(int(RATE * 0.16)):
            t = i / (RATE * 0.16)
            phase += math.tau * (330 - 210 * t) / RATE
            out[int(RATE * start) + i] += 0.8 * math.sin(phase) * math.sin(math.pi * t) ** 2
            out[int(RATE * (start - 0.1)) + i] += 0.08 * rng.uniform(-1, 1) * math.sin(math.pi * t)
    return out


def key() -> list[float]:
    """Uma tecla: o clique de cima e a batida no fundo."""
    rng, out = random.Random(43), [0.0] * int(RATE * 0.09)
    for start, loud, fall, tone in ((0.0, 0.7, 260, 2900), (0.018, 1.0, 120, 420)):
        for i in range(int(RATE * 0.06)):
            t = i / RATE
            out[int(RATE * start) + i] += loud * math.exp(-t * fall) * (0.6 * math.sin(math.tau * tone * t) + 0.5 * rng.uniform(-1, 1))
    return out


def psst() -> list[float]:
    """Um "psiu" baixinho: o estalo dos lábios e o ar que passa entre os dentes, duas vezes."""
    rng, out = random.Random(47), [0.0] * int(RATE * 0.5)
    for start, seconds, loud in ((0.0, 0.09, 0.6), (0.14, 0.3, 1.0)):
        before = low = 0.0
        for i in range(int(RATE * seconds)):
            t = i / (RATE * seconds)
            air = rng.uniform(-1, 1)
            # Só o agudo, um pouco abafado.
            low += 0.55 * (air - low)
            out[int(RATE * start) + i] += loud * (low - before) * min(1.0, t * 12) * (1 - t) ** 1.3
            before = low
    return out


if __name__ == "__main__":
    save("psst", psst())
    save("spray", spray())
    save("gulp", gulp())
    save("key", key())
    for k, speaker in enumerate(SPEAKERS):
        for name, seconds in (("a", 1.2), ("b", 2.0), ("c", 3.1)):
            save(f"murmur_{k}{name}", murmur(speaker, seconds, 100 + 10 * k + ord(name)))
    save("mug_break", mug())
    save("stapler_drop", stapler())
    save("gun_shot", shot())
    save("gun_hit", hit())
    save("body_fall", fall())
    save("victory", victory())
    save("fire", fire(), loops=True)
