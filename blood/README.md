# Deploy de Sexta em Blood

Port do jogo para a linguagem [Blood](https://github.com/anomalyco/blood), com a raylib para janela, vídeo, teclado, mouse e som. Tem o jogo inteiro da versão Godot v0.4.1: a missão do Brian, os três colegas e suas ajudas, o rollback, os pontos de controle, os quatro finais e as opções. A versão principal continua sendo a do Godot, na raiz do repositório; as diferenças estão no fim desta página.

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

O programa procura a pasta `assets` ao lado dele e, se não achar, duas pastas acima (é o caso de `blood/build/`).

As opções ficam em `~/.config/deploy-de-sexta-blood/settings.cfg` (ou em `$XDG_CONFIG_HOME`, se for um caminho completo).

## Pacote para Linux

```sh
./package.sh        # gera build/deploy-de-sexta-blood-linux.tar.gz
./test_package.sh   # extrai em outra pasta e joga no xvfb, com teclas e som falsos
```

O pacote leva o programa e os assets, e abre de qualquer pasta. O sistema precisa ter:

| O quê | Quando |
| --- | --- |
| x86_64 com SSE4.2 (`x86-64-v2`), glibc 2.38 ou mais nova (Ubuntu 24.04, Debian 13, Fedora 39) | sempre |
| `libX11.so.6` (que traz libxcb, libXau e libXdmcp) | ao abrir |
| `libGL.so.1` com OpenGL 3.3, `libXrandr.so.2`, `libXinerama.so.1`, `libXcursor.so.1`, `libXi.so.6` | carregadas ao criar a janela |
| `libpulse.so.0` ou `libasound.so.2` | para ter som; sem elas o jogo abre mudo |

`build.sh` sozinho usa o padrão do Blood, que exige AVX2 (`x86-64-v3`).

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
| E | usar portas, itens, esconderijos, terminal, totem e ramais; confirmar nos menus |
| F | lanterna |
| Esc | pausa; fecha as opções |
| Setas, WASD ou mouse | escolher nos menus e mover as barras das opções |

## Onde está cada coisa

| Pasta | Conteúdo |
| --- | --- |
| `core/` | regras puras: sentidos, fôlego, bateria, patrulha, diretor de tensão e a cabeça do Daniel |
| `world/` | o andar gerado por código, colisão, navegação, jogador, Daniel, colegas, missões, preparo dos sons, robôs que jogam e a simulação sem janela |
| `gfx/` | ligação com a raylib, shaders, renderizador, fonte, HUD e áudio |
| `game/` | menus e fluxo, opções em arquivo, ponto de entrada, capturas e medição |
| `proof.blood` | a prova inicial, um corredor 3D (`./build.sh deploy.proof.main build/proof`) |

## Diferenças em relação ao Godot

- **Som:** o eco, os agudos perdidos com a distância e o abafamento das paredes são calculados ao abrir o jogo, não ao vivo. O eco é mono, e só zumbem as três lâmpadas mais próximas. No máximo três estalam ao mesmo tempo.
- **Perseguição:** o Daniel passa um pouco mais perto dos móveis e alcança todo lugar onde o jogador cabe. No Godot, o fundo do nicho entre os racks dos servidores às vezes escapa.
- **Luz:** as contas são as do shader deste port, não as do Godot. Só a lanterna faz sombra.
- **Menus:** desenhados à mão, sem os controles do Godot.
- **Nomes:** são constantes em `core/names.blood`. Trocar um nome pede recompilar.
- **Windows:** o código compila para `windows-x64`, mas a ligação não foi feita (falta o `lld-link`, as bibliotecas da Microsoft e a raylib para Windows).
