# Vida do Leo e agarrão: o que mudou no equilíbrio

Medido em 26/12/2026 com os robôs dos testes, no mesmo computador. "Antes" é a branch `mapa-impl`
no commit `dae035f`; "depois" é o mesmo código com a parte 4a.

| Medição | Antes | Depois |
| --- | --- | --- |
| Robô cauteloso, noite inteira (48 noites) | vence 39 | vence 45 |
| Robô descuidado, de lanterna acesa e correndo (8 noites) | pego em 6 | pego em 4 |
| Confronto, quem atira e se mexe (48 lutas) | vence 79% | vence 94% |
| Confronto, mãos ruins (48 lutas) | vence 35% | vence 69% |
| Confronto, parado atirando (48 lutas) | vence 0% | vence 0% |
| Confronto mais longo | 68 s | 120 s |
| Fuga de quem reage (199 encontros) | escapa em 56% | escapa em 56% |
| Fuga só correndo (199 encontros) | escapa em 65% | escapa em 65% |

## Como ler

- As fugas não mudaram porque os testes `escape_` passaram a medir quem já levou um agarrão: o que
  eles contam continua sendo "ser alcançado". A vida é uma segunda chance por cima disso.
- O jogo ficou mais fácil, como a proposta previa. O salto maior é no confronto de mãos ruins.
- O robô cauteloso passou a se curar: bebe o café da mochila, pega o mais próximo ou usa uma
  máquina, antes de voltar à missão.

## Testes que mudaram

- `robot_running_with_the_light_on_caught_in_more_than_half` virou `..._in_half_or_more` (de mais
  de 4 para pelo menos 4 em 8).
- Nos confrontos, o limite da luta mais longa passou de 90 s para 125 s.
- Três testes que esperavam a captura no primeiro alcance começam com metade da vida.

## Para refazer

```sh
cd rust && . ./env.sh
cargo test --locked -- robot_ showdown_ escape_ --nocapture
```
