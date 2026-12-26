# Daniel por estágios e celular que chia

Parte 4b da [expansão do jogo](2026-12-26-expansao-do-jogo-design.md). Vale para a versão Rust +
Bevy, sobre o mapa novo. Vem depois da [parte 4a](2026-12-26-vida-e-agarrao-design.md).

## Objetivo

O Daniel é sempre o mesmo, do mesmo jeito. Ele passa a ganhar um comportamento visível a cada
sabotagem, e o celular passa a avisar quando ele está perto.

## Estágios

- O estágio é o número de sabotagens concluídas, de zero a três. A sabotagem opcional não conta.
- Os comportamentos se somam; nenhum some.
- Os efeitos que as sabotagens já têm sobre ele continuam como estão.

### Depois da primeira sabotagem

**Lembra esconderijos.**
- Ele marca todo esconderijo onde achou o Leo, ou de onde o viu entrar ou sair.
- Passando a até 6 m de um marcado, fora de perseguição, vai até lá e revista.
- A marca expira 3 minutos depois da última vez em que ele achou ou viu o Leo ali; achar de novo
  recomeça a contagem.

**Confere portas abertas.**
- Ele guarda como viu cada porta na última vez.
- Se uma que ele viu fechada aparece aberta, entra na sala, olha e fecha a porta ao sair.
- Portas que ele mesmo abriu não contam.
- Vale para os dois lados: abrir uma porta longe serve de isca.

### Depois da segunda

**Vai ao disjuntor.**
- Quando um setor apaga pela mão do jogador, ele deixa a patrulha e vai até o disjuntor.
- Se chegar antes de a luz voltar sozinha (25 s), religa na hora.
- Não vale durante perseguição.

**Não cai no mesmo truque.**
- Um segundo arremesso em menos de 60 s não o leva para onde o objeto caiu: ele vai para o ponto
  de onde foi lançado.
- Depois de 60 s sem arremesso, o primeiro volta a enganar.

### Depois da terceira

Nada novo nesta parte. O Daniel dos momentos marcados é da parte 5.

## Aviso de mudança

- Cada um dos dois estágios começa com uma fala do Daniel e uma mensagem no celular, que dão a
  pista do que mudou.
- As falas seguem o padrão em andamento: voz em inglês, legenda em português.
- As mensagens vêm do próprio Daniel, como convite e como chamado; nenhum personagem novo.
- Os quatro textos abaixo foram aprovados pelo usuário em 26/12/2026 e entram em
  `rust/docs/roteiro.json` na implementação.

**Depois da primeira sabotagem**

- Daniel, voz: "I take notes on everything, Leo. Including where you like to hide."
  Legenda: "Eu anoto tudo, Leo. Inclusive onde você gosta de se esconder."
- Celular, convite: "Convite: Política de portas fechadas. Organizador: Daniel. Pauta: quem deixou
  essa porta aberta?"

**Depois da segunda**

- Daniel, voz: "Systematically speaking, the same trick twice is rework."
  Legenda: "Sistematicamente falando, o mesmo truque duas vezes é retrabalho."
- Celular, chamado: "Chamado aberto por Daniel: queda de energia no setor. Vou ao quadro verificar
  pessoalmente."

## Celular que chia

- Estática em laço, pela distância em linha reta até o Daniel, atravessando paredes.
- Começa a 15 m e chega ao volume máximo a 4 m. Não diz direção.
- Toca com o celular no bolso ou na mão. O Daniel não ouve.
- Fica mudo com o Daniel caído no confronto. Quando existirem as salas seguras (parte 3), fica
  mudo dentro delas.
- Vale desde o começo da partida; não depende de estágio.

## Números de partida

Ficam em `rust/src/rules/tuning.rs` e se ajustam jogando.

| O quê | Valor |
|---|---|
| Distância para revistar esconderijo marcado | 6 m |
| Validade da marca de esconderijo | 180 s |
| Janela do segundo arremesso | 60 s |
| Chiado: começa | 15 m |
| Chiado: máximo | 4 m |

## Onde entra no código

- `rust/src/rules/estagios.rs`, novo: regra pura. Diz quais comportamentos valem para um número de
  sabotagens e guarda as três memórias: esconderijos marcados, estado visto de cada porta e o
  último arremesso (hora e origem). Não conhece a tela.
- `rust/src/rules/brain.rs` e `rust/src/world/daniel.rs`: consultam essa regra ao escolher o
  próximo alvo. Nenhum estado novo de humor: os comportamentos usam investigar e revistar.
- `rust/src/world/tricks.rs`: informa cada arremesso, com a origem.
- `rust/src/world/breakers.rs`: informa o apagão e aceita o religamento pelo Daniel.
- `rust/src/world/hiding.rs`: informa entradas e saídas vistas.
- `rust/src/world/handset.rs`: o volume do chiado. O som em laço fica em `bevy/src/som.rs`.
- `rust/src/world/sabotagem.rs`: o ponto de controle passa a guardar as três memórias.
- A versão raylib só precisa continuar compilando.

## Testes

- Com zero sabotagens, nenhum comportamento novo; com uma, só os dois primeiros; com duas, os
  quatro.
- Esconderijo marcado é revistado quando ele passa a até 6 m, e não durante perseguição.
- Porta vista fechada e achada aberta é conferida e fechada; porta que ele abriu, não.
- Apagão feito pelo jogador o leva ao disjuntor; chegando a tempo, a luz volta.
- Segundo arremesso em menos de 60 s o leva à origem; depois de 60 s, ao lugar da queda.
- Volume do chiado a 16, 15, 10 e 4 m.
- Voltar ao ponto de controle devolve as memórias daquele momento.
- Os robôs jogam a noite inteira; as taxas de vitória de antes e de depois ficam registradas.

## Fora desta parte

Trancar portas atrás de si (parte 1), conferir barulho de puzzle (parte 2), emboscada e fingir que
foi embora.

## Riscos

- Lembrar esconderijos até o fim esvaziava os esconderijos no fim da noite (pior caso medido:
  "foge e se esconde" em 46%); por isso a marca expira. A expiração não ajuda quando o esconderijo
  acabou de ser marcado.
- O apagão dura 25 s, então ele raramente religa a tempo. O efeito prático é ele ir ao disjuntor,
  o que também serve de isca.
- A parte deixa o jogo mais difícil, depois de a 4a o deixar mais fácil. As duas se ajustam em
  separado, por isso a ordem.
