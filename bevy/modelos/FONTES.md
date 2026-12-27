# De onde vêm os personagens

Os três `.glb` são montados por `gerador/` a partir de assets CC0 do MakeHuman. As medidas do rosto e do corpo foram inventadas a partir da descrição do jogo: nenhuma foto de pessoa e nenhum arquivo do Silent Hill 3.

## O que entra nos arquivos

| O quê | De onde | Autor | Licença |
| --- | --- | --- | --- |
| Malha do corpo, formas do rosto e do corpo, esqueleto `game_engine` | dados do [MPFB 2.0.18](https://extensions.blender.org/add-ons/mpfb/) | equipe do MakeHuman | CC0 ([página da licença](https://static.makehumancommunity.org/about/license.html)) |
| Peles `middleage_caucasian_male` e `young_caucasian_male2`; olhos `high-poly` com `brown_eye`; `teeth_base`; `tongue01`; `eyelashes02`; `eyebrow006` e `eyebrow010`; cabelos `short02` e `short04`; sapatos `shoes04` e `shoes05`; roupa `male_casualsuit02` | [`makehuman_system_assets_cc0.zip`](https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip) | equipe do MakeHuman | CC0 |
| Terno `toigo_male_suit_tie_and_jacket` | [`suits01_cc0.zip`](https://files.makehumancommunity.org/asset_packs/suits01/suits01_cc0.zip), [página original](http://www.makehumancommunity.org/node/1265) | MargaretToigo | CC0 |
| Expressões do rosto | [`faceunits01.zip`](https://files.makehumancommunity.org/functional/faceunits01.zip) | Mika Suominen | CC0 |

A licença de cada asset está escrita no `packs/*.json` dentro do próprio pacote, e foi conferida ali. O mesmo pacote de ternos traz peças vizinhas com cabeçalho AGPL (várias `toigo_male_elegant_suit_*`); nenhuma foi usada, e nenhum arquivo dos assets acima menciona AGPL.

Os sha256 dos quatro arquivos baixados estão em `gerador/preparar.sh`, que recusa um arquivo diferente.

## O que é feito aqui

Pintura da pele, sardas, rugas, barba, sangue e feridas; tecidos, costuras e dobras; mechas do cabelo, bigode e barba; crachá, cordão, celular, caneca e óculos; as animações. Tudo sai de `gerador/*.py`.

## Só ferramenta

O código do MPFB é GPL-3.0-or-later e o Blender é GPL. Servem para montar os arquivos e não vão junto com o jogo.

## Como refazer

Pede o Blender 5.3, `curl` e `unzip`. Sem sudo e sem conta.

```sh
gerador/preparar.sh    # baixa 370 MB para ~/.cache/deploy-de-sexta-modelos e confere
gerador/construir.sh   # grava daniel.glb, monstro.glb e michel.glb aqui
```

## Movimentos do Leo e do Brian

- **Universal Animation Library**, versão Standard (gratuita), de Quaternius.
  <https://quaternius.com/packs/universalanimationlibrary.html>, baixada em 26/12/2026 de
  <https://quaternius.itch.io/universal-animation-library>.
- Licença: **CC0 1.0** (domínio público), <https://creativecommons.org/publicdomain/zero/1.0/>.
- Arquivo: `Universal Animation Library[Standard].zip`, SHA-256
  `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`; usado só
  `Unreal-Godot/UAL1_Standard.glb`.
- Clips: `Idle_Loop`, `Walk_Loop`, `Jog_Fwd_Loop`, `Crouch_Idle_Loop`, `Crouch_Fwd_Loop`.
- `gerador/extrair_ual.py` copia os números para `gerador/movimentos_ual.npz`; `gerador/ual.py` passa para o
  esqueleto e ajusta (passada, altura do quadril, abertura dos braços).

## Padrão PS2 (todos os personagens)

- **O rosto do `leo` vem de uma foto do próprio usuário do projeto**, de frente. A foto não está no repositório:
  só a textura que saiu dela (pele, barba, bigode e cabelo), dentro de `leo.glb`. Para refazer:
  `FOTO_LEO=<caminho> ./construir.sh leo`. Sem a variável, o leo sai com o rosto pintado genérico.
  Os pontos medidos estão em `gerador/foto.py`; perfil e nuca são supostos e pintados.
- Os demais rostos são pintados pelo gerador, sem foto.
- Referência **só de estilo**: "Heather Mason", de deankagura
  (<https://sketchfab.com/3d-models/heather-mason-db579b4213ad4d05a348462da7937b31>), CC BY 4.0; a personagem
  é da Konami. Nenhuma malha ou textura dela está nos modelos; só aparece renderizada em `artifacts/ps2/`.

## Leo e Daniel (valem estes; os trechos anteriores sobre o Leo e o `monstro.glb` são história)

- Malhas (cerca de 1000 triângulos) e texturas (256 px, 48 cores): geradas no Atlas Cloud/Tripo a partir de
  imagens de referência feitas de fotos, a do Leo do próprio usuário e a do Daniel usada com o consentimento
  informado pelo usuário. **As fotos não estão no repositório**; os GLB gerados estão, em
  `origem/leo-tripo.glb` e `origem/daniel-tripo.glb`.
- Esqueleto e clips: `origem/leo-movimentos.glb` (`parado`, `andando`, `correndo`; Mixamo, Adobe; os FBX não
  são redistribuídos) e `origem/daniel-movimentos.glb` (o esqueleto e os clips `parado`, `andando`,
  `correndo` e `agarrando` do `monstro.glb` anterior, sem a malha).
- Conversão: `gerador/leo.py` ajusta escala (Leo 1,86 m; Daniel 2,10 m) e comprimento dos ossos, calcula os
  pesos, separa o que solda a manga ao paletó, desfaz a pose de A, mantém a textura sem suavização e endurece
  a coluna em `andando`/`correndo`. No Daniel abre os braços 7° (barriga); no Leo calcula `agachar`,
  `agachado` e `agachado_andando` (1,15 m por volta) por cinemática inversa.
- Refazer: `blender -b --factory-startup -P gerador/leo.py -- leo` (grava `leo.glb`) ou `-- daniel` (grava
  `monstro.glb`, o arquivo do gerente no jogo). Conferir:
  `blender -b --factory-startup -P gerador/renders.py -- pasta [leo|monstro]`.
- O `construir.sh` não monta o leo nem o monstro, para não sobrescrever estes.

## Animações novas (valem estas sobre o parágrafo acima)

- `parado`, `andando` e `correndo` do Daniel vêm do Mixamo (Adobe), os mesmos três do Leo (`Breathing Idle`, `walking`
  e `running`), passados por `gerador/mixamo.py -- entrada.glb origem/daniel-movimentos.glb pasta parado andando correndo`.
  `leo.py` inclina o tronco, encurta a passada da corrida e abre os braços 9°. `agarrando` é o de antes.
- `mirando_direita` e `mirando_esquerda` do Leo são feitos por cinemática inversa em `leo.py`.

## Gestos, mancar e esconderijo (2026-12-26)

Tudo feito aqui, por código no Blender; nenhum material de fora entrou. A malha, o esqueleto e os demais clips são os
de antes.

- `gerador/gestos.py`: `iluminar`, `ler`, `beber`, `mancando_parado`, `mancando`, `mancando_correndo`, `esconder` e `escondido`
  (a respiração).
  Grava as poses em `gerador/movimentos_gestos.npz`, que o `leo.py` lê.
- `gerador/objetos.py`: o celular e a caneca, presos às mãos (malhas `celular` e `caneca` do `leo.glb`, e o nó `facho`, de
  onde sai a lanterna).
- `gerador/leo.py`: o `agachado` (um joelho no chão, topo da cabeça a 75 cm) e o `agachado_andando` (105 cm). A regra
  de visão conta com essa altura (`HEAD_CROUCHED`, em `rust/src/world/daniel.rs`).

Ações que levam tempo (2026-12-27), também só por código: `cafe`, `cracha`, `chave`, `barra`, `alavanca`, `fusivel`,
`gaveta`, `pe_de_cabra`, `revistar`, `imprimir` e `extintor`, em `gestos.py`, com o `cracha`, a `chave`, o `fusivel`, o
`pe_de_cabra` e o `extintor` de `objetos.py`. O clip não tem duração própria no jogo: anda com o progresso da ação
(`rust/src/world/acts.rs`). Prévias de frente e de lado: `-P gerador/gestos.py -- pasta [clips]`.

Para refazer o `leo.glb` (por exemplo, depois de juntar dois ramos que o mudaram), de `bevy/modelos/`:

```sh
blender -b --factory-startup --python-exit-code 1 -P gerador/leo.py -- leo
# só se alguma pose de gesto mudou, e depois o comando de cima outra vez:
blender -b --factory-startup --python-exit-code 1 -P gerador/gestos.py -- --dados
```

O `gestos.py` parte do `leo.glb` que existe: se a pose `agachado` mudou, rode `leo.py`, `gestos.py --dados` e `leo.py`,
nessa ordem.
