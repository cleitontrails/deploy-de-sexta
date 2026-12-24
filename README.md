# Deploy de Sexta

Jogo de terror 3D em primeira pessoa inspirado na vida de dev, com visual de PS1. Para Linux e Windows.

Estado atual: **fase 1 (prova técnica)**. A cena principal é uma sala de teste (`scenes/proof/proof.tscn`), ainda sem jogabilidade.

## Requisitos

- **Godot 4.8-stable** (build padrão, sem .NET), com GDScript tipado. Baixe do [release oficial](https://github.com/godotengine/godot/releases/tag/4.8-stable) e confira o SHA512 contra o `SHA512-SUMS.txt`.
- O comando `godot` no `PATH` (ou a variável `GODOT` apontando para o binário, usada pelos scripts em `tools/`).
- Para screenshot sem monitor (Linux): `xvfb-run` e Mesa (llvmpipe).

## Rodar o jogo

```sh
godot --path .
```

Janela de 960x720, renderização interna em 320x240, renderizador Compatibility. `Esc` sai.

## Testes

```sh
tools/test.sh
```

Roda `--import` e depois cada cena de `tests/`. Sai com código 0 se tudo passar e 1 se algo falhar.

## Screenshot sem monitor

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
