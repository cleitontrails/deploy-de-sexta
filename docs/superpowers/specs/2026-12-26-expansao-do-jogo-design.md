# Expansão do jogo: alas, puzzles e outro mundo

Proposta de design saída da conversa de 26/12/2026. Vale para a versão Rust + Bevy. Nada aqui está
implementado. É o documento-mãe: cada uma das partes ganha a sua spec e o seu plano antes de
ser feita.

## O problema

O jogo está simples em quatro pontos:

1. Falta o que pensar: as sabotagens são só segurar `E`.
2. Falta progressão: o andar está todo aberto desde o início.
3. Falta variedade de ameaça: é sempre o mesmo Daniel, do mesmo jeito.
4. Acaba rápido e não dá vontade de voltar.

O mapa novo (98 x 153 m) aumenta o andar, mas continua sendo um andar só.

## O que vale sempre

- Texturas pintadas, sujas e apagadas; escuro, névoa densa, lanterna necessária; animação dura.
- Sem colegas nem NPCs. Os únicos nomes de pessoas são Leo e Daniel.
- Sem nomes de mesas nem de setores no cenário; só o logo "Grupo Koch" fora da recepção. Os nomes
  de salas neste documento servem para conversar; as pistas descrevem lugares por desenho ou cor.
- Controles sem mouse.

## Decisões

| Assunto | Decisão |
|---|---|
| Estrutura | um andar, dois mundos: fase 1 no andar normal, fase 2 no outro mundo |
| Abertura do andar | quatro alas em sequência (sul, centro, norte, fundo), com atalhos de volta |
| Puzzles | painel em close, sem mouse, com o tempo correndo; solução sorteada a cada partida |
| Ameaça | Daniel muda a cada sabotagem; um inimigo fraco, atraído pela luz, só no outro mundo |
| Ser pego | o Leo tem vida; o agarrão do Daniel não mata de primeira; sem vida, volta ao último salvamento, feito nas salas seguras |
| Arsenal | pequeno, cada peça com dois usos |
| Rejogar | nota final, dois finais e modo difícil |
| Ordem | fase 1 completa primeiro, jogar, depois a fase 2 |

## Fase 1: o andar normal

Duração esperada: 25 a 40 minutos na primeira vez.

### Sul (começo)

- O jogador começa na sala da TI. As portas corta-fogo dos dois corredores estão fechadas e pedem
  crachá. O do Leo foi bloqueado pelo Daniel: a primeira mensagem no celular avisa.
- O depósito é a primeira sala segura. A chave está numa gaveta do Jurídico. Dentro dele fica o pé
  de cabra.
- Sabotagem 1, ponto e e-mail no RH: o terminal pede uma senha. A pista está em dois papéis, um na
  TI e outro num armário que só o pé de cabra abre.
- Ao apagar o ponto, o terminal imprime um crachá provisório, que abre as portas corta-fogo.

### Centro

- Recepção, escada, servidores e auditório. A escada é a saída e só abre com crachá de gestor, o
  do Daniel.
- Sabotagem 2, rede nos servidores: ligar os cabos conforme um diagrama. O diagrama está na estante
  da TI. Quem já o leu tem a pista nas notas; quem não leu volta ao sul pelo atalho.
- Derrubar a rede solta as fechaduras eletrônicas do norte.
- Telão do auditório: opcional, com senha num post-it. Enfraquece o Daniel no confronto, como hoje.

### Norte

- As treze salas de vidro. O Daniel enxerga o jogador através das paredes.
- A ordem dos disjuntores está rasgada em três pedaços, em três salas sorteadas. A chave da
  despensa está numa quarta.

### Fundo

- Copa, cozinha, despensa (segunda sala segura) e o quadro geral.
- Sabotagem 3, quadro geral: acionar os disjuntores na ordem dos três pedaços. Errar religa tudo e
  faz barulho.
- Ao desligar o último, a luz cai no andar inteiro e começa a fase 2.

