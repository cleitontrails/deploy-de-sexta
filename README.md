# Deploy de Sexta

Jogo de terror 3D em primeira pessoa inspirado na vida de dev, com visual de PS1. Para Linux e Windows.

Estado atual: **fase 4 (Colegas)**. Sexta à noite, o deploy do SGL quebrou e o escritório está vazio, menos os colegas que travaram e o Daniel, que quer um minutinho.

A missão: achar o Brian travado na mesa dele, pegar o crachá na sala do Daniel, fazer o rollback do SGL na sala de servidores e sair com o Brian. O leitor da saída só valida com ele por perto. Com o Brian livre, você escolhe: ir embora (final curto) ou ficar e salvar os outros três, em qualquer ordem. Há um ponto de controle a cada resgate (só na versão Godot: no [port em Rust](rust/README.md), ser pego recomeça do zero) e um final para cada número de salvos.

| Colega | O que o prende | Como soltar | O risco | O que ele deixa (uma vez) |
| --- | --- | --- | --- | --- |
| Gabriel | Gestão de Despesas rejeitou o relatório | achar a nota fiscal na copa e anexar no monitor dele (segure E) | a copa é o cômodo mais claro | pilhas e uma lanterna mais forte por 60 s, que liga no próximo F |
| Michel | reunião sem fim no telão | desligar os três botões do painel, junto ao elevador | cada botão faz barulho, e o último se ouve no andar inteiro | chame por um ramal vermelho com luz verde: ele atrai o Daniel para longe |
| Ben Hur | contrato vencido no Kontrata | renovar no totem do corredor (segure E, três etapas de 6 s) | parado no corredor de vidro, e cada etapa é lida em voz alta | segura uma porta de luz verde por 8 s quando você passa por ela em fuga |

Os salvos vão sozinhos até perto da saída e esperam agachados; o Daniel não liga para eles. Só o Brian segue você. Nenhuma ajuda é necessária para vencer.

Cada colega salvo depois do Brian deixa o Daniel pior: descansa menos, revista mais e anda mais rápido na ronda. Com os quatro salvos, ele guarda a saída até algo o tirar de lá: um barulho longe, a ligação do Michel, uma perseguição que ele perdeu ou o descanso dele.

O Daniel não sabe onde você está: um diretor de tensão só escolhe a região que ele patrulha e lhe dá descanso depois de uma perseguição. Quando perde você de vista, ele pode revistar um esconderijo próximo, sempre avisando antes. Luzes piscando, balões balançando e o celular vibrando são sinais dele.

## Controles

| Tecla | Ação |
| --- | --- |
| WASD e mouse | andar e olhar |
| Shift | correr (gasta fôlego e faz barulho) |
| Ctrl ou C | agachar (silencioso e mais difícil de ver) |
| E | usar: portas, itens, esconderijos, leitor de crachá (segure no terminal de rollback, no monitor do Gabriel e no totem) |
| Ctrl ou C + E | sair do esconderijo sem barulho |
| F | lanterna (gasta bateria e entrega você de longe) |
| Esc | pausa, com o objetivo atual, o que falta para cada colega e as opções |

O objetivo também aparece por alguns segundos na tela sempre que muda. Em **Opções**, no título e na pausa, ficam o volume geral, tela cheia ou janela e a sensibilidade do mouse. Tudo é salvo em `user://settings.cfg`.

## Comportamentos que podem surpreender

