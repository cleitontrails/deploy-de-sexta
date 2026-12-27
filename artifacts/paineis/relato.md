# Painéis: relato

Os quatro painéis viraram objetos vistos de perto e se resolvem com o mouse ou com o teclado, no Bevy e na raylib.
Não há outros painéis no jogo: são os quatro de `Job`. Os sete papéis de pista em close ganharam a mesma pintura.

## O que mudou

- **Ponto (RH)**: relógio de plástico encardido e trincado, visor vermelho de sete traços, teclado de borracha com C e OK, fenda do crachá.
- **Quadro geral (copa)**: caixa enferrujada, seis alavancas com lâmpada, etiquetas de fita numeradas, fusíveis (um queimado, um faltando).
- **Rede (servidores)**: rack com portas numeradas, luzes piscando e quatro cabos que se arrastam até a porta. A cor está escrita na etiqueta.
- **Telão (auditório)**: mesa de controle com visor verde, botões quadrados (um arrancado) e controles de som só de enfeite.
- **Mouse**: cursor próprio em pontos grandes, só dentro do painel; a peça sob ele fica realçada. "[Esc] sai" também é clicável.
- **Teclado**: setas e Enter (ou E) em todos; números, inclusive os do teclado lateral, e Backspace no ponto e no telão; Esc sai sem pausar.
- **Resposta**: tecla afunda, alavanca corre, cabo segue a mão e encaixa. Seis sons novos, gerados por `rust/sounds/generate.py`.
- **Erro**: o objeto treme, fica vermelho, a lâmpada pisca e o ponto mostra "Erro". **Acerto**: luz verde, à vista por 1,3 s, com o jogo já solto.
- **Pista**: papel preso com fita ao lado, à mão, com o que foi lido e o que falta achar.
- **Daniel**: o andar continua com o painel aberto. O som ambiente baixa 5 dB para os passos dele se destacarem.

Os objetos são pintados em segundo plano na abertura do jogo (0,1 a 0,25 s cada, medidos). Quem abrir um antes disso espera o resto.

## Gancho para `pistas`

`Office::fail_panel(job)`, em `rust/src/world/puzzles.rs`, é o único lugar por onde passa um erro. Ele já chamava o Daniel
pelo barulho (`loud_noise`), e isso não mudou. As regras em `rules/puzzle.rs` não foram tocadas.

- A rede só acusa erro com os quatro cabos ligados: a regra já era assim.
- A letra à mão não tem todos os sinais. O teste `scrap_every_sign_of_the_clues_can_be_written` falha se uma pista nova usar um que falta.
  A `/` vira " de " e o `_` vira "?".

## Fotos

- `antes/` e `depois/`: `90-painel-*` (sem pista, fechado, teclado, mouse, erro, acerto) e `92-papel-*`.
- `comparacao/`: antes e depois lado a lado, os seis estados de cada painel e os papéis.
- "disjuntores" é o quadro geral, "cabos" a rede, "terminal" o ponto e "teclado" o telão.
- O "antes" mostra o painel como abria, com a lista do que faltava; o "depois" é do painel em uso.
- As fotos são do Bevy. A raylib também gerou as dela sem erro; abri uma (rede com mouse).

## Testes rápidos

- `rust/test.sh`: 478 passam, clippy limpo.
- `bevy`, `cargo test --release --workspace`: 60 e 487 passam, clippy limpo.
- Novos: mouse sozinho, setas e números resolvem os painéis; arrastar cabo; erro ouvido no andar; passos do Daniel com o painel aberto;
  mouse, números e Esc pelas entradas reais do Bevy.

## Pendências

- Não rodei a suíte lenta (28 testes ignorados), que é da coordenação.
- Ninguém ouviu os sons novos nem o volume dos passos: os testes provam que tocam, não que estão no ponto.
- O mouse da raylib foi testado pela sessão, não numa janela de verdade.

## Tocado fora do território, ou com chance de conflito

- `rust/src/world/puzzles.rs`: `open_panel`, `press_panel`, `tick_panel` e a nova `fail_panel`. Textos e respostas intactos.
- `rust/src/gfx/interface.rs` (HUD): a linha do que está na mão some com painel aberto, porque encostava nas teclas e ali não vale.
- `rust/src/world/sounds.rs`: `SOUNDS` foi a 70 (64 a 69 são os novos). Conflita com quem também acrescentar som. `typing` ficou sem uso.
- `Office` ganhou `hand` e perdeu `typing_left`; `Input` ganhou `digit` e `erase`.
- `rust/src/audio/player.rs`: volume do ambiente com painel aberto.

## Aviso: disco

Minha primeira cópia dos `target/` encheu o disco por volta de 15:08. Apaguei só a minha cópia e refiz com hardlinks das
bibliotecas de terceiros, que dividem arquivo com o worktree `terceira-pessoa`: não editar no lugar. Cópias feitas naquele
momento por `acoes`, `pistas` ou `rapidos` podem estar truncadas; se um build falhar de modo estranho, vale refazer o `target/`.
