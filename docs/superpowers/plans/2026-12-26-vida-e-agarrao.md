# Plano: vida do Leo e agarrão (parte 4a)

Spec: `docs/superpowers/specs/2026-12-26-vida-e-agarrao-design.md` (branch `leonardoksn/ideias-jogo`).

## O que achei antes de planejar

- A corrida sem estamina está **em andamento** no `mapa-impl`, sem commit: 14 arquivos alterados, `rules/stamina.rs` apagado. Só começo depois de ela virar commit com os testes passando. Com ela, o café fica sem efeito e passa direto a curar; a ressalva do fôlego sai da spec.
- `Office` já tem um campo `grace` que impede a captura por um tempo (usado no corte de porta). A janela de 5 s sem agarrão reusa esse campo.
- O `mapa-impl` tem 3 cafés soltos (`pack.rs`); a spec pede 4.
- Os arquivos em andamento lá são os que este plano mexe: `rules/tuning.rs`, `world/escape_tests.rs`, `rules/brain_tests.rs` e `world/fire_tests.rs`.

## Preparação

1. Criar a branch `vida-agarrao` a partir de `mapa-impl`, numa worktree nova.
2. Trazer as duas specs da `ideias-jogo` e corrigir a ressalva do fôlego.
3. Rodar `./test.sh` em `rust/` e `cargo test --release --workspace` em `bevy/` e anotar as taxas dos robôs (`escape_`, `showdown_`) como ponto de partida.

## Regras (testes primeiro em cada passo)

4. `rust/src/rules/vida.rs` e `vida_tests.rs`: quartos, dano, cura com teto em quatro, "está ferido", "acabou". Sem conhecer Daniel nem tela.
5. Números em `rules/tuning.rs` (`LifeTuning`): dano 2, cura 2, cena 1,5 s, parado 2,5 s, janela 5 s, máquina 8 s / 15 m / 240 s.
6. `world/office.rs`: `Cue::Grabbed` novo ao lado de `Cue::Caught`; a vida entra no estado do jogador.
7. `world/daniel.rs`: onde `can_catch()` hoje emite `Caught`, tirar dois quartos. Sobrou vida: emite `Grabbed`, o Daniel fica parado 2,5 s, `grace` vai a 5 s e o Leo sai do esconderijo se estava em um. Não sobrou: `Caught`, como hoje.
8. `world/showdown.rs`: a mesma regra no confronto.
9. `world/pack.rs`: beber o café devolve dois quartos; quarto café solto no andar.
10. Máquinas de café em `world/fixtures.rs` (balcão da recepção e cozinha), como tarefa de segurar `E` no molde de `rules/jobs.rs`: 8 s, barulho a 15 m, descanso de 240 s, entrega um café na mochila ou no chão se ela estiver cheia.
11. `world/sabotagem.rs`: o `Checkpoint` guarda vida, cafés e máquinas; voltar a ele devolve vida cheia.
12. `game/session.rs`: `Grabbed` fecha celular, mochila e tarefa em andamento, e trava os controles durante a cena.

## Robôs e equilíbrio

13. `world/bot.rs`: o robô bebe café quando ferido e usa a máquina se não tiver café.
14. Refazer `escape_tests.rs` e `showdown_tests.rs` com a vida; registrar as taxas de antes e de depois em `artifacts/`.

## Bevy

15. Cena do agarrão: corte de câmera nos dois em terceira pessoa (em `planos.rs`/`terceira.rs`), tremor e empurrão em primeira; Daniel em `agarrando` e depois `ferido`; Leo com clip provisório até existir o de empurrar.
16. `retro.rs`: perda parcial de cor com metade da vida. `som.rs`: respiração pesada em laço.
17. Desenho das máquinas de café e do som da moagem.
18. Raylib: só continuar compilando.

## Conferir

19. Testes e clippy dos dois projetos, depois abrir o jogo e ser agarrado de propósito: uma vez, duas vezes, com café no meio, dentro de um esconderijo e no confronto.
20. Um commit por passo, em conventional commits. Sem push até você pedir.

## Fora

Clip definitivo de empurrar do Leo, andar curvado, efeito de um quarto de vida, fracos, estágios do Daniel e celular que chia.
