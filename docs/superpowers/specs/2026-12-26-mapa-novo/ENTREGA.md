# Mapa novo — entrega para quem implementa

Mapa desenhado e aprovado pelo usuário em 2026-12-26: `meu-mapa.json` (nesta pasta, 498 itens).
Ele substitui o mapa atual de `rust/src/world`, que o Bevy compila via `bevy/nucleo/src/lib.rs`.
Os PNGs desta pasta são rascunhos antigos, descartados: não usar.

Editor visual: https://claude.ai/artifact/LGM9RbDVWjHr7gMzz4CRxn (botão "Carregar um mapa copiado").

## Formato

- Unidade: metro. Norte é `y` negativo. `x,y` de uma área é o canto superior esquerdo.
- `area.kind`: `sala`, `corredor`, `aberto`, `mesas` (qualquer móvel: o `name` diz qual), `vidro`, `parede`.
- `porta`: ponto central; `v: true` = em parede vertical.
- `marcador.mark`: `inicio`, `saida`, `elevador`, `arma`, `item`, `fogo`, `esconderijo`.
- O campo `notas` e os `note` descrevem o que cada ambiente tem. Ler todos.

## Pontos a resolver na implementação

- **Escala das mesas:** no desenho têm 2,5 × 1,5 m; no jogo, 1,4 × 0,75 m. Manter posição e
  arranjo, e ajustar o tamanho com o usuário se ficar muito vazio.
- **Tamanho:** cerca de 98 × 153 m, grande para a névoa atual. A copa passa das salas grandes
  de propósito (pedido do usuário); ela tem três ambientes com divisórias de vasos.
- **Portas:** nem toda sala tem porta desenhada (ex.: parte de cima da TI é aberta, de propósito).
  Conferir Despensa, banheiros e depósito antes de fechar as paredes.
- **Sabotagens:** só o quadro geral tem marcador (ponta esquerda da copa). O telão está no
  auditório e há nota "reiniciar o SGL" na TI. Posição de rede e ponto: perguntar.
- **Crachá:** há uma nota "crachá do Daniel" no banheiro masculino, mas a história atual tira o
  crachá do Daniel derrubado. Perguntar qual vale.
- **Branch:** o trabalho mais recente do jogo está em `terceira-pessoa` (4035ff5), com a
  transição de porta. Partir dela.