- Depois do rollback, o colega espera em pé ao lado da mesa dele, e o gerente pode vê-lo e ir conferir em vez de ir ao barulho dos servidores. A volta até a mesa fica mais perigosa.
- As missões dos três só respondem depois do rollback. Antes disso, dá para pegar a nota fiscal, e o resto recusa sem se gastar.
- Quando os sistemas voltam, a sala de reunião se tranca por fora até o contrato ser renovado. Por dentro ela sempre abre, e o Daniel passa.
- A renovação guarda as etapas assinadas; a etapa largada no meio se perde aos poucos.
- Cada resgate tranca a saída de novo, mesmo já aberta ou com o Daniel a caminho: a aprovação vale só para quem estava salvo naquela hora. O leitor volta a funcionar na hora.
- Na versão Godot, pilhas já pegas não voltam depois de um ponto de controle.
- Sem crachá, o terminal de rollback recusa, mas não se gasta. A porta da sala de servidores só exige crachá por fora.
- O tempo da tela final soma todas as tentativas desde o título. No port em Rust, conta só a última partida.
- O [port em Rust](rust/README.md) tem um andar com o dobro do tamanho, é bem mais escuro e traz outros jeitos de despistar o Daniel. Lá, o Michel está na reunião grande e o Gabriel no financeiro, os dois na ala leste, e o final tem uma escolha a mais: fugir ou pegar uma arma e derrubar o Daniel.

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

Para medir o equilíbrio com robôs em várias sementes (tipo, primeira semente, quantidade):

```sh
godot --headless --path . --fixed-fps 60 res://tools/mission_stats.tscn -- cautious 1 10
```

Os tipos são `cautious` (cuidadoso), `careless` (corre com a lanterna ligada) e `newcomer` (não conhece o andar). Depois da quantidade cabem `all` (salva os quatro, em ordem que muda com a semente), `alone` (idem, sem usar as ajudas), `early` (com um dos dois: abre a saída logo após o Brian), `once` (para na primeira captura) e `verbose`.

## Contorno de um defeito do Godot

`scripts/audio_guard.gd` é um autoload que pega e solta a trava de áudio uma vez por quadro. Sem ele, a thread de áudio do Godot 4.8 pode ler memória já liberada e derrubar o jogo com sinal 11 ([godot#124217](https://github.com/godotengine/godot/issues/124217)). Remova-o quando o motor for atualizado para uma versão com a correção.

## Ajustes e assets

- **Nomes** (empresa, gerente, colegas e sistemas): só em `resources/names.tres`. Os textos usam marcadores como `{manager}` e `{deploy_system}` (lista em `scripts/core/game_names.gd`); um teste falha se um nome aparecer escrito em outro lugar.
- **Equilíbrio do jogo**: `resources/tuning/*.tres` (jogador, Gerente, ritmo, diretor de tensão, companheiro, resgates e ajudas em `colleagues.tres`, escalada em `escalation.tres`). Os campos e os valores padrão ficam em `scripts/tuning/`.
- **Visual PS1**: tremor de vértices e mapeamento afim em Configurações do Projeto > Shader Globals; cores, dithering e vinheta no material de `Post/Filter` em `scenes/game/game.tscn`; neblina em `resources/office_environment.tres`.
- **Nível**: `godot --headless res://tools/build_level.tscn` regrava `scenes/level/*.tscn`, `scenes/coworkers/*.tscn`, o corpo do Gerente, os materiais e o navmesh. A planta fica em `tools/build_level.gd`, os personagens em `tools/people_kit.gd` e as funções de geometria em `tools/level_kit.gd`. Edições feitas à mão nesses arquivos se perdem.
- **Texturas, fonte e sons**: `python3 tools/generate_textures.py`, `generate_font.py` e `generate_sounds.py`. Veja `CREDITS.md`.

## Exportar

```sh
tools/export.sh
```

Gera `build/linux/deploy-de-sexta.x86_64` e `build/windows/deploy-de-sexta.exe`, com o pck embutido. Requer os export templates do Godot 4.8.

## Screenshots da fatia

```sh
tools/capture_slice.sh artifacts/fase4            # todas as cenas
tools/capture_slice.sh artifacts/fase4 captura    # só uma
tools/capture_slice.sh --bench 15                 # FPS com o Gerente e o companheiro ativos, em sete vistas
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

## Personagens

O Gerente e os quatro colegas são caricaturas em blocos feitas só a partir de descrições escritas. Nenhuma foto foi usada, nem como textura. O jogo é privado.
