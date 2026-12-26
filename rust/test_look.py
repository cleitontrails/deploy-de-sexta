#!/usr/bin/env python3
"""Troca os gráficos com o jogo aberto, pelo menu, num computador sem placa de vídeo: abre no Leve sozinho,
vai ao Alto, muda a qualidade, joga e volta ao Leve. Confere a tela, o que ficou em settings.cfg e se a
memória volta. Roda dentro do xvfb-run, chamado por test_package.sh. Uso: test_look.py <programa> <pasta vazia>"""
import os
import subprocess
import sys
import time

from test_screen import Screen


def memory(pid: int) -> int:
    """Em MB, a que está no computador agora."""
    with open(f"/proc/{pid}/status") as file:
        return next(int(line.split()[1]) for line in file if line.startswith("VmRSS")) // 1024


def colours(rows: list[bytes]) -> int:
    """Quantas cores diferentes há na tela."""
    return len({pixel for row in rows[::3] for pixel in memoryview(row).cast("I")})


def save(rows: list[bytes], path: str) -> None:
    with open(path, "wb") as file:
        file.write(b"P6 %d %d 255\n" % (len(rows[0]) // 4, len(rows)))
        for row in rows:
            file.write(bytes(row[i + k] for i in range(0, len(row), 4) for k in (2, 1, 0)))


def main(game: str, folder: str) -> None:
    env = {name: os.environ[name] for name in ("DISPLAY", "XAUTHORITY") if name in os.environ}
    env |= {"PATH": "/usr/bin:/bin", "LIBGL_ALWAYS_SOFTWARE": "1", "HOME": folder}
    process = subprocess.Popen([game], cwd="/", env=env, stderr=subprocess.DEVNULL)
    try:
        screen = Screen()

        def wait(what: str, is_done, seconds: float = 30) -> None:
            limit = time.monotonic() + seconds
            while not is_done():
                assert process.poll() is None, f"o programa fechou sozinho ({what})"
                assert time.monotonic() < limit, f"não aconteceu em {seconds} s: {what}"
                time.sleep(0.3)

        last = [b""]

        def is_still() -> bool:
            """Os menus só se redesenham quando algo muda."""
            past, last[0] = last[0], b"".join(screen.rows())
            return past == last[0]

        def menu(*keys: str) -> None:
            """No Alto por software cada quadro demora: a próxima tecla espera a anterior aparecer."""
            for key in keys:
                before = b"".join(screen.rows())
                screen.press(key)
                wait(f"o menu ouvir {key}", lambda: b"".join(screen.rows()) != before, 10)
                wait("o menu parar", is_still, 20)

        def settings() -> str:
            for place, _, files in os.walk(folder):
                if "settings.cfg" in files:
                    with open(os.path.join(place, "settings.cfg")) as file:
                        return file.read()
            return ""

        wait("abrir a janela", lambda: colours(screen.rows()) > 60)
        # O foco dado antes do primeiro quadro faz a primeira tecla se perder.
        time.sleep(0.5)
        assert screen.focus("Deploy de Sexta"), "a janela não aceitou o foco"
        time.sleep(0.5)
        light_memory = memory(process.pid)
        # Opções, a quinta linha é a dos gráficos: de automático (Leve) para Alto.
        for key in ("Down", "Return", "Down", "Down", "Down", "Down", "Return"):
            screen.press(key)
        began = time.monotonic()
        # A barra, e depois as Opções outra vez, com a sala atrás: o que muda e para de mudar.
        before = screen.rows()
        wait("a tela de carregamento", lambda: screen.rows() != before)
        wait("abrir o Alto", lambda: is_still() and memory(process.pid) > light_memory * 1.4 and colours(screen.rows()) > 250)
        took = time.monotonic() - began
        save(screen.rows(), os.path.join(folder, "opcoes-alto.ppm"))
        high_memory = memory(process.pid)
        # Uma qualidade diferente, e um pouco de jogo.
        menu("Down", "Return", "Escape", "Up")
        screen.press("Return")
        time.sleep(2)
        screen.press("w", 1.0)
        time.sleep(1)
        assert process.poll() is None, "o programa fechou sozinho no Alto"
        save(screen.rows(), os.path.join(folder, "jogo-alto.ppm"))
        # Pausa, Opções, e o Leve.
        screen.press("Escape")
        wait("a pausa", is_still, 10)
        menu("Down", "Return", "Down", "Down", "Down", "Down")
        screen.press("Return")
        wait("voltar ao Leve", lambda: memory(process.pid) < high_memory * 0.85)
        time.sleep(1.5)
        back = memory(process.pid)
        save(screen.rows(), os.path.join(folder, "opcoes-leve.ppm"))
        menu("Escape", "Down")
        screen.press("Return")
        wait("sair", lambda: process.poll() is not None, 10)
        assert process.returncode == 0, f"saiu com {process.returncode}"
        saved = settings()
        assert 'graphics=leve' in saved, saved
        assert 'quality=alta' in saved, saved
        assert back < light_memory * 2, f"a memória não voltou: {light_memory} MB antes, {back} MB depois"
        print(f"ok: gráficos trocados sem fechar; Alto pronto em {took:.1f} s; "
              f"memória {light_memory} MB no Leve, {high_memory} MB no Alto e {back} MB de volta")
    except AssertionError:
        save(screen.rows(), os.path.join(folder, "falhou.ppm"))
        raise
    finally:
        if process.poll() is None:
            process.kill()


if __name__ == "__main__":
    main(os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]))
