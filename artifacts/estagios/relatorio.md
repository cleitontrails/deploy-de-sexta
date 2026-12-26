# Daniel por estágios e celular que chia (parte 4b)

Branch `leonardoksn/daniel-estagios`, com `terceira-pessoa` (669975a, agarrão em par) mesclada sem conflito. Sem push. O jogo não foi aberto na tela: ninguém viu nem ouviu nada jogando.

## Feito

- Depois da primeira sabotagem ele lembra esconderijos e confere portas; depois da segunda vai ao disjuntor e não cai no segundo arremesso. O ponto de controle guarda o que ele sabe.
- Cada estágio começa com a fala gravada e a mensagem aprovadas.
- O celular chia de 15 m a 4 m, no bolso ou na mão, com estática de TV do freesound 116395 (CC0).
- Regras em `rust/src/rules/estagios.rs`; no andar, `rust/src/world/habits.rs`.
- `./test.sh --tudo` (333 testes e clippy), e no Bevy `cargo test --workspace`, `cargo build --release` e clippy: passam.
- O clippy da base falhava em `hiding.rs` e, depois do merge, em `Grip`: dois commits `fix:` só com `allow(dead_code)`.
- Nenhum limite de teste foi afrouxado. `mixer_tests.rs` passou a contar o som novo.

## Robôs

"Antes" é a base `669975a`; 192 noites, mesmas sementes.

| Robô | Antes | Depois | Depois, todos os esconderijos marcados |
| --- | --- | --- | --- |
| Cauteloso: vitórias / capturas | 156 / 35 | 156 / 35 | 99 / 93 (77 em revista) |
| Descuidado: vitórias / capturas | 113 / 79 | 113 / 79 | 115 / 77 |

| Fuga (198 perseguições) | Antes e depois | Estágio 2, tudo marcado |
| --- | --- | --- |
| Foge e se esconde | 57% | 46% |
| Só corre | 62% | 62% |
| Bate portas | 59% | 47% |
| Com café | 73% | 72% |

A igualdade de antes e depois **não mostra que o equilíbrio ficou igual**: os robôs quase não provocam os costumes. Numa contagem de 384 noites (antes do merge) houve 42 idas a portas, 4 marcas, nenhuma revista e nenhum disjuntor, porque eles não voltam ao mesmo lugar nem usam disjuntor ou arremesso.

A última coluna é o pior caso, forçado com código temporário: o risco que a spec anota (esconderijos esvaziados no fim da noite) é real. Com 46%, a fuga ficaria abaixo do piso de 50% do teste `escape_those_who_react_get_away_but_not_always`, que não roda nesse cenário.

## Diferente da spec ou decidido por mim

- O telão não conta para o estágio (li como a "sabotagem opcional"). Hoje, quem o escolhe entre as três chega à arma no estágio 2.
- O laço do chiado está em `rust/src/audio/player.rs`, com os outros laços, e não em `bevy/src/som.rs`.
- Só conta como truque o arremesso que ele ouviu.
- Com o quadro geral desligado não há o que apagar, e ele não vai ao disjuntor. Quem faz o quadro primeiro nunca vê esse costume.
- A fala do estágio substitui a reclamação daquela sabotagem. As mensagens saem em nome de "Agenda" e "Chamados".
- Revista só na passagem: entra nos 6 m, e só rearma depois de ele passar de 8 m.
- No confronto nenhum costume vale.
- Ser pego antes de ouvir a fala do estágio e voltar ao ponto de controle não a repete, nem a mensagem.

## Para ouvir e olhar

- `rust/sounds/voices/daniel_notes_0.wav` (4,8 s) e `daniel_rework_0.wav` (5,0 s).
- `assets/sounds_novos/phone_static.wav`; o volume máximo é `STATIC_DB` (-8 dB) em `player.rs`.
- Jogando: ele entrando numa sala e fechando a porta, e revistando um esconderijo lembrado.

## Depois: a marca de esconderijo expira (decisão da coordenação)

180 s, contados da última vez que ele achou ou viu o Leo ali. O telão continua fora da conta. A tabela acima é de antes da expiração; esta é a atual (estágio 2, 198 perseguições).

| Fuga | Sem marcas | Tudo marcado na hora (pior caso original) | Tudo marcado, idades espalhadas em 7 min |
| --- | --- | --- | --- |
| Foge e se esconde | 57% | 46% | 52% |
| Só corre | 62% | 62% | 62% |
| Bate portas | 59% | 47% | 55% |
| Com café | 73% | 72% | 73% |

| Robôs (192 noites): vitórias / capturas | Normal | Tudo marcado no início | Idades espalhadas |
| --- | --- | --- | --- |
| Cauteloso | 156 / 35 | 111 / 81 (era 99 / 93 sem expirar) | 156 / 35 |
| Descuidado | 113 / 79 | 115 / 77 | 113 / 79 |

**A meta não foi cumprida no pior caso original, e nenhum tempo de expiração a cumpre:** ali as marcas têm segundos quando a perseguição acontece (46% sem expirar, com 180 s e com 60 s). Ela é cumprida (52%, 10 pontos abaixo de "só corre") quando as marcas se acumulam ao longo da noite, supondo todos os esconderijos usados de forma uniforme em 7 minutos. Com essa suposição: 120 s dá 55%, 180 s e 240 s dão 52%, 300 s dá 51%.

Se o pior caso original precisar valer, o ajuste tem de ser outro (limitar quantos esconderijos ele lembra, ou encurtar os 6 m); não medi nenhum dos dois.