### Regras da fase

- Cada ala aberta destrava um atalho de volta, que só abre por dentro.
- Nenhuma tranca pode prender o jogador nem um item necessário.
- Errar um puzzle faz barulho e atrai o Daniel. Sair do painel (`Esc`) mantém o progresso.
- Dos efeitos que as sabotagens têm hoje sobre o Daniel, ficam os da rede (o diretor de tensão
  deixa de escolher a região do jogador), do ponto (ele descansa mais depois de cada perseguição)
  e do telão (velocidade). O do quadro geral sai, porque agora ele dispara a virada. Cada
  sabotagem tira uma coisa dele e lhe dá um comportamento novo.

## O Daniel por estágios

Cada sabotagem soma um comportamento, e nenhum some.

| Depois de | Ele passa a |
|---|---|
| nada | patrulhar e perseguir como hoje; dá a volta nas portas trancadas |
| primeira sabotagem | lembrar esconderijos onde já achou o Leo e conferir portas que achou abertas; com as trancas da parte 1, também trancar portas atrás de si (o crachá destranca, em alguns segundos) |
| segunda | ir ao disjuntor quando um setor apaga e não cair duas vezes seguidas num arremesso; com os puzzles da parte 2, também conferir o último lugar onde houve barulho de puzzle |
| terceira | parar de patrulhar: no outro mundo ele só aparece em momentos marcados |

O detalhe está na [spec da parte 4b](2026-12-26-daniel-estagios-e-celular-design.md).

## Celular que chia

- Com o Daniel a menos de cerca de 15 m, o celular solta estática, mais forte quanto mais perto,
  mesmo no bolso. Não diz a direção.
- No outro mundo chia também para os fracos, com um som diferente.

## Fase 2: o outro mundo

Duração esperada: 20 a 30 minutos.

### A virada

O quadro geral cai, a tela fica preta por alguns segundos, soa uma sirene de no-break e a luz de
emergência acende vermelha. A vida do Leo volta inteira e o jogo salva sozinho nesse momento, para
o salvamento automático nunca nascer sem saída.

### O que muda no andar

- A planta é a mesma. Muda a pele: ferrugem, grade no lugar de forro e carpete, vidro fosco e sujo,
  névoa avermelhada.
- A tabela de portas é outra: algumas portas aparecem soldadas e três ou quatro paredes ganham
  passagens. As salas de vidro ficam opacas, e o norte vira um labirinto.
- O depósito continua seguro. A despensa, não. Surge uma terceira sala segura no norte, que só
  existe neste mundo, para haver uma no caminho até a escada.
- A caixa vermelha do corredor principal abre e entrega a pistola, com um carregador.

### O objetivo

Atravessar o andar de volta, do fundo até a escada, por três trechos:

1. **Fundo:** a saída da copa está fechada por uma porta de enrolar. Abre religando um circuito só
   no quadro geral, com solução nova. A luz do andar não volta.
2. **Norte:** as salas opacas formam um labirinto, com os fracos junto das passagens. Não há
   painel; o desafio é achar o caminho gastando pouca luz.
3. **Centro:** a porta para a recepção é eletrônica e só abre religando um cabo nos servidores,
   com diagrama novo.

No fim: confronto com as regras de hoje (derrubar o Daniel, pegar o crachá), incêndio e fuga.
Quando o fogo começa, os fracos caem e não levantam mais.

### Os fracos

- De seis a oito, parados e de costas até notarem luz a cerca de 8 m.
- Lentos (mais lentos que o andar do jogador), cegos e surdos a passos.
- Encostar prende o jogador por 1 s e tira um quarto da vida.
- Dois tiros ou três golpes de pé de cabra derrubam um por cerca de 40 s; depois ele levanta.
- O jato do extintor os desorienta. Um sinalizador no chão os puxa por cerca de 20 s.
- Ficam onde é preciso luz para agir: junto de portas, painéis e papéis. Como hoje, quase nada
  responde no escuro, então apagar a lanterna e passar andando não resolve.

