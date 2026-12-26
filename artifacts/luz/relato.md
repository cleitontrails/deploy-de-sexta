# Visão mais curta e lanterna mais longa

Branch `leonardoksn/luz`, com `terceira-pessoa` (2e57065) mesclada. Sem push. O jogo não foi aberto na tela: ninguém jogou, só há fotos e testes.

## A causa

A névoa fechava tudo a 9 m, com ou sem lanterna. O facho tinha 13 m de alcance nas regras, mas o que passava dos 9 m nunca aparecia.

## Números

| | Antes | Depois |
| --- | --- | --- |
| Sem lanterna: névoa (começa → fecha) | 1,5 → 9 m | 1,2 → **5,4 m** (60%) |
| Com lanterna: névoa | 1,5 → 9 m | 3,5 → **19 m** |
| Daniel nas fotos, lanterna acesa | some entre 7 e 9 m | visível, mas fraco, a 9 e 11 m; um vulto quase apagado a 13,5 m |
| Alcance da luz da lanterna no Bevy | 13 m | 20,8 m (a queda continua com o quadrado da distância) |
| Sem pilha (luz do celular): névoa | 9 m | 7,5 m |
| Durante o incêndio | 9 m | pelo menos 9 m |
| Luz de rebote em volta do jogador | alcance 9 m | 5,4 m |
| Luz ambiente, retrô / sem retrô | 0,07 / 0,09 | 0,062 / 0,08 |
| Força da lanterna em terceira pessoa | 0,7 | 0,9 (também fica 29% mais forte de perto) |

- A poeira acesa do facho não ficou mais comprida, para não encher a névoa.
- Nas fotos de perto (banheiro e parede clara) não vi estouro.
- Corte por distância (`andar.rs`): desenha até 36 m, em pedaços de até 9 m. A névoa mais longa fica a uns 23 m da câmera, então nada deve surgir do nada. Conferi pela conta, não andando no jogo.

## O que mudou nas regras

A luz que chega 1,5 vez mais longe é vista de 1,5 vez mais longe: `flashlight_range_factor` foi de 1,4 para **2,1**. Nenhum outro número do Daniel mudou.

| Daniel vê você | Antes | Depois |
| --- | --- | --- |
| Lanterna acesa, patrulhando | 10,5 m | 15,75 m |
| Lanterna acesa, perseguindo | 14 m | 21 m |
| Sem pilha (celular) | 10,5 / 14 m | igual (`phone_range_factor` 1,4) |
| Sem lanterna | 7,5 / 10 m | igual |

Ele também percebe mais depressa: à mesma distância, a dúvida dele agora enche mais rápido.

## Robôs: a partida ficou bem mais difícil para quem anda com a luz acesa

| Partidas inteiras | Antes | Depois |
| --- | --- | --- |
| Cauteloso, 48 noites: vitórias / capturas | **39 / 9** | **23 / 25** |
| Descuidado, 8 noites: vitórias / capturas | 3 / 5 | 2 / 6 |
| Capturas com motivo "lanterna" (os dois robôs) | 0 | 11 |

| Fuga, 198 perseguições: escapa | Antes | Depois |
| --- | --- | --- |
| Foge e se esconde | 57% | 56% |
| Só corre | 62% | 62% |
| Bate portas | 59% | 59% |
| Com café | 73% | 73% |

"Antes" foi medido na base 596d54e. "Depois" é igual antes e depois do merge de `terceira-pessoa`. O teste exige 16 vitórias em 48 e passa, com folga menor. O robô não apaga a lanterna para se esconder; uma pessoa pode apagar, então o efeito real tende a ser menor, mas isso não foi medido. Não compensei nada.

## FPS

`medir`, sem janela, 1920x1080, com outros agentes compilando (carga de 20 a 39 em 16 núcleos). Mediana do quadro em ms, três rodadas alternadas:

| Cena | Antes | Depois |
| --- | --- | --- |
| parado | 35,5 · 26,9 · 28,3 | 16,8 · 25,5 · 34,6 |
| daniel | 18,2 · 28,0 · 38,6 | 30,5 · 27,4 · 24,5 |

A variação entre rodadas é maior que a diferença entre antes e depois: **não dá para afirmar nada** além de que não apareceu uma piora clara. Vale medir de novo com a máquina livre.

## Verificação

- `./test.sh --tudo` em `rust/`: 335 testes e clippy, passam. Nenhum limite afrouxado; há um teste novo para o alcance do facho e do celular.
- `cargo test --workspace` (362 passam, 22 lentos ignorados como sempre), `cargo build --release` e clippy em `bevy/`: passam.
- `cargo fmt --check` acusa diferenças só em arquivos que não toquei.

## O que precisa do seu olho

1. **Dificuldade.** Se 23 em 48 for duro demais, dá para escolher um fator entre 1,4 e 2,1.
2. **Escuro sem lanterna.** Em salas fechadas quase só se vê o que está ao lado (`rh`, `juridico`). Pode ter passado do ponto.
3. **Fora do facho.** A névoa não distingue o cone: com a lanterna acesa, o que já tem luz própria ou ambiente também aparece mais longe, dos lados.
4. **Longe sem lanterna.** Lâmpadas, telas, placas de saída distantes e o celular do Daniel somem além de 5,4 m. Ele vê você a 7,5 m antes de você vê-lo.
5. **Versão raylib (`rust/`).** Usa as mesmas regras, mas o visual dela não mudou: lá o Daniel enxerga a lanterna de mais longe sem o facho ter crescido.

## Fotos

- `lado-a-lado-terceira-pessoa.jpg` e `lado-a-lado-primeira-pessoa.jpg`: antes à esquerda, depois à direita. Mesas, corredor principal, copa, RH e jurídico, apagada e acesa.
- `regua-9-11-13m.jpg`: Daniel a 9, 11 e 13,5 m, antes em cima e depois embaixo.
- `fotos/`: as imagens separadas. As pastas `-1a` são em primeira pessoa.
