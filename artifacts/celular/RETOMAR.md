# Celular novo: onde parei (27/12, computador desligado)

Tarefa do coordenador: `task_1a7d40ba2572`, dispatch `ctx_1cf79acf1da9`.
Spec e plano: `docs/superpowers/specs/2026-12-27-celular-novo-design.md`.

## Feito (no commit `wip:`)
- Aparelho grande (144x176 pontos a 1,25), quatro páginas, barra de estado com não lidas e bateria.
- Mapa novo vindo de `ZONES`/`WALLS`/`DOORS` (`world/phone_map.rs`, `gfx/map.rs`), névoa, dois zooms,
  setas, `Z` zoom, `X` centrar; o Daniel não aparece.
- Camadas da interface (`gfx/interface.rs`); teste em `bevy/nucleo/src/gfx/layers_tests.rs`.
- Testes do mapa e das páginas em `world/phone_map_tests.rs`.
- Fotos do antes em `artifacts/celular/antes/`.

## No meio
O teste das camadas acusava a tela de título (versão sobre o bloco das teclas). Passei a anotar
o texto linha a linha (`text_lines` em `gfx/font.rs`) e a rodada que confere isso foi
**interrompida sem resultado**: não sei se compila nem se passa.

Antes dessa mudança: `bevy` 58 + 421 passavam, só esse teste falhava; `rust` tinha passado os 30
testes do celular, e a suíte inteira do `rust` não rodou depois das camadas.

## Próximo passo
1. `cargo test` e `cargo clippy --all-targets -- -D warnings` em `rust/` e `bevy/`; `./test.sh --tudo`;
   `cargo build --release --locked` no `bevy/`.
2. Trocar as fotos em `game/tools.rs` (cada página, mapa nos dois zooms em três pontos,
   mensagem chegando com o celular aberto) e olhar todas em `artifacts/celular/`.
3. **Plaquinhas** (decisão do usuário, commit separado): trocar o número grande pintado
   (`room_numbers` em `world/plan.rs`) por plaquinha de uns 15 x 10 cm, à altura dos olhos, ao lado
   do batente, do lado de fora, só com o número, suja e gasta; legível de perto com lanterna,
   discreta de longe. O teste de texto do cenário fica: logo Grupo Koch, placas de saída, telas e
   plaquinhas, mais nada. Fotos de perto e de longe.
4. Relato em `artifacts/celular/relato.md`, `git merge terceira-pessoa`, um único `worker_done`.

## Para o relato
- Mensagens lidas não entram no salvamento (já não entravam antes).
- Testes antigos do mapa (lista de nomes, faixa que corre) foram substituídos.
- O pequeno celular do canto da tela saiu (nunca subia no jogo).
- A pausa cortava o objetivo na base: agora usa a frase curta.
