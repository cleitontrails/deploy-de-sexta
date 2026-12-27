# Daniel por estágios e celular que chia: plano

Spec: `docs/superpowers/specs/2026-12-26-daniel-estagios-e-celular-design.md`. Base: `terceira-pessoa` (f4a863e).

Cada passo começa pelo teste que falha, depois o código, depois `./test.sh`.

## Decisões onde a spec não diz

- O estágio conta ponto/e-mail, rede e quadro geral. O telão é a sabotagem opcional e não conta.
- A marca de esconderijo é guardada desde o começo ("onde já achou o Leo") e usada a partir do estágio 1.
  Revista na passagem: ao entrar no raio de 6 m; rearma quando ele fica a mais de 8 m.
- Só conta como truque o arremesso que ele ouviu.
- Ele "vê" uma porta dentro do alcance e do cone da visão, sem parede no meio. Entra 2 m do outro lado,
  volta e fecha. Barulho ou perseguição no meio cancelam.
- Com o quadro geral desligado, o disjuntor de setor não apaga nada, então ele não vai.
- No confronto nenhum costume vale.
- A fala do estágio toma o lugar da reclamação daquela sabotagem, e espera ele estar no andar e fora de
  perseguição. As mensagens saem em nome de "Agenda" e "Chamados".
- O chiado fica em `rust/src/audio/player.rs`, onde já estão os outros laços das duas versões.

## Passos

1. `rules/estagios.rs` + `estagios_tests.rs`: quais costumes valem, marcas, portas vistas, arremesso,
   volume do chiado. Números em `StageTuning` (`tuning.rs`).
2. `rules/brain.rs`: `go_check(alvo)` (investigar) e `revisit(esconderijo, entrada)` (revistar).
3. `world/habits.rs` + `habits_tests.rs`: esconderijos (daniel.rs), portas, disjuntor (breakers.rs),
   arremesso (tricks.rs), ponto de controle (sabotagem.rs).
4. Falas e mensagens: `roteiro.json`, `script.rs`, `voices.rs`, `generate_voices.py` e as duas gravações.
5. Chiado: `handset.rs` (nível), `sounds.rs`, `player.rs` (laço), `tools/audios_novos.py`, som
   `phone_static` (freesound 116395, CC0), `docs/audios.md`, `CREDITS.md`.
6. Robôs: medir antes e depois nas mesmas sementes; README.
7. `./test.sh --tudo` em `rust/`, `cargo test --workspace` e `cargo build --release` em `bevy/`.
