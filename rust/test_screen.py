#!/usr/bin/env python3
"""Confere que a imagem enche a tela inteira e a janela, em qualquer proporção, sem faixas e sem esticar, que o
mouse acerta os menus depois de mudar o tamanho da janela, e toques de tecla e de mouse
mais curtos que um quadro. Roda dentro do xvfb-run, chamado por test_package.sh.
Uso: test_screen.py <programa> <pasta vazia>"""
import array
import ctypes
import math
import os
import subprocess
import sys
import time

from test_window import KEYS, Window

KEYS |= {"f": 0x66}
TAP = 0.005  # bem menos que um quadro a 30, que leva 0,033 s
WIDTH, HEIGHT = 320, 240
# Janelas em 16:9, 16:10, 21:9, 4:3, 5:4, em pé e de uma forma qualquer.
RESIZED = [(1280, 720), (1280, 800), (1680, 720), (800, 600), (640, 512), (480, 700), (1111, 555)]
# Linhas onde a lanterna bate e nada da interface aparece: o objetivo e os avisos ficam acima; o celular, que
# sobe sozinho aos 2 s de partida e clareia a tela mais do que a lanterna, fica abaixo.
LIT = slice(76, 136)


class ImageHead(ctypes.Structure):
    """O começo da XImage, até onde interessa."""
    _fields_ = [("width", ctypes.c_int), ("height", ctypes.c_int), ("xoffset", ctypes.c_int),
                ("format", ctypes.c_int), ("data", ctypes.c_void_p), ("orders", ctypes.c_int * 4),
                ("depth", ctypes.c_int), ("bytes_per_line", ctypes.c_int), ("bits_per_pixel", ctypes.c_int)]


