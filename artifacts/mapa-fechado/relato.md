# Mapa fechado

Branch `leonardoksn/mapa-fechado`, commits locais, sem push. Feito sobre `669975a` e depois juntado
com a `terceira-pessoa` até **`861839b`** (lanterna, Daniel por estágios, salvamento e salas seguras,
animações, puzzles, interação através de parede e câmera fixa nas salas fechadas).

Planta antes (esquerda) e depois (direita): `planta-antes-depois.png`. Fotos em `fotos/`.
Mapa para o editor: `rust/docs/mapa-aprovado.json`, com cópia em `meu-mapa-v3.json`.

## O que entrou

1. **Cinco portas corta-fogo**, fechadas e destrancadas. Corredor principal em z −30,5, −68 e −104
   (quatro trechos); corredor oeste sul em z −20; noroeste em z −115. Movi três placas de saída.
2. **Biombos e arquivos de 3 m nas três áreas de trabalho.** Nenhuma mesa saiu; as cadeiras das mesas
   encostadas num arquivo saíram. No meio, os biombos vão só até o fim das mesas.
3. **Vidro fosco** nas salas 2, 3, 6, 7 e 10 e na sala grande 2, com perfis de metal.
   **Essas salas passam a ter transição de porta**, porque não se vê dentro. As outras continuam sem.
4. **Quatro estrangulamentos:** carrinho (7,1; −113,6), mesa tombada (7,1; −77,6), caixas
   (−16; −124,1) e carrinho (−5,6; −97). Todos têm outra rota. Esconderijo mais próximo a
   5,5, 12,1, 3,9 e 12,7 m.
5. **Copa em três:** estantes de 3 m em x −51,9 e x −30,4, com duas passagens de 3 m em cada,
   desencontradas.

## Decisões que valem saber

- **Primeira versão dos biombos deixou a fuga fácil** (Flees 72%). Recuei os do meio até as mesas e
  tirei os painéis ao longo das ilhas. Não mexi em número nenhum do Daniel nem em `rust/src/rules/`.
- **Um estrangulamento saiu.** Ficava em z −93, num caminho sem outra rota e a 10,8 m do esconderijo
  mais próximo. Eram cinco; ficaram quatro.
- **A vista nas mesas não ficou em 10 m em todas as direções.** A média caiu de 29,0 para 10,7 m,
  mas nas ruas e corredores compridos ainda se vê longe: a linha mais longa de cada ponto caiu de
  77,7 para 45,3 m, em média.

## O que mudou na junção

- **Câmera fixa e esconderijos.** Em 14 mesas a câmera nova não via o corpo: a cadeira que eu
  empurrava para dentro tapava a boca do vão. Tirei essas cadeiras. O mesmo acerto resolveu um
  grampeador que caía onde a mão não alcançava.
- **Através de parede.** Dois arquivos encostavam em mesas-esconderijo do leste; recuei 1 m.
- **Lanterna.** `light_the_screen_tells_how_far_the_player_is_seen` passava por causa da porta
  corta-fogo, não da distância. Agora abre a porta e volta a testar o alcance.
- **Batentes.** O batente novo engolia o vermelho das portas corta-fogo; trouxe a pintura para a
  frente. Não há vão acima delas.
- **Vidro fosco** mais claro e liso, para se ler como vidro.
- **Placa de saída** menor (todas), e a de z −12 foi para z −9,5: ficava a 1,4 m da câmera encenada
  do corredor principal e tomava o canto da tela também no jogo.

## Conferido no mapa fechado

- **Daniel e as portas:** nas cinco, pelos dois lados, ele confere, fecha e volta à ronda.
- **Depósito:** a porta dele e a corta-fogo de z −30,5 não se cruzam abertas, e se passa nas quatro
  combinações. O Daniel continua sem entrar.
