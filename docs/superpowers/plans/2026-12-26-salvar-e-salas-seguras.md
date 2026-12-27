# Plano: salvar a partida e salas seguras (parte 3)

Spec: `docs/superpowers/specs/2026-12-26-salvar-e-salas-seguras-design.md`.

## O que achei antes de planejar

- Só as opções são gravadas (`game/preferences.rs`, `rules/settings.rs`). O ponto de controle das
  sabotagens (`world/sabotagem.rs`) vive só na memória.
- As telas (menus, mochila) são do núcleo compartilhado: o que se desenha em `rust/src/gfx` vale no Bevy.
  Móveis e luzes postos no `Plan` também.
- Há um ponto de ronda dentro do depósito e outro dentro da despensa, e um esconderijo em cada uma.

## Passos (testes antes do código em cada um)

1. Medição dos robôs no estado de partida.
2. `rules/save.rs`: `Snapshot`, `format` e `parse` com versão; `save_tests.rs`.
3. `rules/chest.rs`: baú de 8 lugares e a troca com a mochila.
4. `world/haven.rs` e `haven_tests.rs`: as duas salas, Daniel do lado de fora, desistência na porta.
   Nas regras dele só entra o `off_limits` da ronda (`rules/patrol.rs`) e o `give_up` (`rules/brain.rs`).
5. Impressora e baú no andar (só peças pousadas nas duas salas), alvos do `E` e a tela do baú.
6. `world/snapshot.rs` e `snapshot_tests.rs`: capturar e restaurar; o teste do campo esquecido.
7. `game/save_file.rs`, "Continuar" no título, volta ao salvamento ao ficar sem vida; janela da raylib e
   do Bevy lendo e gravando.
8. Música: `tools/audios_novos.py`, `assets/sounds_novos/save_room.wav`, `docs/audios.md`, `CREDITS.md`.
9. Fotos em `artifacts/salvar/`, `./test.sh --tudo`, testes e build do Bevy, robôs de novo, relato.

## Fora

Cartucho de tinta (parte 7), trancas e chaves (parte 1), puzzles e papéis (parte 2), estágios do Daniel
(parte 4b).
