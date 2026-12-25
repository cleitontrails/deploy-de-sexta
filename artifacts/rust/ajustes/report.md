# Ajustes da versão 0.8.1

Os sete pedidos estão no jogo, no Alto e no Leve. Passaram os 338 testes e o clippy. O teste do pacote (`test_package.sh`) **não foi rodado**: ele precisa do xvfb, que não está instalado nesta máquina.

| Imagem | O que mostra |
| --- | --- |
| `porta-de-vidro.jpg` | o Daniel atrás da porta da Recepção, fechada e aberta |
| `arma-e-municao.jpg` | caixa de munição, começo do confronto, arma vazia e o Daniel caído |
| `saida.jpg` | a saída, sem o nome do sistema em cima do leitor |
| `leve.jpg` | porta, caixa e confronto no Leve |

## O que mudou

1. **Portas de vidro.** As dez portas que ficam em paredes de vidro agora são de vidro, com moldura de metal. **Decisão: o Daniel enxerga através delas, como já vale para a parede, e você também o vê.** Fechadas, elas ainda param corpos e tiros e abafam o som. Bater a porta continua segurando o Daniel, mas não esconde você.
2. **Saída.** O nome "Kontrata" saiu de cima do leitor e dos avisos de porta. Continua no totem e nos monitores, onde é o sistema do contrato do Ben Hur.
3. **Munição.** Não há mais "grampos" em textos, avisos ou tela. A arma é uma pistola escura, a recarga é uma caixa de papelão com cartuchos, e o som do tiro foi refeito. O grampeador de arremessar continua, porque é outro objeto.
4. **Vida do Daniel.** Saíram a barra com o nome dele, a contagem de acertos e o "x de y no alvo" da vitória. Ficam as reações: sangue, falas, mais velocidade e a queda de joelhos.
5. **Brilho.** A caixa não emite luz nem ilumina o chão. Com a arma vazia, a tela diz a que distância está a mais próxima.
6. **Avisos** e 7. **falas:** listas abaixo.

O comportamento do Daniel perto dos colegas não mudou.

## Quanto diminuiu

As mesmas quatro partidas, jogadas por robôs, antes (0.8.0) e agora:

| Partida | Duração | Falas com legenda | Avisos |
| --- | --- | --- | --- |
| 1 | 299 s | 42 → 32 | 26 → 6 |
| 2 | 171 s | 33 → 28 | 7 → 2 |
| 3 | 194 s | 29 → 25 | 8 → 2 |
| 4 | 273 s | 45 → 33 | 25 → 6 |

Os robôs correm de um objetivo ao outro. Numa partida mais lenta a diferença deve ser maior, porque as falas não se repetem mais.

## Avisos

Os que ficaram duram 2,5 s (eram 3,5), são mais apagados e somem aos poucos. O objetivo aparece por 4 s (eram 6), sem a palavra "Objetivo".

**Ficaram:**

- "Escuro demais. Lanterna: F."
- "Anexe a nota no monitor de Gabriel."
- o que falta para soltar o colega, no fim da conversa ou ao falar com ele de novo
- "Trancada: contrato vencido."
- "Só com crachá. O seu está com Daniel." e "Um crachá por pessoa."
- "A caixa vermelha do corredor principal abriu."
- "Daniel ainda não chegou." e "Agora não adianta.", ao usar o celular
- "Ben Hur travou a porta."
- "Clique atira." e "Saia para atirar."
- "Fogo em (lugar). Dê a volta.", só quando o caminho está fechado, e "Saia do fogo!"
- a troca automática de gráficos, mais curta
- fora dos avisos: a contagem do incêndio, a munição, o texto da tecla E, a mensagem da Portaria e a convocação

**Saíram:**

- distância em que o Daniel vê você, e segundos de setor sem luz, que ficavam na tela
- lanterna acesa, pilha no fim, lugar claro demais, lanterna forte acesa e apagada
- disjuntor desligado, religado e quente; "A luz voltou"
- mochila cheia, item largado, para que servem fusível e chave, café, "isso não se arremessa"
- extintor vazio, trecho apagado e caminho aberto
- acerto de arremesso no Daniel; os quatro avisos de porta batida; mesa aberta
- porta que precisa de chave, destrancada ou ainda segurada pelo Ben Hur; crachá aceito
- senha aceita
- Brian seguindo você; ajuda de cada colega (a mensagem dele no celular já conta); Michel chamando o Daniel
- falta de munição, recarga, Daniel de joelhos e Daniel caído
- "FOGO!", a mensagem de incêndio da Portaria e a de que o Daniel marcou a saída (o objetivo já diz)

## Falas

`docs/roteiro.json` não foi alterado e nenhuma fala foi reescrita. O jogo escolhe quais usar em `MEETINGS` e `SPOKEN` (`src/world/script.rs`): para trazer uma de volta, basta pôr o número dela ali.

- Cada fala sai no máximo uma vez por partida.
- Os primeiros encontros têm 4 ou 5 falas (eram de 6 a 8). O pedaço da senha, a piada do sorteio e todo o final continuam.
- Os colegas presos não chamam mais sozinhos, e ninguém cumprimenta quem passa.
- O Brian comenta no máximo a cada 150 s.
- Quando acabam as falas do Daniel, ele só murmura, sem legenda. A voz ainda diz de onde ele vem.

O roteiro tem 148 textos, contando mensagens, objetivos e finais. Destes, 62 deixaram de ser usados:

**Leo**

