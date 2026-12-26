# Visual retrô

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

`~/Projects/game-terror` (jogo Unity; o usuário informa que é de código aberto):
`PixelNostalgia.cs` (janela 256×240, Bayer, bits por canal) e `CRT.cs`. Os shaders não estão na
pasta; o efeito será escrito em WGSL. Conferir a licença do repositório de origem antes de distribuir.

## Pronto quando

Fotos antes e depois nos mesmos pontos aprovadas pelo usuário, o Daniel visível no corredor a 15 m
e os testes passando.

## Revisão aprovada (vídeo `~/Downloads/game-video-editado.mp4`)

Vale sobre a proposta acima onde houver diferença. Decisão: reescrever em Rust, usando o código do
`game-terror` como referência; sem migrar para Unity.

1. Imagem: 240 linhas, cor reduzida, uma cor forte por ambiente e menos escuridão.
2. Personagens: Leo e Daniel com cerca de 1.500 triângulos e textura de 128 px, convertidos dos atuais.
3. Diálogos em caixa, com nome em amarelo e texto digitado; close em quem fala; abertura em cenas.
4. Câmeras por cômodo, mais altas, mantendo a volta à câmera que segue quando o Daniel se aproxima.
