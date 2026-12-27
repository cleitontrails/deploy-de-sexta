# Celular novo: relato

## O que mudou

- **Aparelho grande**: 92% da altura da imagem, à direita, com o jogo escurecido e correndo atrás.
  Barra de estado (relógio, mensagens novas, lanterna e bateria) e quatro abas: Mapa, Msg, Pistas, Fazer.
- **Nada por cima dele**: avisos vão para a coluna à esquerda; mensagem nova acende o envelope na barra.
  A regra das camadas está na spec e tem teste de sobreposição de texto em cada tela.
- **Mapa**: planta vinda do mesmo dado do mundo, com paredes, vidro, portas, nomes dentro das salas e
  símbolos. Dois zooms, setas, `Z` e `X`.
- **Trancas** (depois do merge): trancada em vermelho, liberada em verde, atalho barrado em laranja.
  Chaves e crachá aparecem em "Nos bolsos".
- **Plaquinhas**: no lugar do número que brilhava, placa pequena ao lado do batente.

## Pistas à mão (defeito do desenho dos cabos)

No celular atual o desenho não dá para rever: a lista só dá o nome. Agora:

- o desenho é a primeira entrada de Pistas, grande, como no painel;
- cada papel lido mostra o que diz (senha, ordem, desenho); a lista "Lidos" saiu;
- diante de um painel, `Tab` abre direto na pista dele;
- com o painel aberto, a pista fica num cartão à direita, sem precisar sair.

Para você mudar: o cartão aparece sozinho (sem tecla) e a distância para "diante do painel" é de 2,5 m.
Fotos em `pistas/`.

## Mapa v4 (salas no sul)

Junto ao `9bf7877`. As salas novas não têm nome próprio no mundo: ficam como divisórias dentro das áreas
"Mesas", com um nome por área, que agora procura sozinho um lugar sem parede nem porta. A névoa continua
por área: entrar numa sala mostra as divisórias da área inteira. Fotos em `sul.png` e `depois/c-sul-*`.

## Fotos

- `antes-e-depois.png`: o mesmo lugar nas duas versões.
- `depois/`: cada página (`c-pagina-*`), o mapa nos dois zooms em três pontos (`c-mapa-*`), a névoa,
  a mensagem chegando (`c-chega-*`) e as trancas (`c-trancas-*`).
- `plaquinhas.png`: tiradas em **primeira pessoa** (tecla `V`).

## Decisões para você mudar se quiser

- Névoa de exploração: o contorno do andar aparece desde o começo; o resto, ao visitar.
- O Daniel não aparece no mapa: o chiado já avisa.
- No zoom do andar inteiro não há nomes, só formas e símbolos.
- Na legenda, porta destrancada se chama "liberada" (a palavra inteira não cabia).
- A quarta aba se chama "Fazer" (a página é "O que fazer"), não "Objetivos".
- O celular pequeno do canto da tela saiu (nunca subia no jogo).

## Consertado no caminho

- **Mochila com os quadros pretos**: a máscara do escuro, que veio na correção de luz da
  `terceira-pessoa`, também era desenhada pelas câmeras dos itens. Vale conferir a integração.

## Ressalvas

- **Plaquinha em terceira pessoa**: o corpo do Leo costuma tapar a placa, e não consegui uma foto em
  que se leia. Em primeira pessoa lê-se de perto. Se for preciso ler sem apertar `V`, a placa tem de
  crescer ou subir. Nas salas de vidro ela fica colada no vidro, e parece solta.
- Os avisos de fogo ainda dizem "Sala Grande 3" onde a placa e o mapa dizem um número.
- Mensagens lidas não entram no salvamento (já não entravam).
- **FPS**: a máquina estava carregada (carga 20 a 33, outro jogo rodando). `medir parado` deu mediana
  de 36 e 29 ms; `medir celular`, 34 e 24 ms. O ruído é grande; nada indica que o celular custe quadros.
  Os números absolutos não valem.

## Testes

Depois do mapa v4: `./test.sh --tudo`, testes e clippy do `bevy` e build release passam.
