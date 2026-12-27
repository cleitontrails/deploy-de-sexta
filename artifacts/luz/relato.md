# Visão e lanterna: três versões

Branch `leonardoksn/luz`, com `terceira-pessoa` (ce990a0) mesclada. Sem push. O usuário jogou a versão 3bfa8bb e pediu lanterna mais curta e mais estreita; é a "nova" abaixo. **A nova ainda não foi jogada**: só há fotos e testes.

- **original**: a base 596d54e. A névoa fechava tudo a 9 m, com ou sem lanterna.
- **3bfa8bb**: sem lanterna 5,4 m, com lanterna 19 m, para todos os lados.
- **nova**: sem lanterna 5,4 m, com lanterna 13 m e **só dentro do cone**, que ficou um terço mais estreito.

## Números para comparar

| | original | 3bfa8bb | nova |
| --- | --- | --- | --- |
| Névoa sem lanterna (começa → fecha) | 1,5 → 9 m | 1,2 → 5,4 m | 1,2 → 5,4 m |
| Névoa com lanterna | 1,5 → 9 m | 3,5 → 19 m | **3 → 13 m** |
| Onde a névoa abre | igual para todos os lados | igual para todos os lados | **só no cone**; fora dele, como apagada |
| Abertura do facho (total) | 54° | 54° | **36°** |
| Abertura sem pilha (celular) | 72° | 72° | 48° |
| Alcance da luz no Bevy | 13 m | 20,8 m | **14,3 m** |
| Daniel vê a lanterna (patrulha / perseguição) | 10,5 / 14 m | 15,75 / 21 m | **10,9 / 14,5 m** |
| `flashlight_range_factor` | 1,4 | 2,1 | **1,45** |

Sem pilha, a névoa fecha a 7,5 m e o Daniel usa 1,4 (10,5 / 14 m). Sem lanterna ele vê a 7,5 / 10 m, como sempre. No incêndio a névoa abre pelo menos até 9 m.

Na foto do banheiro, a mancha na parede ficou com cerca de dois terços da largura anterior. Para pedir "mais" ou "menos": os metros estão em `TORCH` (`bevy/src/camera.rs`), a abertura em `NARROW` (`bevy/src/luzes.rs`), e o que o Daniel vê em `rust/src/rules/tuning.rs`.

## Sobre o fator do Daniel

A coordenação pediu cerca de 1,45 a 1,5, e usei **1,45**. Pela conta do primeiro pedido (vista de 1,5 vez mais longe o que chega 1,5 vez mais longe), 13 m contra os 9 m antigos daria 2,0. Com 1,45, a lanterna entrega você quase como na original.

## Robôs

| Partidas inteiras (vitórias / capturas) | original | 3bfa8bb | nova |
| --- | --- | --- | --- |
| Cauteloso, 48 noites | 39 / 9 | 23 / 25 | **38 / 10** |
| Descuidado, 8 noites | 3 / 5 | 2 / 6 | 2 / 6 |

| Fuga, 198 perseguições: escapa | original | 3bfa8bb | nova |
| --- | --- | --- | --- |
| Foge e se esconde | 57% | 56% | 56% |
| Só corre | 62% | 62% | 62% |
| Bate portas | 59% | 59% | 58% |
| Com café | 73% | 73% | 73% |

A coluna "nova" foi medida depois do último merge, que também mudou a visão do Daniel (altura da cabeça desenhada); as outras duas, antes dele.

## O que precisa do seu olho

1. **Chão perto.** Com o facho estreito e apontado para a frente, ele só toca o chão a uns 5 m (antes, uns 3 m). O entorno depende da luz de rebote.
2. **Daniel a distância.** Fraco a 9 m, quase nada a 11 m, nada a 13,5 m.
3. **Escuro sem lanterna.** Não mudou desde 3bfa8bb: salas fechadas ficam quase pretas.
4. **Vidro e poeira.** São desenhados por cima da máscara; um vidro longe e fora do cone pode aparecer de leve. Não vi nas fotos.
5. **Versão raylib (`rust/`).** Recebe a regra (1,45), mas não o cone estreito nem a névoa nova.

## Como o cone funciona

A névoa do Bevy é igual para todos os lados. Ela agora vai até 13 m, e um passo de tela inteira (`bevy/src/facho.rs`) devolve a névoa curta a tudo que está fora do cone, pela profundidade de cada ponto.

## FPS

`medir`, sem janela, 1920x1080, com outros agentes trabalhando (carga de 36 a 62 em 16 núcleos). Mediana do quadro em ms, três rodadas, com o passo do cone desligado (`DEPLOY_SEM=facho`) e ligado:

| Cena | Desligado | Ligado |
| --- | --- | --- |
| parado | 28,3 · 35,0 · 25,4 | 31,4 · 34,6 · 24,7 |
| daniel | 39,0 · 35,2 · 28,0 | 39,8 · 31,9 · 28,7 |

Não há custo que apareça acima da variação da máquina.

## Verificação

- `./test.sh --tudo` em `rust/`: 336 testes e clippy, passam. O teste do alcance do facho foi ajustado para 1,45; nenhum limite de robô mudou.
- `cargo test --workspace` (365 passam, 22 lentos ignorados como sempre), `cargo build --release` e clippy em `bevy/`: passam.
- `cargo fmt --check` acusa diferenças só em arquivos que não toquei.

## Fotos

Tiradas antes do último merge: o Leo aparece sem as animações novas. A luz é a mesma.

- `lado-a-lado-terceira-pessoa.jpg` e `lado-a-lado-primeira-pessoa.jpg`: colunas original, 3bfa8bb, nova. Mesas, corredor principal, copa, RH e jurídico, apagada e acesa.
- `regua-9-11-13m.jpg`: Daniel a 9, 11 e 13,5 m, nas três.
- `fotos/`: as imagens separadas (`antes` é a original, `depois` é 3bfa8bb, `nova`). As pastas `-1a` são em primeira pessoa.
