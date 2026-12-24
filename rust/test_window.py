#!/usr/bin/env python3
"""Joga o programa do pacote numa janela, com teclas sintéticas: muda o volume e o
limite de quadros, anda, pausa e sai.
Confere o que ficou em settings.cfg, o que saiu por uma placa de som
falsa e quanto processador a pausa gasta. Roda dentro do
xvfb-run, chamado por test_package.sh. Uso: test_window.py <programa> <pasta vazia>"""
import array
import ctypes
import os
import subprocess
import sys
import time

RATE = 48000 * 2 * 2  # bytes por segundo da placa falsa: 48 kHz, estéreo, 16 bits
KEYS = {"Return": 0xFF0D, "Escape": 0xFF1B, "Left": 0xFF51, "Up": 0xFF52, "Down": 0xFF54, "w": 0x77}


def sound_card(out: str) -> None:
    """Grava o que a ALSA manda, no ritmo de uma placa de verdade."""
    start = time.monotonic()
    count = 0
    with open(out, "wb", buffering=0) as file:
        while block := sys.stdin.buffer.read(3840):
            file.write(block)
            count += len(block)
            time.sleep(max(0.0, start + count / RATE - time.monotonic()))


class Window:
    """O mínimo da Xlib e da XTest para achar a janela e apertar teclas."""

    def __init__(self) -> None:
        self.x = ctypes.CDLL("libX11.so.6")
        self.test = ctypes.CDLL("libXtst.so.6")
        self.x.XOpenDisplay.restype = ctypes.c_void_p
        self.display = ctypes.c_void_p(self.x.XOpenDisplay(None))
        self.x.XDefaultRootWindow.restype = ctypes.c_ulong
        self.root = self.x.XDefaultRootWindow(self.display)
        # A janela pode ainda não aceitar o foco, ou já ter fechado: `focus` confere e diz.
        self.on_error = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p)(lambda display, error: 0)
        self.x.XSetErrorHandler(self.on_error)

    def children(self) -> list[int]:
        root, parent, count = ctypes.c_ulong(), ctypes.c_ulong(), ctypes.c_uint()
        found = ctypes.POINTER(ctypes.c_ulong)()
        self.x.XQueryTree(self.display, ctypes.c_ulong(self.root), ctypes.byref(root),
                          ctypes.byref(parent), ctypes.byref(found), ctypes.byref(count))
        return [found[i] for i in range(count.value)]

    def title(self, window: int) -> str:
        name = ctypes.c_char_p()
        self.x.XFetchName(self.display, ctypes.c_ulong(window), ctypes.byref(name))
        return (name.value or b"").decode()

    def focus(self, title: str) -> bool:
        for window in self.children():
            if self.title(window) == title:
                # Sem gerenciador de janelas, ninguém mais dá o foco.
                self.x.XSetInputFocus(self.display, ctypes.c_ulong(window), 1, ctypes.c_ulong(0))
                self.x.XSync(self.display, 0)
                focused, revert = ctypes.c_ulong(), ctypes.c_int()
                self.x.XGetInputFocus(self.display, ctypes.byref(focused), ctypes.byref(revert))
                return focused.value == window
        return False

    def press(self, key: str, seconds: float = 0.12) -> None:
        code = self.x.XKeysymToKeycode(self.display, ctypes.c_ulong(KEYS[key]))
        for down, wait in ((1, seconds), (0, 0.2)):
            self.test.XTestFakeKeyEvent(self.display, code, down, ctypes.c_ulong(0))
            self.x.XSync(self.display, 0)
            time.sleep(wait)


