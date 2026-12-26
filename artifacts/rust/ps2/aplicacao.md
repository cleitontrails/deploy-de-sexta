# A proposta C no jogo inteiro

A proposta C é agora o visual padrão do jogo em Rust, com o nome **Alto**. O visual anterior continua nas opções, como **Leve**.

**Falta o mais importante: ninguém mediu o Alto numa placa de vídeo de verdade.** Esta máquina não tem placa. Não sei quantos quadros por segundo a Intel UHD 770 vai dar. O jogo se ajusta sozinho se ela não der conta, e a seção "Para testar na UHD 770" diz o que olhar.

## O que ver

| Imagem | O que mostra |
| --- | --- |
| `aplicacao-jogo-inteiro.jpg` | 16 situações no Alto: título, salas, personagens, confronto, incêndio, final, opções, celular, mochila e senha |
| `aplicacao-antes-e-depois.jpg` | quatro pares: a proposta C como foi aprovada, à esquerda, e como ficou, à direita |
| `aplicacao-qualidades.jpg` | o mesmo lugar no Leve e no Alto em qualidade baixa, média e alta |
| `aplicacao-*.png` | cinco cenas em tamanho original |

## O que mudou

- **Tudo passa pelo visual novo:** salas, móveis, portas, vidro, itens, arma, mãos, celular, mochila, personagens em todas as posturas, confronto, incêndio, final e menus.
- **Móveis e portas com mais polígonos:** teclas, puxadores, fechaduras, dobradiças, rodízios, molduras de tela e quinas mais redondas.
- **Daniel na lanterna:** deixou de estourar. Na área do corpo dele, os pontos muito claros (acima de 200 de 255) caíram de 12,9% para 2,1%.
- **Textos nítidos:** as letras são redesenhadas em alta resolução, com todos os acentos, também nas placas e telas do cenário.
- **Tela de carregamento** com barra.

## Opções de gráficos

| Opção | Como é |
| --- | --- |
| Gráficos: automático | o padrão. Alto com placa de vídeo, Leve sem ela |
| Gráficos: Alto ou Leve | fica no que foi escolhido. A troca vale na hora, sem fechar o jogo |
| Qualidade do Alto | baixa (640x480), média (960x720, o padrão) ou alta (1280x960) |

No automático, se os quadros não se sustentarem, o jogo baixa a qualidade um degrau por vez e, abaixo de 22 por segundo na baixa, passa ao Leve. Um aviso na tela conta o que mudou. Testei esse caminho aqui com um programa provisório que fingia haver placa: ele desceu até o Leve em cerca de 15 segundos de jogo.

## Medições

Máquina com 2 núcleos, **sem placa de vídeo**, e com outro programa pesado aberto ao mesmo tempo. Por isso os tempos absolutos estão piores que os do `report.md`; só vale comparar as colunas entre si.

Proposta C antes e depois deste trabalho, na qualidade média, alternando as duas versões:

| | Antes | Agora |
| --- | --- | --- |
| Tempo para abrir, mediana de 4 | 11,7 s | 7,1 s |
| Processador gasto para abrir, mediana de 4 | 9,3 s | 6,3 s |
| Memória no pico | 582 MB | 356 MB |
| Memória depois de abrir | 328 MB | 313 MB |
| Memória jogando, na cena do Daniel | 321 MB | 363 MB |
| Tempo por quadro, uma medição de 5 s | 310 ms | 330 ms |

Abrir ficou 39% mais rápido e o pico de memória caiu 39%. **Durante o jogo, a memória subiu cerca de 40 MB**, e o quadro não ficou mais rápido.

Os gráficos entre si, na cena do Daniel, uma medição de 6 s cada:

| | Leve | Alto, baixa | Alto, média | Alto, alta |
| --- | --- | --- | --- | --- |
| Tempo por quadro, mediana | 29 ms | 166 ms | 363 ms | 655 ms |
| Memória no pico | 162 MB | 329 MB | 365 MB | 404 MB |

Sem placa de vídeo, nenhuma qualidade do Alto é jogável. É por isso que o automático usa o Leve nesse caso.

## Testes

- `./test.sh`: passou, com 334 testes e o clippy sem avisos.
- `./test_package.sh`: passou. Agora também tira fotos no Alto e troca os gráficos com o jogo aberto. Nessa troca, a memória foi de 166 MB no Leve a 361 MB no Alto, e voltou a 239 MB.
- **Leve comparado com o visual antigo:** das 155 fotos, 99 são idênticas. Nas outras 56 mudam a tela de opções, que tem linhas novas, e o letreiro "DISJUNTOR", que ficava atrás dos canos e veio para a frente.
- O pacote para Linux continua abrindo a partir da glibc 2.34.
- O `.exe` foi compilado, mas **nunca foi aberto num Windows**.

## Para testar na UHD 770

1. Abra o jogo com as opções no automático e jogue um minuto com o Daniel por perto.
2. Veja se aparece o aviso de que a qualidade baixou, e em que qualidade o jogo ficou.
3. Se travar ou a imagem sair errada, feche e abra pelo terminal com `--graficos leve`.

Os shaders são GLSL 3.30, mas só foram compilados pelo driver do Mesa. O da Intel no Windows pode reclamar de algo que o Mesa aceita.

## O que pode melhorar

- **O escuro está um pouco mais claro no Alto que no Leve.** Numa cena sem lanterna, a média foi de 11,5 para 21,8, de 255. As regras são as mesmas e portas e itens continuam pedindo luz, mas vale conferir jogando se o clima se manteve.
- O letreiro "Koch" da recepção é azul-escuro e fica meio escondido pela guirlanda. Já era assim.
- A máquina de lanches, os crachás e o tecido xadrez ainda partem de desenhos de baixa resolução.

## Como repetir

Na pasta `rust/`, depois de compilar, sem monitor use `xvfb-run` como no `README.md`:

```sh
target/release/deploy-de-sexta --graficos media shots <pasta>
target/release/deploy-de-sexta --graficos media amostra abrir
target/release/deploy-de-sexta --graficos media amostra medir daniel 30 6
```
