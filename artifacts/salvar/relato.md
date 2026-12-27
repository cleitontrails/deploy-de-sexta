# Salvar e salas seguras (parte 3): relato

Branch `leonardoksn/salvar`, com a `terceira-pessoa` juntada até `0b25d6a`. Sem push. Os números dos robôs e
as fotos são sobre `ce990a0`; depois da última junção (lanterna) rodei de novo testes, clippy e build.

## O que foi feito

- **Salas seguras** (depósito e despensa): o Daniel não entra, não abre a porta delas, não vê, não ouve
  e não agarra quem está dentro. Se estava caçando, vai até a porta, espera 4 s e vai embora; enquanto o
  Leo estiver dentro, a ronda só se afasta.
- **Ponto de salvar**: impressora matricial larga numa bancada, formulário de listras verdes em pé atrás e
  descendo pela frente até uma pilha no chão, luminária âmbar por cima. `E` salva.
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
## Acabamentos e pedidos depois da integração

**Verificação desta rodada:** `./test.sh --tudo` em `rust/` com 370 testes e clippy limpos; em `bevy/`, clippy,
50 + 352 testes (22 ignorados) e build. Os números dos robôs acima não foram medidos de novo.

- **Print (F12)**, só na versão Bevy: PNG e `.txt` em `/home/leo/.config/deploy-de-sexta-bevy/prints/`.
  O aviso "Print salvo" aparece depois da captura. Conferido sem janela com um F12 simulado; **a tecla com
  janela de verdade não foi testada**.
- **Vão acima das portas:** não era só o depósito. Os batentes tinham 2,25 m e as portas, 2,6 m. Corrigido nos
  dois modelos de batente, que valem para as 25 portas (madeira e vidro), a saída e o elevador. Fotografei só a
  do depósito (`99-porta-antes*.jpg`, `99-porta-depois*.jpg`).
- **Impressora de salvar:** redesenhada. Ela usava o mesmo nome de modelo da impressora do escritório, e era
  essa que aparecia nas salas seguras.
- **Grampeador:** não pousa mais sobre as pilhas por pegar, a impressora ou o baú; o teste voltou ao rigor
  anterior, sem exceção.

### Texto no cenário

Tirei: "Gestão de Projetos: tudo no prazo" (ao lado do depósito), "Gestão de Projetos: status?",
"Convocações: dizer não é opção", os três quadros atrás deles e o letreiro "Convocações" sobre os
interruptores.

Depois, a pedido, saíram também o letreiro "EM CASO DE REUNIÃO" sobre a caixa da arma, os cartazes de piada
("Férias", "Leia antes de assinar", "SGL: 0 dias sem deploy na sexta", "Pague aqui R$ 7,00") e os dois quadros
de RH e jurídico que os seguravam.

Ficou: o logo "Grupo Koch", as placas de saída e as telas (salas de vidro, telão, terminal e monitores), que
**ainda mostram nomes de sistema**, inclusive "Gestão de Projetos". O teste
`map_nothing_is_written_on_the_scenery_but_the_logo_and_the_screens` tem a lista fechada do que se escreve.

## Uso através de parede

Na terceira pessoa a linha de visão parava 0,3 m antes da caixa do objeto e pulava a parede encostada nela. A
regra agora é uma só (`rust/src/world/obstruction.rs`): parede, vidro, porta fechada ou móvel de mais de
1,45 m entre quem joga e o ponto de uso impede o uso e o aviso, nas duas câmeras. Armários e mesas só pela
frente. O `Q` (bater a porta) segue a mesma regra.

Casos que existiam (de onde, o quê):

| De onde | Usava |
|---|---|
| RH | cinco armários dos ARMÁRIOS DO MEIO (o do bug), impressora de salvar do depósito |
| RH, corredor principal | `Q` nas portas do depósito e dos banheiro/armários |
| MESAS LESTE | `Q` na porta do depósito |
| SALA GRANDE 3 | impressora de salvar da despensa |
| Banheiro feminino norte | os três interruptores e um disjuntor do auditório |
| Área aberta, corredor, banheiro, servidores | disjuntores das salas vizinhas |
| Recepção | painel de rede dos servidores |
| Elevador | ponto da recepção (também na primeira pessoa) |

Os casos foram levantados antes dos puzzles: os três interruptores já não existem, e os papéis com pista, que
chegaram com eles, seguem a mesma regra e passam na varredura.

A varredura (`through_wall_tests.rs`) cobre as paredes e vidros do mapa, com portas abertas e fechadas. Móvel
alto é testado num caso montado, não no mapa todo. As canecas (e, conforme a noite, chave, fusível, café e grampeador) no meio das mesas de vidro não respondiam
na terceira pessoa: a mesa tem 2 m de largura e a mão alcançava 1,1 m. Para o que se pega, o alcance passou a
1,4 m; portas, armários e painéis continuam em 1,1 m. Um teste varre todos os itens de oito noites, nas duas
câmeras, só de pontos aonde se chega andando.

## Precisa do seu olho e do seu ouvido

- A **impressora** nova, de longe (`95-salvar-porta-*.jpg`, `95-salvar-perto.jpg`): se já se lê como impressora.
- A **música**: se o trecho agrada e se o volume está bom contra o ambiente.
- A posição das peças, principalmente a impressora do depósito, no canto junto à porta.
- A tela do baú é só texto, sem as miniaturas da mochila.

Fotos em `artifacts/salvar/`. Removi um `index.lock` antigo do git deste worktree (vazio, sem processo
usando) para poder gravar os commits.