def processor_seconds(pid: int) -> float:
    """Tempo de processador gasto até agora, em todos os núcleos."""
    with open(f"/proc/{pid}/stat") as file:
        fields = file.read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def loudest(path: str, start: int, end: int) -> int:
    with open(path, "rb") as file:
        file.seek(start)
        samples = array.array("h", file.read((end - start) // 4 * 4))
    return max(map(abs, samples), default=0)


def play(game: str, folder: str) -> dict[str, str]:
    """Uma partida curta. Devolve as opções gravadas."""
    sound = os.path.join(folder, "som.raw")
    if os.path.exists(sound):
        os.remove(sound)  # o da partida anterior passaria por este
    config = os.path.join(folder, "asound.conf")
    with open(config, "w") as file:
        file.write(f"""</usr/share/alsa/alsa.conf>
pcm.falsa {{ type file slave.pcm "null" format "raw"
  file "| {sys.executable} {os.path.abspath(__file__)} --card {sound}" }}
pcm.!default {{ type plug slave {{ pcm "falsa" rate 48000 channels 2 format S16_LE }} }}
""")
    env = {name: os.environ[name] for name in ("DISPLAY", "XAUTHORITY") if name in os.environ}
    env |= {"PATH": "/usr/bin:/bin", "LIBGL_ALWAYS_SOFTWARE": "1", "HOME": folder, "ALSA_CONFIG_PATH": config}
    process = subprocess.Popen([game], cwd="/", env=env)
    try:
        window = Window()
        limit = time.monotonic() + 40
        # O som ambiente só começa no primeiro quadro: antes dele, as teclas se perderiam.
        while not (window.focus("Deploy de Sexta") and os.path.exists(sound) and loudest(sound, 0, os.path.getsize(sound)) > 300):
            assert process.poll() is None, "o programa fechou sozinho"
            assert time.monotonic() < limit, "a janela ou o som não abriu em 40 s"
            time.sleep(0.2)
        time.sleep(0.5)
        # Opções, um passo a menos de volume, o outro limite de quadros, voltar, entrar.
        for key in ("Down", "Return", "Left", "Down", "Down", "Down", "Return", "Escape", "Up", "Return"):
            window.press(key)
        began = os.path.getsize(sound)
        window.press("w", 2.5)
        played = os.path.getsize(sound)
        window.press("Escape")
        time.sleep(1.0)  # o que já estava na fila da placa
        quiet = os.path.getsize(sound)
        spent = processor_seconds(process.pid)
        time.sleep(2.0)
        spent = (processor_seconds(process.pid) - spent) / 2.0
        paused = os.path.getsize(sound)
        for key in ("Down", "Down", "Return"):  # sair do jogo
            window.press(key)
        code = process.wait(timeout=15)
    finally:
        process.kill()
    assert code == 0, f"saiu com {code}"
    assert paused > quiet > played > began, "a placa falsa parou"
    assert loudest(sound, began, played) > 300, "nenhum som durante o jogo"
    assert loudest(sound, quiet, paused) == 0, "ainda há som na pausa"
    # Um menu parado só espera: em Blood, a mesma tela usa mais de meio núcleo nesta máquina.
    assert spent < 0.1, f"a pausa gasta {spent:.0%} de um núcleo"
    saved = os.path.join(folder, ".config/deploy-de-sexta-rust/settings.cfg")
    with open(saved) as file:
        return dict(line.strip().split("=", 1) for line in file if "=" in line)


def main() -> None:
    game, folder = sys.argv[1:]
    saved = [play(game, folder) for _ in range(2)]
    volumes = [float(options["volume"]) for options in saved]
    # A segunda abertura parte do que a primeira gravou.
    assert abs(volumes[0] - volumes[1] - 0.05) < 0.001, f"volumes gravados: {volumes}"
    limits = [options["fps"] for options in saved]
    assert limits == ["60", "30"], f"limites gravados: {limits}"
    print(f"ok: jogado na janela, com som, e silêncio e descanso na pausa; volume gravado {volumes[0]:.2f} e depois {volumes[1]:.2f}")


if __name__ == "__main__":
    if sys.argv[1] == "--card":
        sound_card(sys.argv[2])
    else:
        main()
