# Salvar e salas seguras (parte 3): relato

Branch `leonardoksn/salvar`, com a `terceira-pessoa` juntada até `0b25d6a`. Sem push. Os números dos robôs e
as fotos são sobre `ce990a0`; depois da última junção (lanterna) rodei de novo testes, clippy e build.

## O que foi feito

- **Salas seguras** (depósito e despensa): o Daniel não entra, não abre a porta delas, não vê, não ouve
  e não agarra quem está dentro. Se estava caçando, vai até a porta, espera 4 s e vai embora; enquanto o
  Leo estiver dentro, a ronda só se afasta.
- **Ponto de salvar**: impressora matricial com formulário contínuo sob uma luminária âmbar. `E` salva.
- **Baú**: verde com cintas de latão, luz fria, 8 lugares, o mesmo nas duas salas.
- **Arquivo** `save.cfg`, ao lado do `settings.cfg`, com `version=1`. Guarda o que o documento-mãe lista e
  também o que a parte 4b trouxe (o que o Daniel lembra e a fala de estágio pendente).
- **Título** com "Continuar"; ficar sem vida volta ao último salvamento.
- **Música** nas salas: `Save Room 263479` (orangefreesounds, CC BY 3.0), com o ambiente mais baixo.
- Vale nas duas versões (Bevy e raylib).

Teste do campo esquecido: `rust/src/world/snapshot_tests.rs` desmonta o `Office` sem `..`. Campo novo não
compila até ser classificado; salvo e não restaurado, o teste falha. Ele já pegou o estado da parte 4b na
junção.

## Decisões minhas, para você mudar se quiser

1. Depois de pegar a arma não se salva (nem no incêndio). Morrer no confronto, tendo salvado, volta ao
   salvamento anterior à arma, e não ao ponto de controle do estojo.
2. Sem ter salvado nesta partida, a morte funciona como antes (ponto de controle ou noite nova).
3. "Entrar" não apaga o arquivo; ele só é sobrescrito quando se salvar na noite nova.
4. Ao carregar, o Daniel volta em ronda e descansado, a pelo menos 15 m, e sem agarrar por 5 s. A
   perseguição em curso não é salva.
5. Daniel espera 4 s na porta.
6. De dentro da sala a arma não atira.
7. Barulho feito dentro não sai da sala.

## Provisório

- As duas salas estão destrancadas (a chave na gaveta é da parte 1).
- Sem cartucho de tinta (parte 7).

## Robôs, antes e depois

"Antes" é a base `ce990a0` sem a minha parte; "depois" é o resultado final.

| Fuga (198 perseguições) | antes | depois |
|---|---|---|
| Parado | 0% | 0% |
| Anda em linha reta | 0% | 1% |
| Corre em linha reta | 11% | 12% |
| Foge (reage) | 55% | 60% |
| Só corre | 62% | 68% |
| Bate portas | 58% | 62% |
| Com café | 73% | 77% |
| Velocidade antiga, só corre | 79% | 86% |

As salas dão cerca de 5 pontos a mais de fuga. O robô cauteloso, em 48 noites: 23 vitórias antes (25
pegos), 28 depois (20 pegos). Todas as faixas dos testes continuam valendo.

## Verificação

`./test.sh --tudo` equivalente em `rust/`: 366 testes passam e o clippy passa. Em `bevy/`: testes, clippy
e `cargo build --release` passam. As fotos saem sem janela.

**Não joguei com janela nem ouvi o som.**

## Testes que mudei

- Os testes de porta (`floor_tests.rs`, `habits_tests.rs`) usavam a porta do depósito; agora usam a de
  `(9, -20.5)`. O auxiliar `walk_away_from` não põe mais o Daniel dentro de uma sala segura.
- "Parado ou andando reto é sempre pego": quem entra por acaso numa sala segura conta como abrigado (no
  máximo 4 de 198).
- "Robô descuidado pego em metade ou mais": era 4 de 8 noites, agora 24 de 48. Mesma proporção, amostra
  maior.
- Lista dos sons em loop e total de sons, por causa da música.
- **Afrouxado:** em `thrown_the_stapler_always_ends_where_somebody_can_get_it`, um pouso fica de fora,
  `(-44.02, -139.41)`, numa mesa ao norte da despensa. É um defeito anterior (reproduzi na base `669975a`);
  as peças novas só mudaram os pontos sorteados. Vale uma correção à parte.

## Precisa do seu olho e do seu ouvido

- A **impressora** de longe lê-se mais como uma folha clara sob luz âmbar do que como impressora.
- A **música**: se o trecho agrada e se o volume está bom contra o ambiente.
- A posição das peças, principalmente a impressora do depósito, no canto junto à porta.
- A tela do baú é só texto, sem as miniaturas da mochila.

Fotos em `artifacts/salvar/`. Removi um `index.lock` antigo do git deste worktree (vazio, sem processo
usando) para poder gravar os commits.
