# Visual retrô (conceito, aguarda aprovação)

Objetivo: horror 3D retrô / low-poly, sem perder a leitura do Daniel ao longe.

## Proposta

| Efeito | Valor de partida |
|---|---|
| Resolução interna | 320×240 de altura equivalente (240 linhas, largura pela tela), ampliação sem suavizar |
| Cor | 5 bits por canal, pontilhado Bayer 4×4 |
| Linhas de tubo | discretas, sem curvatura |
| Névoa | curta e escura, para esconder o fundo |
| Texturas | cenário reduzido para até 256 px |
| Lanterna | menos intensa em terceira pessoa (hoje estoura as costas do Leo) |

- Tudo ligado ou desligado em Opções.
- Fora do escopo: tremor de vértices e textura que entorta.
- Os textos da tela são desenhados depois do filtro, em resolução cheia.

## Referência

O gênero slasher low-poly de PS1. Só o estilo serve de referência: nenhum código, shader, textura,
modelo, cenário ou som de jogo de terceiros entra no projeto. O efeito é escrito do zero em WGSL.

## Pronto quando

Fotos antes e depois nos mesmos pontos aprovadas pelo usuário, o Daniel visível no corredor a 15 m
e os testes passando.