class Shape:
    """A mesma conta de `Frame::of`, em src/gfx/frame.rs: quantos pixels a imagem tem e onde ela começa."""

    def __init__(self, width: int, height: int) -> None:
        self.scale = min(width // WIDTH, height // HEIGHT)
        self.columns, self.lines = (math.ceil(length / self.scale / 2) * 2 for length in (width, height))
        self.left, self.top = ((all_ - count * self.scale) // 2 for all_, count in ((width, self.columns), (height, self.lines)))

    def at(self, x: int, y: int) -> tuple[int, int]:
        """Na janela, um ponto do bloco de 320x240 onde ficam os menus."""
        return (self.left + (x + (self.columns - WIDTH) // 2) * self.scale, self.top + (y + (self.lines - HEIGHT) // 2) * self.scale)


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

    def picture(self, place: tuple[int, int, int, int] | None = None) -> list[bytes]:
        """A imagem do jogo, um pixel dela por pixel devolvido, na tela toda ou no retângulo x, y, largura e altura.
        Falha se não encher o lugar ou se os pixels não forem quadrados e do mesmo tamanho."""
        x, y, width, height = place or (0, 0, self.width, self.height)
        rows = [row[x * 4:(x + width) * 4] for row in self.rows()[y:y + height]]
        shape = Shape(width, height)
        rights = [min((i + 1) * shape.scale + shape.left, width) - 1 for i in range(shape.columns)]
        picture = []
        for r in range(shape.lines):
            top = max(r * shape.scale + shape.top, 0)
            bottom = min((r + 1) * shape.scale + shape.top, height)
            line = memoryview(rows[top]).cast("I")
            one = [line[right] for right in rights]
            wide = [color for color in one for _ in range(shape.scale)][-shape.left:][:width]
            assert line.tolist() == wide, f"linha {top}: imagem deformada na largura"
            assert all(row == rows[top] for row in rows[top:bottom]), f"linha {top}: imagem deformada na altura"
            picture.append(array.array("I", one).tobytes())
        # O grão da imagem chega até as bordas: uma faixa seria de uma cor só.
        edges = {"em cima": picture[0], "embaixo": picture[-1], "à esquerda": b"".join(line[:4] for line in picture),
                 "à direita": b"".join(line[-4:] for line in picture)}
        for side, line in edges.items():
            assert len(set(memoryview(line).cast("I"))) > 2, f"há uma faixa {side}"
        assert len(set(memoryview(b"".join(picture)).cast("I"))) > 40, "a tela está vazia"
        return picture

    def window(self) -> int:
        return next(window for window in self.children() if self.title(window) == "Deploy de Sexta")

    def size(self) -> tuple[int, int]:
        """Da janela do jogo."""
        root, border, depth = ctypes.c_ulong(), ctypes.c_uint(), ctypes.c_uint()
        x, y, width, height = ctypes.c_int(), ctypes.c_int(), ctypes.c_uint(), ctypes.c_uint()
        self.x.XGetGeometry(self.display, ctypes.c_ulong(self.window()), *map(ctypes.byref, (root, x, y, width, height, border, depth)))
        return width.value, height.value

    def resize(self, width: int, height: int) -> None:
        self.x.XMoveResizeWindow(self.display, ctypes.c_ulong(self.window()), 0, 0, width, height)
        self.x.XSync(self.display, 0)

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
    return sum(abs(x - y) for x, y in zip(one, other)) / (len(one) / 4 * 3)


def torchlight(picture: list[bytes]) -> float:
    """O brilho médio, de 0 a 255, de onde só a lanterna muda a imagem."""
    aside, down = (len(picture[0]) // 4 - WIDTH) // 2, (len(picture) - HEIGHT) // 2
    lit = [line[aside * 4:(aside + WIDTH) * 4] for line in picture[LIT.start + down:LIT.stop + down]]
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
    assert screen.size() == (screen.width, screen.height), f"não abriu na tela inteira: {screen.size()}"
    screen.press("Down", TAP)
    title = screen.picture()
    for i in range(3):
        screen.cover()
        time.sleep(0.25)
        assert screen.picture() == title, "a imagem não voltou depois de coberta"
        time.sleep(0.1 * i)
    # Opções, dez passos a menos de volume, janela, voltar.
    for key in ("Return", *["Left"] * 10, "Down", "Down", "Return"):
        screen.press(key, TAP)
    time.sleep(1.0)
    screen.press("Escape", TAP)
    assert screen.size() == (960, 720), f"a janela tem {screen.size()}"
    # A janela muda de forma, e a imagem e o mouse vão atrás.
    sizes = [(width, height) for width, height in RESIZED if width <= screen.width and height <= screen.height]
    for width, height in sizes:
        screen.resize(width, height)
        time.sleep(0.6)
        screen.focus("Deploy de Sexta")
        place, shape = (0, 0, width, height), Shape(width, height)
        small = screen.picture(place)
        screen.click(*shape.at(160, 150))  # Opções
        options = screen.picture(place)
        assert difference(small, options) > 0.8, f"o clique em Opções se perdeu em {width}x{height}"
        screen.click(*shape.at(160, 191))  # Voltar
        assert screen.picture(place) == small, f"o clique em Voltar se perdeu em {width}x{height}"
    # De volta à tela inteira, com o mouse: a terceira linha das opções.
    screen.click(*shape.at(160, 150))
    screen.click(*shape.at(160, 128))
    time.sleep(1.0)
    screen.press("Escape", TAP)
    assert screen.size() == (screen.width, screen.height), f"não voltou à tela inteira: {screen.size()}"
    screen.focus("Deploy de Sexta")
    assert screen.picture() == title, "a tela inteira não voltou igual"
    # Na metade de baixo de cada linha, que só está ali se o mouse e a imagem combinarem.
    shape = Shape(screen.width, screen.height)
    for i in range(5):
        screen.click(*shape.at(160, 150))  # Opções
        assert difference(title, screen.picture()) > 0.7, f"o clique {i} em Opções se perdeu"
        screen.click(*shape.at(160, 191))  # Voltar
        assert screen.picture() == title, f"o clique {i} em Voltar se perdeu"
    screen.click(*shape.at(160, 135))  # Entrar
    before = screen.picture()
    assert difference(title, before) > 2.0, "o clique em Entrar se perdeu"
    levels = [torchlight(before)]
    for _ in range(12):
        screen.press("f", TAP)
        levels.append(torchlight(screen.picture()))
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
    assert saved["screen"] == "cheia", saved
    print(f"ok: abre na tela inteira em {screen.width}x{screen.height}, sem faixas nem pixels esticados, e em janelas de outras "
          f"formas; nenhum toque de {TAP * 1000:.0f} ms perdido, no teclado ou no mouse")


if __name__ == "__main__":
    main()