### O Daniel no outro mundo

Aparece em quatro momentos marcados: um por trecho, mais o confronto. O celular anuncia. Persegue
até perder o jogador de vista, pela regra de desistência de hoje, ou até o jogador entrar na sala
segura. Depois some até o próximo momento.

### Vida do Leo

O Leo passa a ter vida, que hoje não existe, nas duas fases. São quatro quartos. Não há número na
tela: a imagem perde cor e a respiração pesa. A vida não volta sozinha. Cada café devolve metade;
os cafés soltos são poucos e não reaparecem, e duas máquinas fazem
um café novo com barulho e descanso longo. O detalhe está na
[spec da parte 4a](2026-12-26-vida-e-agarrao-design.md).

O Daniel deixa de pegar de uma vez. O agarrão tira metade da vida e o jogador se solta, com o
Daniel parado por um instante. Um segundo agarrão sem café no meio é o fim. No confronto final vale
o mesmo.

## Salas seguras e salvamento

- Duas salas na fase 1: depósito (sul) e despensa (fundo). Na fase 2: depósito e a sala do norte.
- Nem o Daniel nem os fracos entram. O Daniel desiste da perseguição na porta. Uma música própria
  toca só lá dentro.
- Cada sala tem um ponto de salvar e um baú. O baú é um só, com o mesmo conteúdo em todas.
- Um arquivo de salvamento, mais o automático da virada. O título ganha "Continuar".
- Ficar sem vida volta ao último salvamento.
- Modo normal: salvar à vontade. Modo difícil: cada salvamento gasta um cartucho de tinta.
- O arquivo guarda: missão, mundo, vida, portas, itens, cafés e máquinas, baú, puzzles sorteados,
  papéis lidos, estágio do Daniel e os contadores da nota.

## Itens

| Item | Onde aparece | Usos |
|---|---|---|
| Pé de cabra | depósito | abre armários e gavetas emperradas; golpe contra os fracos; empurra o Daniel por 1 s |
| Pistola | caixa vermelha, a partir da virada | fracos e confronto; fora do confronto a munição é contada e as caixas não voltam; no confronto valem as caixas que voltam, como hoje |
| Extintor | como hoje | fogo; cega o Daniel por 2 s; desorienta os fracos |
| Sinalizador | outro mundo, dois ou três | no chão, puxa os fracos |
| Café | como hoje, em menor número | devolve metade da vida; vira caneca |
| Caneca e grampeador | como hoje | distração de som, só para o Daniel |
| Cartucho de tinta | modo difícil | salvar |

- Chaves, crachás, fusíveis e papéis não ocupam os quatro espaços da mochila.
- Com a corrida sem estamina, o café deixa de devolver fôlego.

## Papéis

Cerca de quinze: e-mails impressos, atas, post-its e recados nos ramais, todos em texto, sem voz.
Sete carregam pistas de puzzle; os outros contam a história. Depois de lidos, ficam nas notas do
celular.

## Finais e nota

- **Final comum:** derrubar o Daniel, pegar o crachá e sair pela escada durante o incêndio.
- **Final verdadeiro:** quem leu os quatro papéis da história descobre que o pedido do deploy
  partiu do Daniel. No outro mundo, o notebook do Leo, na TI, ainda tem bateria e aceita desfazer
  o deploy, com um último puzzle. A rede já voltou no terceiro trecho. A TI fica além da escada: é
  um desvio pelo sul, com risco, antes do confronto. A cena final mostra o andar normal, de manhã.
- **Nota:** tempo, salvamentos, tiros, vezes visto, agarrões, papéis lidos e sabotagem opcional, em até cinco
  estrelas.
- Terminar uma vez libera o modo difícil: cartucho para salvar e menos munição.

## As partes

