# O Daniel e os colegas (versão 0.9.0)

O Daniel agora para e conversa com os colegas, e eles reagem quando ele chega perto, no Alto e no Leve. Passaram os 357 testes e o clippy. O teste do pacote (`test_package.sh`) **não foi rodado**: ele precisa do xvfb, que não está instalado nesta máquina.

| Arquivo | O que mostra |
| --- | --- |
| `reuniao.mp4` | 32 s, sem som: ele chega, faz a reunião com o Gabriel, vai embora, e o Gabriel aponta. A ferramenta de filmagem manda a reunião começar e escolhe para onde ele volta; o resto é a simulação do jogo |
| `gabriel.jpg` | quatro momentos do vídeo |
| `colegas-alto.jpg`, `colegas-leve.jpg` | Michel, Ben Hur e Brian: ele chegando, na reunião, e depois que ele sai (poses montadas para a foto) |

## "Tem um minutinho?"

O Daniel vai até um colega preso, se curva sobre ele e fala sem parar. O colega trava, com as mãos para o alto. Isso começa de três jeitos:

| Como | Quando | Chance |
| --- | --- | --- |
| De passagem | ele vê um colega a até 6 m | 75% |
| Visita | no fim de um trecho da patrulha, com um colega a até 16 m de caminho | 50% |
| Provocada por você | ele vai ver um barulho a até 6 m de um colega e olha em volta por 1 s | sempre, se não estiver no intervalo |

| Tempo | Valor |
| --- | --- |
| Duração da reunião | 7 a 10 s |
| Intervalo com o mesmo colega | 80 s |
| Intervalo entre duas reuniões | 25 s |
| Depois de um sorteio que deu "não" | 20 s, mas um barulho ainda funciona |
| Limite para chegar até o colega | 16 s, depois ele desiste |

- **Continua perigoso:** na reunião ele ainda vê quem passa na frente e ouve barulho, e larga o colega para ir atrás.
- **Não interrompe nada:** nunca começa em perseguição, busca, revista de esconderijo, confronto ou na reta final.
- **Sem exploit:** o intervalo vale também para uma reunião interrompida.

## Os colegas

| Momento | O que fazem | Quando |
| --- | --- | --- |
| Ele chega | Um "psst" baixo e eles se calam. O Gabriel digita rápido; os outros se encolhem | a 7,5 m se o veem, 3,5 m se não |
| Ele sai | Voltam ao normal | ele fica a mais de 9,5 m por 1,2 s |
| Depois | Apontam para onde ele foi e sussurram | 4 s, no máximo a cada 40 s |

- Perto dele não dá para conversar, e o "[E] Falar com" some. A conversa que já tinha começado espera.
- **Quem segue você** também se abaixa e fica parado; quando ele sai, volta a seguir.
- **Quem já foi solto e está indo embora** não reage, para não travar na saída.
- Não há nenhuma notificação nova na tela.

## Falas novas, para aprovar

**Escrevi estas sete falas; elas não estavam no roteiro aprovado.** Cada uma sai no máximo uma vez por partida. Para trocar, edite `rust/docs/roteiro.json`.

- **Daniel:** "Opa. Tem um minutinho?", "Sistematicamente falando, é bem rapidinho.", "Vamos fazer uma reunião. Já estamos nela."
- **Brian:** "Foi pra lá. Eu não te falei nada."
- **Gabriel:** "Foi pra lá. Agora é problema de lá."
- **Michel:** "Foi pra lá. Sem previsão de retorno."
- **Ben Hur:** "Se foi pra lá, guri. Aproveita."

## Equilíbrio

- **Dificuldade igual:** em 240 noites jogadas por robôs, eles saem em 120 na 0.8.1 e em 124 agora. Sem usar as ajudas, em outras 240, são 131 com as reuniões desligadas e 124 com elas. As duas diferenças cabem no acaso.
- **Frequência perto dos colegas:** com você escondido perto de cada colega por vez, foram 44 reuniões em 80 minutos, de 3 a 7 a cada 10. Ele passa 8% do tempo nelas.
- **Frequência em partidas de robôs:** só 38 reuniões em 240 partidas. Os robôs correm e soltam os colegas cedo. Quem joga rápido pode não ver nenhuma sem provocar. Para ver mais, aumente `visit_chance` e `visit_way` em `rust/src/rules/minute.rs`.

## Testes antigos que mudei

- **Robô cauteloso:** exigia 5 vitórias em 8 noites e caiu para 3. As 240 noites mostram que ele passava por sorte: mesmo na 0.8.1, 19 dos 30 grupos de oito ficam abaixo de 5. Agora exige 16 em 48, e dá 21. É um limite proporcionalmente mais baixo, igual ao do teste vizinho.
- **Daniel parado demais:** o limite de 6 s não conta mais o tempo de reunião, que tem teste próprio.
