# O mapa saiu do celular e virou uma planta de papel

## O que entrou
- **Achar:** a planta está caída no corredor principal, em (8,45; -26,7), junto da parede do depósito. É o ponto sugerido, no chão. Fica a uns 12 m do começo da noite, sem tranca no caminho (um teste confere). Pegar abre a folha no andar inteiro e mostra a tecla.
- **Folha:** papel amassado, dobras, café, fitas, impresso falhado e letra à mão, pintados pelo jogo. Páginas: Andar, Copa, Norte, Centro e Sul.
- **Anotações:** X na porta que o Leo tentou e continua trancada (some ao destrancar), laço com o nome no painel cuja sala ele visitou, visto verde no que fez, `?` onde procurar um papel pedido, "salvar", "saída", o trecho em chamas e o "eu" azul. O que ele descobre antes de achar a planta já aparece marcado.
- **Celular:** Fazer, Msg e Pistas. Saíram a página do mapa, a legenda e os textos que citavam o mapa do celular.
- **Salvar:** campos próprios (`plan` e `doors_tried`). Um teste carrega um salvamento sem eles. Ser pego depois de uma sabotagem não apaga a planta nem as anotações.

## Teclas
`M` abre e guarda, `Z` troca de ala, `X` volta para a ala em que se está, `Esc` guarda. Sem a planta: "Falta um mapa. Deve haver uma planta do andar por aí."
O jogo continua: anda-se devagar e sem correr. Celular, mochila, painel, esconderijo, arremesso, tiro ou agarrão guardam a folha. Com ela aberta, `X` não recentra a câmera do Bevy.

## Diferenças do protótipo, e por quê
- Sem a mesa de madeira: atrás da folha fica o andar escurecido, porque o jogo não para.
- Sem a caixa de texto embaixo: há só as teclas, e uma tarja quando algo não pode esperar.
- Sem hachura nas salas não vistas: a decisão foi começar só com paredes.
- Cada ala mostra só o que é dela. No protótipo, marcas e nomes eram cortados na beirada e o título caía sobre uma parede.
- As paredes dos corredores saem finas onde, no jogo, são de vidro.
- A copa é uma página própria, com o norte para cima; nas outras ele fica à esquerda. Uma seta impressa diz qual é.
- Título "o escritório", sem "18h", porque a hora passa.
- Nome da sala abreviado quando não cabe (DEP, SERV., WC). O elevador fica sem nome.
- No aviso de `E` e nos bolsos ela se chama "mapa": o nome comprido cobria as teclas da mochila.

## Testes
- `rust/ ./test.sh --tudo`: 473 passaram, 0 falharam; clippy limpo.
- `bevy/ cargo test --release --workspace`: 58 + 457 passaram, 0 falharam. 25 do núcleo são ignorados ali por serem lentos; o `--tudo` do `rust/` os roda.
- `bevy/ cargo clippy` (com `-D warnings`) limpo e `cargo build --release` ok.
- Custo de pintar (teste do `rust/`): 98 ms na primeira vez, 27 ms ao trocar de página, 14 ms quando a luz acompanha quem anda.

## Pendências
- **Não joguei à mão:** as teclas foram conferidas por testes, e a imagem, pelas fotos do Bevy.
- **Versão raylib não fotografada nem `test_package.sh` rodado:** falta o `xvfb-run` nesta máquina. Ela compila e passa nos testes.
- `fotos` sai com código 1 mesmo salvando tudo: a cena da luta termina sem o Daniel cair. Já era assim: os binários de `puzzles`, `trancas` e `mapa-fechado` também saem com 1. Não mexi.
- Na terceira pessoa o corpo do Leo não faz o gesto de segurar a folha.
- Olhando a planta de muito perto, o corpo do Leo a cobre em parte; ao se aproximar ela aparece bem (`79-planta-passando`).

## Fotos (`fotos/`)
- `79-planta-*`: no cenário, antes de pegar.
- `80-mapa-*`: recém-achada e em branco.
- `81-mapa-no-meio-*`: meio da noite, cada página.
- `82-mapa-cheio-*`: tudo descoberto, cada página.
- `83-mapa-estando-*`: o "eu" em cada ala e numa beirada.
- `84-mapa-*`: abrindo, com aviso, com fogo e sem lanterna.
- `99-mapa-com-marca-*`: papéis a procurar.
- `c-*`: celular sem o mapa, e os bolsos.
- `lado-a-lado.jpg`: protótipo à esquerda, jogo à direita.
