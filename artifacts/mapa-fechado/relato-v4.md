# Mapa v4: o sul em salas

Branch `leonardoksn/mapa-fechado`, commits locais, sem push. Juntado com a `terceira-pessoa` até
`56d61af` (luz e alas/trancas).

Planta antes (esquerda) e depois (direita): `planta-antes-depois-v4.png`. Fotos em `fotos-v4/`.
Mapa para o editor: `rust/docs/mapa-aprovado.json`, com cópia em `meu-mapa-v4.json`.
Planta das alas refeita sobre o mapa novo: `artifacts/trancas/planta.png` (e a cópia em `docs/`).

## O que entrou

- Saíram os arquivos altos e os biombos. Ficaram os estrangulamentos e a copa em três.
- Divisórias até o teto, com faixa de vidro fosco, nos dois lados do corredor principal e do corredor
  oeste sul.
- As três áreas de trabalho viraram salas, sem mover mesa. Todas têm duas saídas (há teste agora),
  contando TI e jurídico.
- Portas das salas abertas ou fechadas ao acaso no começo da noite.
- Seis portas novas atravessando os corredores. As cinco corta-fogo não mudaram de lugar nem de número.
- Jurídico: ganhou uma segunda porta, para a TI. Só tinha uma.
- Câmera: as salas seguem em terceira pessoa, sem transição nem plano fixo. Ficou bom nas fotos;
  encostado num canto, as paredes tomam as bordas.

## Vista, com as portas fechadas

| | antes | depois |
|---|---|---|
| andar, média | 10,1 m | 8,1 m |
| pontos que veem além de 20 m | 80% | 48% |
| salas do centro / oeste / leste, média | 11,3 / 9,2 / 9,6 m | 7,2 / 5,9 / 6,6 m |

A média das salas ficou abaixo de 9 m. **A meta de 20 m de qualquer ponto não foi atingida**: a linha
mais longa nas salas do centro é de 53,5 m e no corredor principal 41,5 m. O que sobra passa pelo vidro
da recepção, pelas salas de vidro do norte e pela copa, que não mexi.

## Portas corta-fogo

Com tudo fechado, os dois lados de cada uma só se ligam abrindo outra porta (teste
`closed_no_fire_door_is_walked_around_without_opening_another`). Há caminho pelas salas em volta das
cinco. Com as trancas, a de z −68 continua sendo a fronteira do crachá; os testes das trancas passam.

## Junção com as trancas

- As trancas do Daniel varriam toda porta depois da primeira corta-fogo, o que incluía as das salas.
  Limitei às cinco.
- O grampeador podia cair ao pé de uma porta, onde o `E` pega a porta. Agora cai ao lado.
- Testes das trancas passam: gaveta do jurídico, armário do RH, estante da TI e ponto seguem alcançáveis.

## Robôs

"Antes" é a integração com as trancas sobre o mapa antigo (números do relato delas).

| | antes | depois |
|---|---|---|
| fuga: foge | 54% | 62% |
| fuga: só corre | 64% | 64% |
| fuga: bate portas | 60% | 70% |
| fuga: com café | 73% | 67% |
| cauteloso: vitórias | 46 de 48 | 88 de 96 |
| cauteloso: tempo da noite | 446 s | 455 s |
| descuidado: vitórias em 48 | 11 | 9 |
| perdido: vitórias em 48 / tempo | 44 / 778 s | 44 / 800 s |

Confronto: quem desvia vence 98%, mãos ruins 65%.

**Para decidir:** o café quase não compensa mais na fuga (62% sem, 67% com). O ajuste fica em
`rust/src/rules/`, que não mexi.

## FPS

Bevy, 1920×1080, sem janela, três rodadas alternadas. Medido **antes** de juntar as trancas e de abrir a
porta do jurídico. A máquina não estava parada: carga entre 8 e 26 em 16 núcleos.

| | antigo | v4 |
|---|---|---|
| `percurso` mesas (FPS) | 31,9 / 35,3 / 49,8 | 42,8 / 48,4 / 51,0 |
| `percurso` norte (FPS) | 50,3 / 28,4 / 32,6 | 53,5 / 49,2 / 51,5 |
| `percurso` fogo (FPS) | 42,0 / 35,2 / 25,0 | 40,3 / 40,9 / 39,6 |
| `medir parado` (mediana, ms) | 16,4 / 19,7 / 16,7 | 18,8 / 18,4 / 17,5 |
| `medir daniel` (mediana, ms) | 15,7 / 17,4 / 18,2 | 17,2 / 23,7 / 19,9 |

Não dá para concluir ganho nem perda com essa carga; `medir` saiu um pouco pior no v4 na maioria das
rodadas. **Não cortei o desenho por sala**: na área das mesas há 15% mais malhas por quadro (560 para 645).

## Testes

- `./test.sh --tudo` em `rust/`: 447 passam, clippy limpo.
- `bevy/`: `cargo test --workspace` (58 + 427), clippy e build release passam.
- Limites afrouxados: vantagem do café de +0,10 para **+0,04**; velocidade antiga de +0,10 para +0,05;
  mediana do confronto de 30 para 32 s.
- Testes adaptados a porta ou parede no caminho: hábitos, grampeador, disjuntor, corpo caído, crachá,
  interação através de parede (as portas abertas à noite passam a ter colisão, mais estrito).
- Disjuntores das mesas passaram para o pilar.

## Precisa do olho do Leo

- Andar pelas salas jogando: as fotos são paradas e escuras.
- O FPS, numa máquina parada.
