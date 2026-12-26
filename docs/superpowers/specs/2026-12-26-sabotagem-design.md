# Sabotagem: você contra o Daniel

Substitui a campanha de resgate na branch `terceira-pessoa`.

## A partida

1. Sexta à noite, o deploy quebrou. No prédio só há você e o Daniel.
2. Você faz três das quatro sabotagens, em qualquer ordem.
3. O estojo da arma, no corredor principal, destrava. A arma passa a derrubar o Daniel.
4. Tiroteio. Ele cai, você pega o crachá no bolso dele e foge do incêndio.

## Sabotagens

| Sabotagem | Onde | Ação | O Daniel perde |
|---|---|---|---|
| Quadro geral | copa e cozinha | segurar o personagem na tarefa (`E`) | enxerga metade no escuro, o resto da partida |
| Rede | sala de servidores | tarefa (`E`) | o diretor de tensão deixa de escolher a sua região |
| Ponto e e-mail | terminal no RH | tarefa (`E`) | descansa mais depois de cada perseguição |
| Telão | sala de reunião | três botões no painel junto ao elevador | velocidade |

- A tarefa usa a interação atual: `E` começa, o personagem fica parado, `E` de novo cancela. O progresso se mantém.
- Cada sabotagem faz barulho e atrai o Daniel.
- Cada sabotagem concluída o deixa mais furioso: revista mais esconderijos.
- Os disjuntores de setor continuam como hoje (apagam um setor por um tempo). O quadro geral é uma peça nova.

## Arma

- O estojo abre depois da terceira sabotagem. A quarta é opcional e deixa o confronto mais fácil.
- Antes disso não há arma.
- O tiroteio, a mira travada em terceira pessoa e a munição continuam como hoje.

## Ser pego

Volta ao momento da última sabotagem concluída, com o Daniel longe e a fúria correspondente.
Sem nenhuma concluída, recomeça a partida. No tiroteio, volta à abertura do estojo.

## O que sai

Colegas, missões deles, escolta, e o leitor da saída que dependia de quem estava salvo.
Fica no histórico do git. Os modelos dos colegas ficam na pasta, sem uso.

## O que não muda

Câmera híbrida e em terceira pessoa, interação por proximidade, esconderijos, sinais do Daniel,
incêndio e os modelos do Leo e do Daniel.

## Organização

- `rust/src/world/sabotagem.rs`: estado das quatro sabotagens, efeitos sobre o Daniel, abertura do
  estojo e ponto de controle. Só regras, sem desenho.
- `daniel.rs` e `showdown.rs` passam a consultar esse estado.
- Os objetivos na tela e na pausa listam o que falta.

## Testes

- Cada sabotagem aplica o seu efeito e só ele.
- O estojo abre com três, em qualquer combinação, e não antes.
- Ser pego restaura o ponto de controle.
- A partida inteira pelo robô de testes (`bot.rs`): três sabotagens, tiroteio, fuga.

## Fora deste escopo

A versão raylib pode ficar sem desenho para as peças novas, mas precisa continuar compilando.
Falas novas, sons novos e ajuste fino de dificuldade vêm depois de jogar.
