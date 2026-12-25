#!/usr/bin/env python3
"""Confere a imagem na tela inteira, em telas que não são 4:3, e toques de tecla e de mouse
mais curtos que um quadro. Roda dentro do xvfb-run, chamado por test_package.sh.
Uso: test_screen.py <programa> <pasta vazia>"""
import ctypes
import os
import subprocess
import sys
import time

from test_window import KEYS, Window

KEYS |= {"f": 0x66}
TAP = 0.005  # bem menos que um quadro a 30, que leva 0,033 s
WIDTH, HEIGHT = 320, 240
# Linhas onde a lanterna bate e nada da interface aparece: o objetivo e os avisos ficam acima; o celular, que
# sobe sozinho aos 2 s de partida e clareia a tela mais do que a lanterna, fica abaixo.
LIT = slice(76, 136)


class ImageHead(ctypes.Structure):
    """O começo da XImage, até onde interessa."""
    _fields_ = [("width", ctypes.c_int), ("height", ctypes.c_int), ("xoffset", ctypes.c_int),
                ("format", ctypes.c_int), ("data", ctypes.c_void_p), ("orders", ctypes.c_int * 4),
                ("depth", ctypes.c_int), ("bytes_per_line", ctypes.c_int), ("bits_per_pixel", ctypes.c_int)]


class Screen(Window):
    def __init__(self) -> None:
        super().__init__()
        self.x.XGetImage.restype = ctypes.POINTER(ImageHead)
        self.x.XCreateSimpleWindow.restype = ctypes.c_ulong
        self.width = self.x.XDisplayWidth(self.display, 0)
        self.height = self.x.XDisplayHeight(self.display, 0)

    def rows(self) -> list[bytes]:
        """A tela inteira, uma linha de pixels de 4 bytes por vez."""
        image = self.x.XGetImage(self.display, ctypes.c_ulong(self.root), 0, 0, self.width, self.height,
                                 ctypes.c_ulong(0xFFFFFF), 2)
        head = image.contents
        assert head.bits_per_pixel == 32, "a tela precisa de 24 bits de cor"
        data = ctypes.string_at(head.data, head.bytes_per_line * self.height)
        rows = [data[y * head.bytes_per_line:][:self.width * 4] for y in range(self.height)]
        self.x.XDestroyImage(image)
        return rows

    def picture(self, scale: int) -> list[bytes]:
        """A imagem de 320x240 que está no meio da tela, aumentada `scale` vezes.
        Falha se não estiver inteira, no meio e com todos os pixels do mesmo tamanho."""
        rows = self.rows()
        left, top = (self.width - WIDTH * scale) // 2, (self.height - HEIGHT * scale) // 2
        right, bottom = left + WIDTH * scale, top + HEIGHT * scale
        black = bytes(4 * self.width)
        for y, row in enumerate(rows):
            if not top <= y < bottom:
                assert not any(memoryview(row).cast("I")), f"linha {y}: há imagem fora do lugar"
            else:
                assert row[:left * 4] == black[:left * 4] and row[right * 4:] == black[right * 4:], f"linha {y}: há imagem fora do lugar"
        picture = []
        for y in range(top, bottom, scale):
            row = memoryview(rows[y][left * 4:right * 4]).cast("I")
            one = row[::scale].tobytes()
            for i in range(1, scale):
                assert row[i::scale].tobytes() == one, f"linha {y}: imagem deformada na largura"
                assert rows[y + i] == rows[y], f"linha {y}: imagem deformada na altura"
            picture.append(one)
        assert len(set(memoryview(b"".join(picture)).cast("I"))) > 40, "a tela está vazia"
        return picture

    def cover(self) -> None:
        """Passa outra janela por cima de tudo, por um instante."""
        window = ctypes.c_ulong(self.x.XCreateSimpleWindow(self.display, ctypes.c_ulong(self.root), 0, 0, self.width,
                                                           self.height, 0, ctypes.c_ulong(0), ctypes.c_ulong(0xFF00FF)))
        self.x.XMapRaised(self.display, window)
        self.x.XSync(self.display, 0)
        time.sleep(0.15)
        self.x.XDestroyWindow(self.display, window)
        self.x.XSync(self.display, 0)

    def click(self, x: int, y: int) -> None:
        self.test.XTestFakeMotionEvent(self.display, -1, x, y, ctypes.c_ulong(0))
        self.x.XSync(self.display, 0)
        time.sleep(0.1)
        for down, wait in ((1, TAP), (0, 0.25)):
            self.test.XTestFakeButtonEvent(self.display, 1, down, ctypes.c_ulong(0))
            self.x.XSync(self.display, 0)
            time.sleep(wait)


