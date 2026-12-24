# Deploy de Sexta em Blood

Port do jogo para a linguagem [Blood](https://github.com/anomalyco/blood), com a raylib para janela, vídeo, teclado, mouse e som. É uma **primeira fatia jogável**, não o jogo inteiro: a versão completa continua sendo a do Godot, na raiz do repositório.

Nesta fatia você começa na mesa, pega o crachá na sala do Daniel e sai pelo leitor do fim do corredor. O Daniel chega de elevador, patrulha, ouve, vê, persegue, procura e revista esconderijos.

## Versões

| O quê | Versão | SHA-256 do arquivo oficial |
| --- | --- | --- |
| Blood | 0.0.22 (`22a8a91f`), Linux x86_64 | `f2189452575967f00d754e8a9c67dc6a915f9d8e8110b65514dcf52547e20b7b` |
| raylib | 6.2, estática, Linux amd64 | `586bbc32f3596d439382b1c5dbc6c1c573eb7e1d00fe92be7d4deb116883720d` |
| Clang | 18 (`clang-18` do Ubuntu 24.04) | pacote do apt |

O Blood ainda é 0.0.x: outra versão pode recusar este código.

## Instalar

Testado só em Ubuntu 24.04 x86_64. Tudo fica em `~/.blood` e `~/.local`; o apt entra apenas para o compilador C.

```sh
sudo apt-get install --no-install-recommends clang-18

# Blood: baixe o instalador da versão fixada, leia e só então execute.
curl -fLo install-blood.sh https://raw.githubusercontent.com/anomalyco/blood/625e8c74f8938a2f727e59770f5039bdccac9a8c/tools/install/install.sh
less install-blood.sh
bash install-blood.sh --version 0.0.22

# raylib estática.
mkdir -p ~/.local/raylib/link && cd ~/.local/raylib
curl -fLO https://github.com/raysan5/raylib/releases/download/6.2/raylib-6.2_linux_amd64.tar.gz
echo "586bbc32f3596d439382b1c5dbc6c1c573eb7e1d00fe92be7d4deb116883720d  raylib-6.2_linux_amd64.tar.gz" | sha256sum -c
tar xzf raylib-6.2_linux_amd64.tar.gz
ln -s ../raylib-6.2_linux_amd64/lib/libraylib.a link/libraylib.a
# Dispensa o pacote libx11-dev: só falta o nome sem versão.
ln -s /usr/lib/x86_64-linux-gnu/libX11.so.6 link/libX11.so
```

`BLOOD_CC` troca o compilador C e `RAYLIB_LINK` troca a pasta dos dois links (veja `env.sh`).

## Compilar, testar e rodar

Dentro de `blood/`:

```sh
./build.sh        # gera build/deploy
./test.sh         # todos os testes; sai com 0 se passarem
./build/deploy    # joga
```

O programa procura a pasta `assets` ao lado dele e, se não achar, duas pastas acima (é o caso de `blood/build/`). Para levar o jogo a outro lugar, copie `build/deploy` e `assets/` juntos. A máquina de destino precisa de X11 e OpenGL 3.3.

Sem monitor, com `xvfb` e Mesa:

```sh
mkdir -p build/shots
LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1280x1024x24" ./build/deploy shots blood/build/shots
LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1280x1024x24" ./build/deploy bench
```

`shots` salva uma imagem de cada situação (a pasta é relativa à raiz do repositório). `bench` percorre o andar com a simulação ligada e mostra o FPS.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD e mouse | andar e olhar |
| Shift | correr |
| Ctrl ou C | agachar |
| E | usar portas, itens, esconderijos e leitor; confirmar nos menus |
| F | lanterna |
| Esc | pausa; sai no título e no fim |
| Q | sair, na pausa |

## Onde está cada coisa

| Pasta | Conteúdo |
| --- | --- |
| `core/` | regras puras: sentidos, fôlego, bateria, patrulha, diretor de tensão e a cabeça do Daniel |
| `world/` | o andar gerado por código, colisão, navegação, jogador, Daniel e a simulação sem janela |
| `gfx/` | ligação com a raylib, shaders, renderizador, fonte, HUD e áudio |
| `game/` | telas, ponto de entrada, capturas e medição |
| `proof.blood` | a prova inicial, um corredor 3D (`./build.sh deploy.proof.main build/proof`) |

## O que falta em relação ao Godot

- Os colegas e tudo o que depende deles: Brian, Gabriel, Michel e Ben Hur, rollback, painel, totem, ramais, pontos de controle, piora do Daniel e finais.
- Menu de opções (volume, tela cheia, sensibilidade) e configurações salvas.
- Sombras da lanterna, balões e luzes da árvore em movimento, telas que mudam.
- Reverberação e abafamento de sons atrás de paredes: aqui eles só ficam mais baixos.
- Versão para Windows.
