# Pistas: como o jogador acha os papéis

Feito sobre a `terceira-pessoa` já com o trabalho de luz (`d177d71`). Commits locais em
`leonardoksn/puzzles`, sem push. Não abri o jogo na tela de ninguém: o que se vê foi conferido
nas fotos sem janela.

## O que mudou, por camada

1. **Lampejo.** Papel por ler, pilha, café, chave, fusível, caixa de munição e crachá soltam uma
   estrela curta (0,3 s a cada 1,6 s), visível sem lanterna até 12 m. Dourada nos papéis, azulada
   no resto. Cresce um pouco de longe para não sumir na imagem. Não ilumina nada, parede tapa, e
   não toca em shader: é o material de chama que já existia. Caneca, grampeador e extintor não
   piscam, porque se jogam mas não se procuram.
2. **Painel.** Sem a informação, ele abre numa lista: "FALTAM 3 PAPÉIS" e onde está cada um.
   `E` fecha para ir procurar; uma seta mostra o painel para tentar assim mesmo.
3. **Celular.** A página Pistas guarda cada lugar em "A procurar", três por tela (Espaço passa), e
   depois em "Lidos". O mapa contorna a sala, ou um círculo de 5 m de raio fora do centro exato.
   Fora da tela, um quadrado dourado na beirada aponta o lado. O salvamento guarda o que se procura.
4. **Começo.** A noite abre com "Os painéis pedem o que está em papéis pelo andar. O celular
   anota." O começo da senha do ponto saiu da bancada da TI para a divisória 2,4 m à frente do Leo,
   à altura dos olhos.
5. **Cabeça.** Vira para um papel por ler a 6 m (o resto continua a 4 m).
6. **Lugares.** O fim da senha saiu do canto oeste do jurídico, a 15 m da porta, para a parede
   norte dele. Um teste confere, em 40 sementes, que cada papel se vê de perto e de cada porta da
   sala dele.

**Para a pista de lugar poder ser conferida**, pintei o número de cada sala de vidro ao lado da
porta, o mesmo do mapa. É texto novo no cenário.

## Robô perdido

Ele não conhece os lugares. Usa só o lampejo que entra na vista (sem parede, na frente, até 12 m)
e a marca do mapa: abre o painel, vasculha a marca, olha em volta e vai até o que piscou.

48 noites por linha:

| Robô | Vitórias | Mediana da vitória | Faixa |
| --- | --- | --- | --- |
| cauteloso que sabe os lugares | 39 | 492 s | 408–655 s |
| cauteloso perdido | 43 | 788 s | 548–1162 s |
| cauteloso perdido, sem o Daniel | 47 | 557 s | 483–668 s |
| descuidado | 16 | 214 s | 194–233 s |

- **O perdido vence mais do que o que sabe.** O que sabe é pego sempre aos 62 s numa de cada oito
  sementes (5, 13, 21, 29, 37, 45). Isso já acontecia em `29810ec`, antes deste trabalho, onde o
  cauteloso vence 37 e o descuidado 19.
- A noite perdida sem o Daniel que não acaba (1 em 48) é a semente 46, morta no confronto.
- **Limites da prova.** O robô não lê o texto da pista, não deixa de notar um lampejo que está à
  vista e não se confunde com o mapa. Ele mostra que o que o jogo desenha basta para achar tudo,
  não quanto tempo uma pessoa leva.

## Verificação

- `rust/`: `./test.sh --tudo` 427 passam (lentos incluídos); clippy limpo.
- `bevy/`: 58 + 407 passam, 24 lentos ignorados; clippy limpo; release compila.
- Nenhum limite de teste afrouxado. Testes ajustados porque o comportamento mudou:
  - o que é escrito no cenário agora inclui os números de 1 a 13;
  - o primeiro papel está pregado numa divisória, de propósito;
  - a pista de lugar pode dizer "sala de vidro", mas nunca nome de setor;
  - o teste da pausa esvazia a fila de avisos, que sem som ninguém esvazia.
- Um aviso longo agora fica na tela pelo tempo de leitura (antes, sempre 2,5 s).

## Para juntar com a `trancas`

- A pista de lugar agora é o campo `hint` de `CluePlace` (a função `clue_hint` saiu). Os lugares
  novos dela (armário do RH, estante da TI, 11 salas) precisam do texto certo: `ROOM_HINTS` em
  `world/puzzles.rs` perde a sala 2.
- Lampejo, marca, painel e celular seguem o papel onde ele estiver.
- Itens novos para pegar (pé de cabra, crachá provisório) precisam entrar em `Thing::glints` ou em
  `Office::glint_spots`.
- O começo da senha saiu da bancada da TI, que a spec dela marca como "igual".

## Para o olho de quem joga

- Se o lampejo é chamativo na medida certa, ou parece enfeite de arcade demais.
- O número junto à porta lava um pouco quando a lanterna bate em cheio.
- A noite perdida leva uns 13 minutos na mediana do robô.

## Fotos (`pistas/`)

- `96-papel-a-{3,8,12}m-{apagada,acesa}.png`
- `97-comeco-da-noite.png`
- `98-sem-pista-{disjuntores,terminal}.png`
- `99-pistas-a-procurar-{a,b}.png`
- `99-mapa-com-marca.png`, `99-mapa-com-marca-perto.png`
- `99-numero-da-sala.png`
