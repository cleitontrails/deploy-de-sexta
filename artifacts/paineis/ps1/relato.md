# Figuras pintadas na grade do PS1

À esquerda antes, à direita depois, em 1280x720 e 1920x1080: `90-painel-*-mouse-*`, `82-mapa-*` (duas páginas da
planta) e `92-papel-postit-*`. Só depois, em 1280x720: os outros 14 objetos (`92-papel-*`) e o erro em cada painel.

## O rebaixamento

- `rust/src/gfx/coarse.rs`. Quem pinta entrega a figura inteira a `coarse::figure`; ao desenhar, `rl::draw_texture`
  a troca pela versão com um ponto por medida do bloco (427x240 em 1280x720, 480x270 em 1920x1080), ampliada sem
  filtro. Cor de 5 bits por canal, com o mesmo pontilhado 4x4 do 3D. Beirada em degrau, sombra e clarão em trama.
- Passam por ele: os quatro painéis e as peças soltas, o papel ao lado, o cursor, o realce, a planta e os 15 objetos
  de `pistas`. As letras da interface e os ícones não passam.
- Em 1920x1080 o andar usa 240 linhas e as figuras 270: é a escala inteira mais próxima da interface.

## O que mudou no desenho

- Menos arranhões, e mais largos; sem os parafusos miúdos dos disjuntores; brilho especular mais largo e fraco.
- Planta: nomes das salas de 18 para 30 (menores onde não cabem) e em negrito, notas à mão maiores, hachura mais
  aberta, e o lápis para em volta das palavras. DESPENSA vira "DESP." onde o nome não cabe.
- Peças, cabos, tremor e cursor andam de ponto em ponto; o realce pulsa em degraus.

## Junção com `pistas`

- `gfx/panel.rs` saiu: o painel é o meu, o conteúdo é o de lá. O papel ao lado mostra o que os objetos lidos
  disseram; sem nenhum lido, o que o painel pede, a suspeita do Leo e "Errar aqui faz barulho.".
- `Cue::Mistake` toca o zumbido de recusa (`audio/player.rs`, 8 dB); o tremor, o clarão e o "Erro" vêm de
  `panel_alarm`, ligado no mesmo instante. O som não foi ouvido, só ligado.

## Fora do meu território

- `gfx/paper.rs`: além do rebaixamento, os tamanhos e o lápis acima. **O branch `acoes` também mexe neste arquivo.**
- `world/paper_map.rs`: só a forma curta "DESP.".
- `gfx/sheets.rs` (`pistas`): letra de máquina em negrito, e-mail e meses da escala maiores, "folga" virou um X.
  Nenhuma frase das pistas mudou.

## Conferido

- `rust/test.sh` e, em `bevy/`, testes e clippy com `-D warnings`. A suíte lenta não rodei.
- Fotos também na raylib, numa janela que o gerenciador redimensionou para 948x1024.