def difference(a: list[bytes], b: list[bytes]) -> float:
    """Quanto cada cor mudou, em média, de 0 a 255."""
    one, other = b"".join(a), b"".join(b)
    return sum(abs(x - y) for x, y in zip(one, other)) / (WIDTH * HEIGHT * 3)


def torchlight(picture: list[bytes]) -> float:
    """O brilho médio, de 0 a 255, de onde só a lanterna muda a imagem."""
    lit = picture[LIT]
    return sum(map(sum, lit)) / (WIDTH * len(lit) * 3)


def play(screen: Screen, process: subprocess.Popen) -> None:
    limit = time.monotonic() + 40
    while True:
        assert process.poll() is None, "o programa fechou sozinho"
        assert time.monotonic() < limit, "o título não apareceu em 40 s"
        if screen.focus("Deploy de Sexta") and any(any(row) for row in screen.rows()):
            break
        time.sleep(0.2)
    time.sleep(0.5)
    scale = min(screen.width // WIDTH, screen.height // HEIGHT)
    screen.press("Down", TAP)
    windowed = screen.picture(3)
    for i in range(3):
        screen.cover()
        time.sleep(0.25)
        assert screen.picture(3) == windowed, "a imagem não voltou depois de coberta"
        time.sleep(0.1 * i)
    # Opções, dez passos a menos de volume, tela cheia, voltar.
    for key in ("Return", *["Left"] * 10, "Down", "Down", "Return"):
        screen.press(key, TAP)
    time.sleep(1.0)
    screen.press("Escape", TAP)
    title = screen.picture(scale)
    assert title == windowed, "a tela cheia não mostra a mesma imagem que a janela"
    # Na metade de baixo de cada linha, que só está ali se o mouse e a imagem combinarem.
    left, top = (screen.width - WIDTH * scale) // 2, (screen.height - HEIGHT * scale) // 2
    for i in range(5):
        screen.click(left + 160 * scale, top + 150 * scale)  # Opções
        assert difference(title, screen.picture(scale)) > 1.0, f"o clique {i} em Opções se perdeu"
        screen.click(left + 160 * scale, top + 179 * scale)  # Voltar
        assert screen.picture(scale) == title, f"o clique {i} em Voltar se perdeu"
    screen.click(left + 160 * scale, top + 135 * scale)  # Entrar
    before = screen.picture(scale)
    assert difference(title, before) > 3.0, "o clique em Entrar se perdeu"
    levels = [torchlight(before)]
    for _ in range(12):
        screen.press("f", TAP)
        levels.append(torchlight(screen.picture(scale)))
    changes = [after - before for before, after in zip(levels, levels[1:])]
    assert all((change > 3.0) if i % 2 == 0 else (change < -3.0) for i, change in enumerate(changes)), \
        f"toques em F perdidos: {[round(change, 1) for change in changes]}"
    screen.press("Escape", TAP)
    for key in ("Down", "Down", "Return"):  # sair do jogo
        screen.press(key, TAP)
    assert process.wait(timeout=15) == 0, "saiu com erro"


def main() -> None:
    game, folder = sys.argv[1:]
    env = {name: os.environ[name] for name in ("DISPLAY", "XAUTHORITY") if name in os.environ}
    env |= {"PATH": "/usr/bin:/bin", "LIBGL_ALWAYS_SOFTWARE": "1", "HOME": folder}
    screen = Screen()
    process = subprocess.Popen([game], cwd="/", env=env)
    try:
        play(screen, process)
    finally:
        process.kill()
    with open(os.path.join(folder, ".config/deploy-de-sexta-rust/settings.cfg")) as file:
        saved = dict(line.strip().split("=", 1) for line in file if "=" in line)
    assert abs(float(saved["volume"]) - 0.5) < 0.001, f"toques perdidos no menu: volume {saved['volume']}"
    print(f"ok: tela cheia em {screen.width}x{screen.height}, imagem inteira, no meio e igual à da janela; "
          f"nenhum toque de {TAP * 1000:.0f} ms perdido em 32, nem os 11 cliques")


if __name__ == "__main__":
    main()
