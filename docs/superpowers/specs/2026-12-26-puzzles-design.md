# Puzzles nas sabotagens

Parte 2 da [expansão do jogo](2026-12-26-expansao-do-jogo-design.md). Vale para a versão Rust +
Bevy, sobre a branch `terceira-pessoa`.

## Objetivo

As sabotagens deixam de ser "segurar `E`". Cada uma abre um painel em close e pede uma resposta que
está em papéis espalhados pelo andar.

## O painel

- Uma tela por cima do jogo, no molde da mochila: o jogo e o tempo continuam, o Daniel anda e ouve.
- Sem mouse: `WASD` ou setas movem, `E` age, `Esc` sai. `Tab` e `B` também saem, já abrindo o
  celular ou a mochila.
- Com o painel aberto não se anda. Agachar e a lanterna continuam valendo.
- O agarrão e o começo do incêndio fecham o painel.
- Sair mantém o que já foi feito. Voltar ao ponto de controle mantém os papéis lidos.

## As quatro peles

| Sabotagem | Pele | O que se faz | Errar |
|---|---|---|---|
| Ponto e e-mail | terminal | escolher 4 dígitos (cima/baixo muda, lados trocam de casa) e `E` | os dígitos ficam |
| Rede | cabos | pegar cada um dos 4 cabos e ligar em uma das 4 portas; confere quando os 4 estão ligados | os 4 soltam |
| Quadro geral | disjuntores | subir as 6 alavancas na ordem certa; cada certa fica | todas caem |
| Telão (opcional) | teclado | digitar 4 dígitos; confere no quarto | apaga |

- Solução sorteada a cada partida, pela semente, sem mexer no sorteio do resto da noite.
- Errar faz o barulho de uma sabotagem: o Daniel vai lá, e antes de chegar ao andar ele se apressa.
- Resolver vale o que valia: efeito, barulho, contador de sabotagens e ponto de controle.

## Papéis

Sete, um por pista. Ler abre o papel no painel; dali em diante ele está no celular, na página
**Pistas** (o clique passa por mapa, notas e pistas). Lugares provisórios, todos abertos:

| Papel | Lugar | Depois das partes 1 e 3 |
|---|---|---|
| Senha do ponto, começo | bancada das máquinas velhas, na TI | fica |
| Senha do ponto, fim | parede oeste do Jurídico, ao lado do armário | vai para o armário do pé de cabra |
| Diagrama dos cabos | mesa das quatro telas, na TI | vai para a estante |
| Ordem dos disjuntores, 3 pedaços | mesas de 3 das 12 salas de vidro abertas, sorteadas | fica |
| Senha do telão (post-it) | parede do palco, no auditório | fica |

- A sala de vidro que pede chave fica fora do sorteio.
- Enquanto falta um papel, o painel diz onde procurar, descrevendo o lugar pelo que se vê, sem nome
  de setor.
- Os papéis só respondem com luz, como os itens, e brilham um pouco para não se confundir com o lixo
  de papel no chão.

## Estado

Tudo o que o salvamento (parte 3) precisa está em `Puzzles` (`rust/src/rules/puzzle.rs`): os sete
"lido", os dígitos do terminal e do teclado, as portas ligadas e quantas alavancas subiram. As
soluções saem da semente. O painel aberto e o cursor não se salvam.
O salvamento da parte 3 grava esses campos no lugar do progresso de segurar `E` e dos três botões do
telão, que deixaram de existir; um arquivo antigo abre, com os painéis zerados.

## Testes

- Regras: toda semente sorteada tem solução e ela é alcançável só com as ações do painel.
- Andar: para várias sementes, um robô chega a pé a cada papel e o lê, e depois resolve cada painel
  usando só o que leu.
- Os robôs jogam a noite inteira lendo as pistas.

## Fora desta parte

Alas, trancas, pé de cabra (parte 1), salvar (parte 3), o que o Daniel faz com o barulho de puzzle
(parte 4b: o último lugar fica em `Office::puzzle_noise`), papéis de história (parte 7).
