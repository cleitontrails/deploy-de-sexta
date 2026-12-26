# Vida do Leo e agarrão que não mata de primeira

Parte 4a da [expansão do jogo](2026-12-26-expansao-do-jogo-design.md). Vale para a versão Rust +
Bevy. É feita sobre o mapa novo: a implementação parte da branch `mapa-impl`, que já tem a planta, a
navegação e os testes adaptados.

## Objetivo

Hoje o Daniel encerra a partida ao alcançar o Leo. Com a noite mais longa, isso passa a irritar. O
Leo ganha vida, e o primeiro agarrão vira um susto com custo.

## Vida

- Quatro quartos, começando cheia. Não há número nem barra na tela.
- A vida não volta sozinha.
- Com metade ou menos: a imagem perde cor, a respiração do Leo pesa e ele anda curvado, se houver
  clip para isso; sem clip, ficam só a imagem e o som.
- Com um quarto: o efeito fica mais forte e as bordas da tela pulsam. Nesta parte a vida só
  assume os valores cheia, metade e zero, porque o único dano é o do Daniel; o estado de um quarto
  só aparece com os fracos (parte 6). A regra já o aceita; o efeito dele pode ficar para lá.
- A perda de cor com metade da vida é parcial: o jogador pode passar muito tempo assim, e a cor
  forte de cada ambiente precisa continuar legível.
- Estar ferido não muda velocidade, barulho nem controles.

## Agarrão

- A condição é a de hoje (`can_catch`), sem mudança.
- Começa uma cena de cerca de 1,5 s: a câmera fecha nos dois, o Daniel agarra, o Leo empurra e se
  solta. O jogador não aperta nada. Em primeira pessoa não há corte: a câmera treme e é empurrada
  para trás.
- O Leo perde dois quartos.
- Se sobrar vida: o controle volta, o Daniel fica parado por 2,5 s e não pode agarrar por 5 s
  contados do agarrão. Depois ele segue perseguindo, sabendo onde o Leo está.
- Se não sobrar: tela de captura, como hoje.
- Ser arrancado de um esconderijo conta como agarrão. O Leo termina a cena do lado de fora.
- O celular, a mochila e qualquer tarefa em andamento se fecham quando o agarrão começa.
- No confronto final vale a mesma regra.
- O fogo continua matando como hoje, sem passar pela vida.

## Cura

- Cada café devolve dois quartos, em 1,4 s, e vira caneca, como hoje.
- Quatro cafés soltos no andar. Não voltam.
- Duas máquinas de café, no balcão da recepção e na cozinha do mapa novo. Segurar `E` por 8 s
  entrega um café. A moagem faz barulho que o Daniel ouve de longe. Cada máquina descansa alguns
  minutos depois.
- A tarefa da máquina segue a regra das outras: `E` começa, `E` de novo cancela.
- A implementação começa depois de a corrida sem estamina virar commit no `mapa-impl`; com ela, o
  café não tem outro efeito além de curar.

## Ficar sem vida

- Até o salvamento em arquivo existir (parte 3): volta ao ponto de controle que
  `rust/src/world/sabotagem.rs` já guarda, o da última sabotagem, com vida cheia. Os cafés gastos
  depois dele voltam, e as máquinas voltam a estar prontas.
- Sem nenhuma sabotagem concluída, a partida recomeça.

## Números de partida

Ficam em `rust/src/rules/tuning.rs` e se ajustam jogando.

| O quê | Valor |
|---|---|
| Vida cheia | 4 quartos |
| Dano do agarrão | 2 quartos |
| Cura do café | 2 quartos |
| Cena do agarrão | 1,5 s |
| Daniel parado depois | 2,5 s |
| Sem agarrar de novo | 5 s, contados do agarrão |
| Cafés soltos | 4 |
| Máquina: tempo para fazer | 8 s |
| Máquina: alcance do barulho | 15 m |
| Máquina: descanso | 240 s |

## Onde entra no código

- `rust/src/rules/vida.rs`, novo: a regra pura. Guarda os quartos e a janela sem agarrão; responde
  a dano, cura e passagem do tempo. Não conhece o Daniel nem a tela.
- `rust/src/world/daniel.rs`: onde hoje sai `Cue::Caught`, consulta a vida. Com vida de sobra, sai
  um sinal novo de agarrão e o Daniel entra no tempo parado; sem, sai `Cue::Caught`.
- `rust/src/world/showdown.rs`: o mesmo no confronto.
- `rust/src/world/sabotagem.rs`: o ponto de controle passa a guardar os cafés e as máquinas.
- `rust/src/world/fixtures.rs`: as duas máquinas, no molde das tarefas atuais.
- Bevy: a cena do agarrão (câmera e clips), a perda de cor em `bevy/src/retro.rs` e a respiração
  em `bevy/src/som.rs`.
- A versão raylib só precisa continuar compilando.

## Animações

- Leo: um clip de empurrar, novo. Andar curvado é opcional.
- Daniel: `agarrando` e `ferido`, que já existem.

## Testes

- Regra de vida isolada: dois agarrões seguidos acabam a partida; com um café no meio, não; a cura
  não passa de quatro quartos.
- O Daniel não agarra dentro da janela de 5 s e agarra depois dela.
- Ser arrancado de um esconderijo tira dois quartos.
- A máquina entrega um café depois de 8 s, faz barulho, e só volta a funcionar depois do descanso.
- Voltar ao ponto de controle devolve a vida, os cafés e as máquinas.
- Os robôs passam a beber café quando feridos. Os testes `escape_` e `showdown_` são refeitos, e
  as taxas de vitória de antes e de depois ficam registradas.

## Fora desta parte

Os fracos, o empurrão do pé de cabra, o extintor que cega, os estágios do Daniel, o celular que
chia e o salvamento em arquivo.

## Riscos

- O jogo fica mais fácil, de propósito. Se ficar fácil demais, o primeiro ajuste é a janela de 5 s
  e o segundo, o descanso das máquinas.
- O clip de empurrar é a única peça que depende de animação nova.
- A corrida sem estamina mexe nos mesmos arquivos de regras e testes: esta parte só começa depois
  de ela virar commit.
