# Celular novo

Pedido: as notificações caem por cima do celular, a tela é estreita e o mapa não se lê.
Refazer o aparelho, o mapa e a regra do que pode cobrir o quê. O jogo não pausa.

## Aparelho

- Tela de **144 x 176 pontos** (a resolução de um aparelho de 2008), mostrada a 1,25 sobre a
  imagem: 180 x 220 de 240 de altura (92%). A letra fica 25% maior que antes.
- À direita, à altura do meio. O jogo continua atrás, escurecido (45%) em volta do aparelho.
- Poucos tons: fundo azul-petróleo quase preto, um claro, um apagado, âmbar para o que se
  procura, vermelho para perigo e trancado, verde para saída e salvar.

```
+------------------------+
| 18:42  *2       luz ▮▮▮|  barra: relógio, mensagens novas, lanterna/bateria
| RECEPÇÃO               |  título: onde se está (mapa) ou nome da página
|                        |
|       conteúdo         |
|                        |
| Z zoom   setas mover   |  teclas da página
| Mapa Msg Pistas Objet. |  páginas; a atual invertida; Espaço passa
+------------------------+
```

### Mapa
```
| 18:42           ▮▮▮  |
| SALA 3               |
| ┌────┬────┐ ·        |   paredes claras, vidro ciano, portas:
| │Sala│Sala╪          |   fechada = barra, aberta = folha em L,
| │ 3  │ 4  │          |   trancada = barra vermelha com cadeado
| └─▬──┴──╲─┘   ▲      |   você = seta amarela
|   RECEPÇÃO    [S]    |
| Z zoom   X centro    |
```
- Dois zooms: **região** (4,5 pontos por metro, ~32 x 33 m) e **andar** (o andar inteiro).
- Setas rolam; `X` volta ao jogador; `Z` troca o zoom. WASD continua andando.
- Névoa: desde o começo, o contorno do andar. Sala visitada ganha chão, paredes, portas,
  nome e o que há nela. Porta trancada vista fica marcada.
- Portas com tranca: vermelha com cadeado (trancada, também a que o Daniel trancou), verde (liberada),
  laranja com a tranca atravessada (atalho barrado). No zoom do andar, um ponto da mesma cor.
- Símbolos: sabotagem por fazer (âmbar) e feita (verde riscado), salvar, saída, papel a
  procurar (contorno ou círculo âmbar com "?"), fogo. **O Daniel não aparece**: o chiado já
  avisa e um ponto no mapa tiraria o medo.
- Nomes dentro da sala só quando cabem. Salas com número na porta aparecem como "Sala N".
  No zoom do andar não há nomes, só as formas e os símbolos.
- Tudo sai de `ZONES`, `WALLS`, `DOORS` e do estado do jogo: mudou o mundo, mudou o mapa.

### Mensagens
Lista da mais nova para a mais velha; novas com `*`. Setas rolam.

### Pistas
Primeiro o **desenho dos cabos**, assim que o papel é lido: grande, com os nomes, cores e números do
painel. Depois "A procurar" (âmbar) e o conteúdo de cada papel lido: senhas e ordem, com buracos no
que falta. Não há lista de nomes. Setas rolam.

Tirado a até 2,5 m de um painel por sabotar, o celular abre direto na pista dele. Com o painel aberto,
a pista lida aparece num cartão à direita, sem sair; os cabos ficam nas mesmas linhas do painel.

### Objetivos
O passo atual em frase direta, as quatro sabotagens com o estado, e a chave dos símbolos do
mapa. Setas rolam.

## Camadas (regra única)

1. Mundo.
2. Avisos do jogo (objetivo, aviso, legenda, "[E] ...", fogo, munição, mão, bateria).
3. Um só aparelho ou janela: celular, **ou** painel/papel, **ou** mochila, **ou** baú.
4. Pausa e telas de fim: cobrem tudo, e as camadas 2 e 3 não são desenhadas.

- A camada 2 nunca entra no retângulo da camada 3. Com o celular na mão, ela vai para a
  coluna à esquerda dele. Com painel/mochila/baú, só o que já tem lugar dentro da janela.
- Mensagem nova com o celular na mão: não abre faixa; acende o envelope e o contador na
  barra (pisca se for urgente) e entra na página Mensagens.
- **Teste**: em cada tela, em várias formas de janela, nenhum texto cruza outro e nenhum
  texto de fora entra no retângulo do aparelho.

## Teclas

`Tab` tira/guarda, `Espaço` (ou clique) passa a página, setas rolam (mapa e listas), `Z`
zoom, `X` centrar. Com o celular na mão as setas não andam; WASD anda.

## Plano

1. Testes do mapa (`phone_map`): névoa, paredes e portas vindas do mundo, zoom do andar cabe,
   nomes cabem na sala, rolagem limitada.
2. Testes das páginas e teclas (`handset`): ordem, rolagem, zoom, não lidas, salvar.
3. Teste de camadas (no `nucleo`, que desenha sem janela).
4. `world/phone_map.rs` (o que mostrar), `gfx/map.rs` e `gfx/phone.rs` (como pintar).
5. Geometria do aparelho (`hands.rs`), coluna da camada 2 (`interface.rs`).
6. Teclas nas duas versões; fotos em `artifacts/celular/`; relato.

## Plaquinhas

O número grande que brilhava ao lado das salas de vidro virou uma placa de 15 x 10 cm, a 1,58 m, do
lado de fora e junto do batente, suja e sem luz própria: lê-se de perto com a lanterna.
