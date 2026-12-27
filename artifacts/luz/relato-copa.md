# Copa, retângulo azul e salas no plano fixo

## Causas e consertos

1. **Retângulo azul-escuro na copa.** Não era janela: era um **buraco**. Os pedaços do cenário a mais de 36 m
   não se desenham, e ali aparecia a cor de fundo da tela, azulada e sem névoa. Dentro do cone da lanterna
   o escurecimento não cobria esse vazio. Por isso sumia 5 m à frente: a parede oeste entrava nos 36 m.
   Agora o fundo sempre sai na cor do escuro. **Corrige o `relato-preto.md`**, que punha a culpa nas janelas.
2. **Janelas da noite.** Defeito à parte: o céu delas brilhava sozinho (6 trechos de parede usam a peça).
   Agora só as luzes da cidade brilham; o resto da janela só se vê com a lanterna.
3. **Mancha verde.** Reflexo no piso de uma luz do plano sem luminária nenhuma. Eram 7 assim; a decisão de
   cada uma está abaixo, em "Luzes sem fonte".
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

## Luzes sem fonte (decisão, luz por luz)

Regra e tela agora concordam: o Bevy desenha todas as luzes, e um teste cobra uma coisa acesa perto de cada uma.

| Luz (x, z) | Lugar | Decisão |
|---|---|---|
| 0, -79,8 | café da recepção | **fica**: sai das duas cafeteiras, agora com visor aceso (mudou para -1, -80,7) |
| 7,5, -77 | letreiro da recepção | **fica**: ganhou um spot pendurado do teto |
| -4, -71 | sofá da recepção | sai: não há aparelho ali |
| -2, -89,5 | sala de trabalho | sai |
| -61, -143 | copa, jogos | sai |
| -42, -141 | copa, balcões (a verde) | sai |
| -18, -144 | copa, mesas | sai |

Robôs (48 noites de cada): cauteloso venceu 37 antes e 37 depois; descuidado pego 29 antes e 29 depois, com os
mesmos tempos. As capturas deles são todas por barulho, então essa medida não testa a diferença de luz.

## Lampejo dos puzzles

Testado com o diff ainda sem commit da worktree `puzzles`, aplicado só para a foto: a 11 m, sem lanterna, a
estrela aparece e o entorno não muda. Vale conferir de novo depois da junção.
