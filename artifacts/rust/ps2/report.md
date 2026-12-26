# Propostas de gráfico estilo PlayStation 2

> A proposta C foi escolhida e aplicada: veja `aplicacao.md`. Este relatório fica como registro. As propostas A e B e os comandos do fim da página existem só no commit `2caedc5`.

Três visuais desenhados de verdade pelo jogo em Rust, nas mesmas câmeras do visual atual. Nada foi baixado: texturas, modelos e efeitos são gerados por código. O jogo normal não mudou: as 155 fotos do comando `shots` saem idênticas, byte a byte, às de antes.

**Recomendação: C, com o visual atual mantido como opção leve para PC sem placa de vídeo.** A C é a que mais muda o jogo e a que mais assusta de perto, mas não é jogável sem placa de vídeo (cerca de 6 quadros por segundo nesta máquina).

## O que ver

| Cena | Folha comparativa |
| --- | --- |
| Área de trabalho | `folha-1-area-de-trabalho.jpg` |
| Corredor | `folha-2-corredor.jpg` |
| Daniel de perto | `folha-3-daniel-de-perto.jpg` |
| Colega de perto | `folha-4-colega-de-perto.jpg` |
| Lanterna no escuro | `folha-5-lanterna-no-escuro.jpg` |
| Extras | `folha-extra-*.jpg`: rosto do Daniel, perseguição, incêndio, servidores e os outros três colegas |

As imagens separadas dessas cinco cenas têm o nome da cena e o do visual: `-atual`, `-a`, `-b` ou `-c`.

Vídeos de 12 segundos, com o mesmo roteiro (Daniel vem e corre, passeio entre as mesas, incêndio): `video-atual.mp4`, `video-a.mp4`, `video-b.mp4`, `video-c.mp4` e os quatro juntos em `video-comparativo.mp4`. Foram gravados quadro a quadro: mostram o movimento a 30 quadros por segundo, e não a velocidade nesta máquina.

## Medições

Máquina de teste: 2 núcleos, **sem placa de vídeo** (o processador faz o desenho todo). Cena com o Daniel perseguindo, limite de 30 quadros, 10 segundos, um visual por vez. Abertura: mediana de três vezes.

| | Atual | A | B | C |
| --- | --- | --- | --- | --- |
| Tamanho da imagem | 320x240 | 640x448 | 640x480 | 960x720 |
| CPU (100% = um núcleo) | 56% | 159% | 152% | 165% |
| Tempo por quadro, mediana | 13 ms | 47 ms | 51 ms | 147 ms |
| Quadros por segundo obtidos (limite 30) | 30 | 20 | 18 | 6 |
| Memória em uso | 163 MB | 244 MB | 253 MB | 347 MB |
| Memória no pico (ao abrir) | 163 MB | 261 MB | 269 MB | 586 MB |
| Tempo para abrir | 0,8 s | 2,5 s | 2,4 s | 5,6 s |

O executável passou de 7,26 para 7,45 MB, com as três propostas dentro.

**Não medido:** nenhum computador com placa de vídeo. Espero que uma placa comum rode a C com folga, mas isso precisa ser confirmado antes de decidir. A CPU de A, B e C parece próxima porque as três já ocupam quase toda a máquina; a diferença real está no tempo por quadro.

## O que as três têm em comum

- Daniel com mais de 30 mil vértices: gordo como aprovado, com dobras no paletó, dentes, gengiva e língua modelados, pálpebras e unhas.
- Colegas com rosto esculpido (nariz, lábios, pálpebras, orelhas), mãos com dedos e unhas, e ombros arredondados.
- Movimento contínuo do Daniel entre os passos, transição entre posturas, respiração, barriga que balança e cabeça que se mexe sozinha.
- Luz calculada por pixel, com sombra da lanterna e da luminária mais próxima.
- Poeira no ar; fumaça e brasas no incêndio; papéis no chão que voam quando alguém passa.
- As luzes que piscam e os balões que reagem já existiam no jogo e continuam.

Os colegas presos continuam travados e tremendo, porque isso faz parte da história.

## A: terror fiel

**O que muda:** aparência dos jogos de terror da época. Névoa que se move e pega a luz da lanterna, granulado de filme, cores lavadas e o leve borrão das televisões. Texturas de 256 pixels em 16 bits.

**O que se perde:** nitidez e alcance da visão. A névoa esconde o fundo e o granulado cobre detalhes dos rostos. Como ela pode esconder o Daniel de longe, a dificuldade muda e precisa ser testada jogando.

**Sem placa de vídeo:** risco médio. 20 quadros por segundo aqui; precisaria de ajustes para chegar a 30.

**Esforço para o jogo todo:** médio.

## B: limpo

**O que muda:** imagem nítida, com menos sujeira, reflexo da sala no piso de madeira e de azulejo, brilho em volta das luzes e bordas suavizadas. É a mais fácil de enxergar.

**O que se perde:** parte do clima. Sem névoa e com menos sujeira, o escritório assusta menos, e fica mais visível o que tem poucos polígonos, como os móveis.

**Sem placa de vídeo:** risco médio para alto. 18 quadros por segundo aqui, porque a sala é desenhada de novo para o reflexo.

**Esforço para o jogo todo:** médio.

## C: ambiciosa (recomendada)

**O que muda:** junta as duas e acrescenta:

- Texturas de 512 pixels, com relevo que reage à luz.
- Feixes de luz na névoa, recortados pela sombra dos objetos.
- Sombras que ficam mais suaves com a distância e cantos naturalmente mais escuros.
- Luz que atravessa um pouco a pele.
- Reflexo no piso em resolução maior, ar quente que distorce a imagem no incêndio e um leve efeito de lente.

**O que se perde:** o ar de console antigo. Fica mais perto de um jogo do fim da geração PS2 ou do começo da seguinte. Também perde a leveza: abre em 5,6 s e chega a 586 MB ao abrir.

**Sem placa de vídeo:** risco alto. Com 6 quadros por segundo aqui, não dá para jogar. O jogo teria de detectar isso e usar um visual leve.

**Esforço para o jogo todo:** alto.

## O que falta para aplicar ao jogo

O código das amostras já desenha o andar inteiro, então boa parte serve de base. Falta, para qualquer uma:

1. Tornar o visual escolhido o padrão, com opção no menu e troca automática em PC fraco.
2. Conferir todas as salas, o confronto, o celular, a mochila e o final. Aqui só foram vistas as cenas das imagens e dos vídeos.
3. Refazer textos e menus: continuam com a letra de baixa resolução, só ampliada.
4. Ajustar a dificuldade com o que passa a ser visto ou escondido.

Para a C, além disso: medir em placas de vídeo reais, reduzir o tempo de abertura e a memória ao abrir, e melhorar os móveis, que não ganharam polígonos.

Os três visuais dividem quase todo o código. Trocar de proposta depois, ou misturar partes (por exemplo, a C com o granulado da A), é barato.

## Como repetir

Na pasta `rust/`, depois de compilar:

```sh
target/release/deploy-de-sexta amostra c fotos <pasta>
target/release/deploy-de-sexta amostra c video <arquivo.mp4>
target/release/deploy-de-sexta amostra c medir daniel 30 10
target/release/deploy-de-sexta amostra c abrir
```

Troque `c` por `atual`, `a` ou `b`. O código fica em `rust/src/sample/`.