- Começo da partida (ficaram 2 de 4): “Eu precisava de um aumento. Ou de um emprego que não tente me matar.” / “Todo mundo foi embora. Menos o meu juízo, que saiu primeiro.”
- Explorando (ficaram 2 de 5): “Quem apagou a luz? Ah, claro. Corte de custos.” / “Se eu sobreviver, vou pedir home office.” / “A impressora ainda tá travada. Algumas coisas são eternas.”
- Sem luz ou sem pilha (ficaram 2 de 3): “Não dá pra ver nada. Cadê a lanterna?”
- Vendo o Daniel (com medo) (ficaram 2 de 5): “Ele t-tá vindo. Por que ele tá vindo?” / “D-Daniel? Eu... eu já ia mandar o relatório...” / “C-calma, chefe. A gente c-conversa segunda!”
- Escondido (ficaram 1 de 3): “S-se ele abrir essa porta, eu me demito aqui mesmo.” / “Não espirra. Não espirra. Não espirra.”
- Depois de escapar (ficaram 1 de 2): “Essa foi por pouco. Muito pouco.”
- No PC, rollback (ficaram 2 de 4): “Meu PC. Nunca fiquei tão feliz em te ver.” / “Voltando a versão. Vai, vai, vai...”
- Itens (ficaram 0 de 5): “Extintor. Primeira vez que leio a etiqueta.” / “Fusível. Quem guarda fusível aqui? Ainda bem que guarda.” / “Café requentado. Arma química, mas acorda.” / “Chave achada. Segurança da informação nota dez.” / “Mochila cheia. Vou ter que escolher, igual sprint.”
- Arma, crachá e fuga (ficaram 4 de 6): “Grampeador de guerra. O RH não vai gostar disso.” / “Me dá esse crachá. Você não vai precisar.”

**Brian**

- Primeiro encontro (ficaram 3 de 5): “Leo? Achei que você já tinha ido embora. Esperto você não é, né?” / “De IA? Não? Então por que chamam de agente?”
- Te seguindo (ficaram 2 de 5): “Devagar, Leo, eu não enxergo nem minha mão.” / “Você sabe pra onde tá indo, né? Fala que sabe.” / “Isso dá adicional noturno? Só perguntando.”
- Mandado esperar (ficaram 1 de 3): “Vai lá. Eu fico. Fingindo ser uma cadeira.” / “Se demorar, eu abro um chamado.”
- Perigo (ficaram 2 de 3): “Fica quieto. Muito quieto.”
- Indo embora (ficaram 1 de 2): “Se você não sair, posso ficar com seu teclado?”
- Resposta do Leo (ficaram 1 de 2): “Sem. É agente no nome e boleto no resto.”

**Gabriel**

- Primeiro encontro (ficaram 3 de 5): “Calma, gente. Na minha máquina funciona.” / “Ninguém espera cair. Por isso existe a segunda.”
- Enquanto espera ser solto (ficaram 1 de 3): “Tô de boa. Só trancado.” / “Sem pressa. Quer dizer, um pouco de pressa.”
- Solto (ficaram 1 de 3): “Valeu. Ia sair de um jeito ou de outro. Mais de outro.” / “Depois me conta se o rollback funcionou. Na segunda.”

**Michel**

- Primeiro encontro (ficaram 3 de 5): “Sabe por que o monstro não pega dev? Porque dev nunca tá no ambiente.” / “É pavê ou é pra commitar?”
- Enquanto espera ser solto (ficaram 1 de 3): “Leo, rápido, que minha coluna não é escalável.” / “Já ouviu a do ponteiro nulo? Não? Nem ele.”
- Solto (ficaram 1 de 3): “Obrigado! Te devo um café. Requentado, mas te devo.” / “Vou sair pela escada. Elevador tá com bug.”
- Resposta do Leo (ficaram 2 de 3): “Agora NÃO, Michel.”

**Ben Hur**

- Primeiro encontro (ficaram 2 de 5): “Caiu mais algum sistema, ou foi só o SGL?” / “Por enquanto? Que baita azar, tchê!” / “Capaz que eu vou ficar aqui sozinho!”
- Enquanto espera ser solto (ficaram 1 de 3): “Bah, tô mais preso que porteira velha.” / “Ligeiro, guri, que o bicho tá rondando!”
- Solto (ficaram 1 de 3): “Mas bah, tu é dos bons! Tô te devendo um churrasco.” / “Segunda eu trago o mate. Se tiver segunda.”
- Resposta do Leo (ficaram 2 de 3): “Só o SGL. Por enquanto.”

**Daniel**

- Rondando (ficaram 4 de 6): “Sistematicamente falando, sexta ainda é dia útil.” / “Um agente sem IA já teria entregado isso.”
- Perseguindo (ficaram 3 de 4): “Esse rollback não está no planejamento!”
- Procurando você (ficaram 2 de 3): “Status: ausente... por enquanto.”
- Batendo na porta (ficaram 1 de 2): “Abre. Sistematicamente falando, abre.”

**Celular**

- Diretoria (ficaram 1 de 3): “Pode ser com IA, sem IA, o importante é ter agente.” / “Favor confirmar presença na reunião sobre a reunião.”
- Grupo do time (ficaram 3 de 4): “alguém mais tá ouvindo barulho no corredor?”
- Alertas do SGL (ficaram 1 de 3): “Erro 500. De novo. E de novo.” / “Rollback concluído. SGL operacional.”


## O que falta ver

- **Som do tiro:** foi gerado e só passou pelos testes; ninguém ouviu. Vale conferir.
- **Imagens:** foram feitas com o jogo de verdade numa tela virtual (gamescope), sem abrir janela na área de trabalho. Ninguém jogou esta versão à mão.
- **Dificuldade:** o vidro deixa o Daniel ver mais longe perto dessas salas. Os testes de fuga continuam passando, mas a sensação só se confirma jogando.
