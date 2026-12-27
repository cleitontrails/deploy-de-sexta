# Copa, retângulo azul e salas no plano fixo

## Causas e consertos

1. **Retângulo azul-escuro na copa.** Não era janela: era um **buraco**. Os pedaços do cenário a mais de 36 m
   não se desenham, e ali aparecia a cor de fundo da tela, azulada e sem névoa. Dentro do cone da lanterna
   o escurecimento não cobria esse vazio. Por isso sumia 5 m à frente: a parede oeste entrava nos 36 m.
   Agora o fundo sempre sai na cor do escuro. **Corrige o `relato-preto.md`**, que punha a culpa nas janelas.
2. **Janelas da noite.** Defeito à parte: o céu delas brilhava sozinho (6 trechos de parede usam a peça).
   Agora só as luzes da cidade brilham; o resto da janela só se vê com a lanterna.
3. **Mancha verde.** Reflexo no piso de uma luz do plano sem luminária nenhuma (`rooms.rs`, -42, 2.6, -141).
   Eram **7 luzes** assim, de 29; o Bevy deixou de desenhá-las. **O Daniel continua contando essas luzes**
   para enxergar (a regra não mudou), então há 7 pontos onde ele vê "claro" e o jogador vê escuro.
4. **Corte reto no começo do facho.** A borda de baixo do cone acabava no chão a uns metros. Agora ela desce
   mais suave e há um derramado fraco (12% da lanterna, 6 m, sem sombra). O alcance não mudou. Ainda se vê
   o desenho do facho; ficou mais ligado aos pés. `facho-comeco-antes-depois.jpg` (clareado para comparar).
5. **Sala fechada em plano fixo e esconderijo.** O escuro passa a ter como limite a própria sala: vê-se até as
   paredes e a porta, bem escuro. Fora da sala volta a regra dos 5,4 m. Nas fotos de esconderijo, lanterna
   acesa e apagada saem iguais. O RH é o mais escuro; se for pouco, é `ROOM_LEFT` em `facho.rs`.
6. **Vidro fosco.** Ao longe some no escuro. De perto parecia aceso: baixei o brilho próprio de 0,09 para
   0,015 (`look.rs`). Ainda é mais claro que o reboco, pela cor do material.

## Varredura do andar

`scripts/varredura-de-fundo.sh` fotografa as 41 áreas, a cada 12 m, para os quatro lados, com e sem lanterna,
com o fundo em magenta. Sem o conserto do buraco: **95 de 720 fotos** (todas com a lanterna acesa, em 15
áreas). Com ele: **0 de 720**. Ela pega buraco, não peça que brilhe sozinha; para isso olhei as folhas de fotos.

O telão do auditório tem fundo azul e aparece azul **quando o facho bate nele**. Com a lanterna apagada, das
fotos conferidas a distância, não aparece. Deixei como está.

## Fotos

`copa-antes-depois.jpg`, `esconderijos-antes-depois.jpg`, `salas-antes-depois.jpg`.

## Conferido

`rust/test.sh --tudo` (410), testes do Bevy (58 + 392) e clippy sem avisos, sobre `terceira-pessoa` 29810ec.
Não medi FPS. Não fotografei esconderijo fora de sala fechada.
