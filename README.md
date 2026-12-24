# Deploy de Sexta

Jogo de terror 3D em primeira pessoa inspirado na vida de dev, com visual de PS1. Para Linux e Windows.

Estado atual: **fase 2 (fatia de medo)**. Uma fatia jogável para responder a uma pergunta: fugir do Gerente dá medo? Sexta à noite, o deploy quebrou e o escritório está vazio. Pegue seu crachá na sala do Gerente e saia pelo fim do corredor.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD e mouse | andar e olhar |
| Shift | correr (gasta fôlego e faz barulho) |
| Ctrl ou C | agachar (silencioso e mais difícil de ver) |
| E | usar: portas, itens, esconderijos, leitor de crachá |
| F | lanterna (gasta bateria e entrega você de longe) |
| Esc | pausa, com a sensibilidade do mouse |

## Requisitos

- **Godot 4.8-stable** (build padrão, sem .NET), com GDScript tipado. Baixe do [release oficial](https://github.com/godotengine/godot/releases/tag/4.8-stable) e confira o SHA512 contra o `SHA512-SUMS.txt`.
- O comando `godot` no `PATH` (ou a variável `GODOT` apontando para o binário, usada pelos scripts em `tools/`).
- Para screenshot sem monitor (Linux): `xvfb-run` e Mesa (llvmpipe).

## Rodar o jogo

```sh
godot --path .
```

Janela de 960x720, renderização interna em 320x240, renderizador Compatibility. Use fones de ouvido.

## Testes

```sh
tools/test.sh
```

Roda `--import` e depois as cenas de `tests/` em paralelo, com a simulação andando por quadros de física. Sai com código 0 se tudo passar e 1 se algo falhar.

## Ajustes e assets

- **Equilíbrio do jogo**: `resources/tuning/*.tres` (jogador, Gerente e ritmo). Os campos e os valores padrão ficam em `scripts/tuning/`.
- **Visual PS1**: tremor de vértices e mapeamento afim em Configurações do Projeto > Shader Globals; cores, dithering e vinheta no material de `Post/Filter` em `scenes/game/game.tscn`; neblina em `resources/office_environment.tres`.
- **Nível**: `godot --headless res://tools/build_level.tscn` regrava `scenes/level/*.tscn`, o corpo do Gerente, os materiais e o navmesh. Edições feitas à mão nesses arquivos se perdem.
- **Texturas, fonte e sons**: `python3 tools/generate_textures.py`, `generate_font.py` e `generate_sounds.py`. Veja `CREDITS.md`.

## Exportar

```sh
tools/export.sh
```

Gera `build/linux/deploy-de-sexta.x86_64` e `build/windows/deploy-de-sexta.exe`, com o pck embutido. Requer os export templates do Godot 4.8.

## Screenshots da fatia

```sh
tools/capture_slice.sh artifacts/fase2            # todas as cenas
tools/capture_slice.sh artifacts/fase2 captura    # só uma
tools/capture_slice.sh --bench 15                 # FPS com o Gerente patrulhando
```

## Screenshot de uma cena qualquer

```sh
tools/run_headless.sh artifacts/fase1-proof.png res://scenes/proof/proof.tscn
```

O terceiro argumento, opcional, mede o FPS pelo número de segundos informado. Os três argumentos têm padrão (`artifacts/screenshot.png`, a cena de prova, sem medição). O PNG sai na resolução interna (320x240).

O comando que o script executa, a partir da raiz do repositório (depois de um `godot --headless --import`):

```sh
LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe \
  xvfb-run -a -s "-screen 0 1280x1024x24" \
  godot --path . --rendering-driver opengl3 --audio-driver Dummy \
  res://tools/screenshot.tscn -- res://scenes/proof/proof.tscn "$PWD/artifacts/fase1-proof.png" 0
```

O aviso sobre V-Sync não suportado é esperado no Xvfb.