| # | Parte | Custo | Depende de |
|---|---|---|---|
| 1 | Alas e trancas: portas por item, portas de sentido único, atalhos, pé de cabra abrindo armários | baixo a médio | mapa novo |
| 2 | Puzzles: painel em close, papéis e pistas nas notas, sabotagens sorteadas | médio | 1 |
| 3 | Salvar e salas seguras: estado em arquivo, "Continuar", baú, música | médio | 1 |
| 4a | Vida do Leo e agarrão que não mata de primeira | médio | mapa novo |
| 4b | Daniel por estágios e celular que chia | baixo a médio | 4a |
| 5 | Outro mundo: segunda pele, tabela de portas por mundo, virada, Daniel em momentos marcados | médio | 1, 2 |
| 6 | Inimigo fraco e combate: modelo, golpe do pé de cabra, extintor, sinalizador | médio a alto | 5 |
| 7 | Finais, nota e modo difícil | baixo a médio | 2, 3, 5 |

**Ordem:** 4a, 4b, 1, 2, 3; jogar e ajustar; 5, 6, 7. A 4a vem primeiro porque muda o equilíbrio
de tudo.

### O que cada parte exige do que já existe

- **1:** já há chave, duas portas trancadas e a porta que se bate. Falta a tranca por item, a porta
  de sentido único e o Daniel respeitar trancas na navegação.
- **2:** o celular e a mochila já são telas com o jogo rodando; o painel segue o mesmo molde. Um
  painel só, com quatro peles: teclado, cabos, disjuntores e terminal. As notas do celular recebem
  os papéis.
- **3:** não há gravação de partida em arquivo; só as opções são gravadas. É a peça nova.
- **4b:** regras novas ao lado da cabeça do Daniel, em `rust/src/rules/`. O efeito de rádio já era
  uma pendência.
- **4a:** o agarrão que solta pede um clip novo para o Leo e muda o equilíbrio das fugas:
  os testes `escape_` e `showdown_` e os robôs precisam ser refeitos com a vida.
- **5:** texturas e luz por mundo como dados, e uma tabela de portas por mundo; sem duplicar o
  andar.
- **6:** o `monstro.glb` é hoje o corpo do Daniel, então os fracos precisam de outro modelo, com
  `parado`, `andando`, `agarrando` e `caindo`. O Leo precisa de um clip de golpe.
- **7:** contadores e a tela final; cerca de dez linhas de roteiro e uma cena curta.

## Testes

- Regras puras em `rust/src/rules/`, testadas sem janela, como hoje.
- Os robôs jogam a noite inteira nas duas fases.
- Toda sorteada de puzzle tem solução, e todas as pistas são alcançáveis antes do puzzle.
- Nenhuma tranca prende o jogador, o crachá ou um item necessário, em nenhum dos dois mundos.
- Salvar e carregar devolve o mesmo estado.

## Fora desta proposta

- Outras regiões (garagem, diretoria, telhado).
- Mais tipos de inimigo, mais armas de fogo e combinar itens.
- Candidatas anotadas, sem data: ramais como distração (ligar de um para outro e puxar o Daniel) e
  sala das câmeras.
- A versão raylib só precisa continuar compilando.

## Riscos

- Ir e voltar em 133 m de corredor pode cansar. Os atalhos e o ritmo do Daniel precisam ser
  jogados antes de fechar os números.
- O modelo e as animações dos fracos são a parte de custo mais incerto.
- O mapa novo está pronto na branch `mapa-impl`, em teste pelos robôs. Todas as partes partem
  dela; o que os robôs ainda mudarem lá (números de fuga, por exemplo) precisa ser trazido.
- A ordem fixa das alas ajuda as pistas, mas tira variedade de quem joga de novo; só os puzzles
  sorteados compensam.
- O norte não tem sabotagem própria, só busca. Depende do Daniel para não ficar sem graça.
- O Daniel trancar portas pode virar só um atraso chato: é um experimento, a confirmar jogando.
- Todos os números deste documento (distâncias, tempos, quantidades) são pontos de partida e se
  ajustam jogando.