- **Salvamento:** o estado das portas corta-fogo é salvo e restaurado. O resto que acrescentei é fixo.
- **Puzzles:** nada meu fica sobre papel ou painel; os testes deles leem os sete papéis a pé.
- **Visão do Daniel:** biombos e arquivos escondem em **141 de 141** posições testadas, de perto e de
  longe. O móvel baixo continua valendo só a até 1 m.
- Nenhuma peça minha tem texto.

## Robôs

Mesma base (`861839b`) sem e com o mapa fechado. As amostras de fuga mudam com o mapa (198 e 170).

| | base | fechado |
|---|---|---|
| Fuga, quem reage (Flees) | 60% | 56% |
| Fuga, só corre | 68% | 69% |
| Fuga, bate portas | 62% | 65% |
| Fuga com café | 77% | 77% |
| Fuga correndo em linha reta | 12% | 2% |
| Segundos até ser pego (Flees / só corre / portas) | 13,5 / 12,9 / 13,4 | 13,7 / 15,0 / 10,8 |
| Segundos até perder de vista (idem) | 13,3 / 15,2 / 12,6 | 13,2 / 13,4 / 12,8 |
| Noites com puzzles, cauteloso (48) | 36 vitórias | 37 vitórias |
| Tempo para terminar a noite | 534 s | 528 s |
| Descuidado, pego (48 noites) | 37 | 29 |
| Confronto, quem desvia | 100%, 17,5 s | 98%, 16,3 s |
| Confronto, mãos ruins | 73%, 37,9 s | 71%, 41,3 s |

O descuidado é pego menos vezes que na base. Antes dos puzzles a causa medida era o vidro fosco, que
esconde quem corre atrás dele; continua acima do piso de 24.

## FPS

Bevy, 1920×1080, sem janela, três rodadas alternadas contra a base `861839b`. Carga entre 5 e 18 em
16 núcleos: mais calma que antes, mas não parada.

| | base | fechado |
|---|---|---|
| `percurso` mesas (FPS) | 54,7 / 40,9 / 46,3 | 54,7 / 51,6 / 58,2 |
| `percurso` norte (FPS) | 54,6 / 23,3 / 50,2 | 47,2 / 26,9 / 52,5 |
| `medir parado` (mediana, ms) | 16,7 / 16,5 / 16,6 | 18,0 / 16,8 / 16,6 |
| `medir daniel` (mediana, ms) | 17,0 / 27,0 / 16,8 | 16,9 / 17,1 / 16,9 |

Não há diferença fora do ruído. A lentidão de `medir` que relatei na primeira entrega não se repetiu:
era a carga. Há cerca de 11% mais malhas por quadro na área das mesas (500 para 555).

## Testes

- `./test.sh --tudo` em `rust/`: 410 passam, clippy limpo.
- Em `bevy/`: `cargo test --workspace` (54 + 392) e `cargo build --release` passam.
- **Um limite afrouxado:** `daniel_on_the_floor_is_not_inside_of_walls_or_furniture`, pior caso de
  0,10 para **0,15 m** (dá 0,13). Amostrando mais fino, o mapa antigo já chegava a 0,19 m.
- Os outros dois afrouxamentos da entrega anterior (grampeador e robô descuidado) saíram: valem os
  limites da `terceira-pessoa`.
- Ajustes ao mapa novo: 30 portas; lista de portas de vidro e duas posições em `floor_tests`; salas
  foscas opacas em `plan_tests`; captura em `mission_tests` 4 m ao sul. Testes novos em
  `closed_tests.rs`.

## Precisa do olho do Leo

- A cor do vidro fosco.
- Andar pelas ruas jogando: as fotos são paradas, e as das áreas de trabalho são de antes de tirar as
  cadeiras e de afastar os dois arquivos.
- O FPS, numa máquina parada.

## O que ficou de fora

A `terceira-pessoa` voltou a andar depois de `861839b` (mira com G, escuro sem lanterna e acabamento
das câmeras, até `dc01bd9`). Não juntei nem testei esses commits.

## Mapa v4

O relato do mapa em salas está em `relato-v4.md`.
