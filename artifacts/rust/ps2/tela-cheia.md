# Tela inteira em qualquer proporção

O jogo em Rust abre na tela inteira e a preenche em 4:3, 5:4, 16:10, 16:9 e 21:9, no Alto e no Leve, sem faixas e sem esticar. Numa tela mais larga vê-se mais dos lados; de cima a baixo, o mesmo. Em Opções, "Tela" troca para janela, que agora muda de tamanho.

| Imagem | O que mostra |
| --- | --- |
| `tela-proporcoes.jpg` | a mesma cena em 4:3, 16:9 e 21:9, no Alto |
| `tela-16x9.jpg`, `tela-21x9.jpg` | mapa, senha com as notas, mochila e incêndio, no Alto |
| `tela-leve-16x9.jpg` | doze situações no Leve, em 1920x1080 |

## O que foi conferido

- **Tela:** 1920x1080, 1366x768, 1680x1050, 2560x1080 e 1024x768, e janelas de sete formas. A imagem chega às quatro bordas, os pixels são quadrados e o mouse acerta os menus depois de cada mudança de tamanho.
- **Alto:** doze mudanças de tamanho seguidas, com o jogo aberto; a memória ficou entre 308 e 324 MB.
- **Descarte atrás das paredes:** 600 imagens por proporção, com e sem o descarte. Na pior, 17 pixels mudam: são frestas do tremor de vértices do Leve.

A última conferência achou um erro antigo, que também existia em 4:3: a parede norte da Mesas Oeste sumia para quem estava na sala. Foi corrigido.

## Custo no Leve, sem placa de vídeo

Tempo de cada quadro com o Daniel perseguindo, em 10 s por medida:

| Janela | Mediana | 99% |
| --- | --- | --- |
| 960x720, antes | 13,3 ms | 22,8 ms |
| 960x720 | 13,9 ms | 37,3 ms |
| 1600x900 | 21,6 ms | 37,5 ms |
| 1920x1080 | 21,6 ms | 34,9 ms |

O limite para 30 quadros por segundo é 33 ms. O teste foi feito por software, sem gerenciador de janelas; falta ver a tela inteira e o redimensionamento num monitor e numa placa de verdade.
