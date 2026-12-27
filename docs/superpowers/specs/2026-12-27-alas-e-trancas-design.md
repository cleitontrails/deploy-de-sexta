# Alas e trancas (parte 1)

Parte 1 da [expansão](2026-12-26-expansao-do-jogo-design.md), fase 1. O documento-mãe foi escrito para o
mapa anterior; aqui as alas estão redesenhadas sobre o mapa fechado. As escolhas abaixo foram feitas sem
consulta e podem mudar.

## As alas no mapa de hoje

| Ala | O que tem | Fronteira |
|---|---|---|
| Sul (z > -68) | TI, jurídico, depósito, RH, baias, vestiários, banheiros do sul | começo |
| Centro (-68 a -104) | recepção, escada, elevador, servidores, auditório, salas de vidro 1 e 2 | crachá |
| Norte (salas de vidro 3 a 10 e os três corredores de sala, a oeste, de z -97 a -133) | os pedaços da ordem dos disjuntores | rede |
| Fundo (além de -104) | copa, cozinha, despensa, quadro geral | rede |

Das cinco portas corta-fogo, três viraram fronteira ou atalho (z -68, z -104 e a do noroeste). As de
z -30,5 e do corredor oeste sul (z -20) continuam livres: ali só dividiriam a ala do começo.

![Planta com as alas e as trancas](2026-12-27-alas-e-trancas-planta.png)

Na planta, sobre as portas: amarelo é crachá, roxo é fechadura eletrônica, vermelho é chave e laranja é
porta barrada. Os quadrados azuis são a gaveta e os armários.

Nenhuma parede nem mobília de lugar mudou. Entraram três móveis com tranca (um gaveteiro já existente no
jurídico passa a abrir; um armário emperrado no RH e outro nos servidores), chaves, o pé de cabra e as
luzes das portas.

## As trancas

| Porta | Tranca | Abre com |
|---|---|---|
| corta-fogo do corredor principal, z -68 | crachá | crachá provisório |
| recepção (vidro) | barrada | só por dentro da recepção (atalho para o sul) |
| corta-fogo do corredor principal, z -104 | eletrônica | a rede derrubada |
| salas de vidro 3 a 10 e corredores de sala 1 a 3 | eletrônica | a rede derrubada |
| corta-fogo do noroeste, z -115 | barrada | só pelo lado norte (atalho de volta) |
| depósito | chave | chave da gaveta do jurídico |
| despensa | chave | chave numa sala de vidro sorteada |
| banheiro feminino e sala de vidro 1 | chave | a chave solta que já existia |
| escada | crachá do Daniel | como antes |

- Destrancada, a porta fica destrancada. Por dentro, porta de chave abre sem ela.
- Atalho barrado: uma barra atravessada na folha diz qual lado abre.
- Toda porta com tranca tem uma luz dos dois lados: vermelha trancada, verde destrancada. Nenhuma placa.
- Pegar a arma solta todas as trancas (o alarme de incêndio), e a porta de vidro da recepção abre: o Daniel pode cair em qualquer lugar.

## Bolsos

Crachá provisório e chaves vão para os bolsos, fora dos quatro espaços. Aparecem na linha "Nos bolsos" da
mochila. O pé de cabra é coisa de mochila e tem que estar na mão.

## O crachá provisório

A primeira mensagem avisa que o crachá do Leo está bloqueado. Apagar o ponto (agora no RH, como o
documento-mãe pede; o e-mail continua sendo o mesmo terminal) faz o relógio de ponto imprimir um crachá
provisório, que se pega com `E`.

## Gavetas, armários e pé de cabra

- Gaveteiro do jurídico: `E` abre; a chave do depósito está dentro.
- Armário do RH: emperrado; com o pé de cabra na mão, `E` força. Dentro, o fim da senha do ponto.
- Armário dos servidores: emperrado, opcional, com pilhas.
- Forçar faz barulho e o Daniel ouve.
- O pé de cabra fica no depósito. Golpear e empurrar o Daniel são da parte 6.

## Pistas nos lugares definitivos

| Pista | Antes | Agora |
|---|---|---|
| começo da senha do ponto | divisória em frente ao começo | igual |
| fim da senha do ponto | parede da sala das pastas | armário emperrado do RH |
| diagrama da rede | mesa da TI | estante da TI |
| post-it | auditório | igual |
| ordem dos disjuntores | 3 de 12 salas | 3 das 11 salas da ala norte |

## Daniel

- O crachá mestre dele passa pelas portas de crachá e eletrônicas.
- Porta de chave trancada e porta barrada ele não passa: dá a volta, e não patrulha o que está atrás.
- Do estágio 1 em diante ele tranca atrás de si as portas corta-fogo, quando o Leo já tem o crachá
  provisório e ele não está perseguindo. O Leo segura `E` por 2,5 s para destrancar, de qualquer lado.
  Uma constante (`HE_LOCKS_DOORS`) desliga; a medição dos robôs decide.

## Regras

- Nenhuma ordem de ações prende o jogador, o crachá ou um item necessário. Um teste varre todas.
- Nada se usa através de parede; o que se pega alcança 1,4 m em terceira pessoa.
- Salvar guarda bolsos, gavetas, armários, trancas e o que o Daniel trancou. Arquivo antigo carrega com as
  trancas novas abertas.
- O ponto, a rede e a energia passam a ser na prática obrigatórios; o telão continua opcional. A regra de
  três sabotagens não muda.

## Medições (48 noites por robô)

| | antes (41ef067) | com as trancas | sem o Daniel trancar |
|---|---|---|---|
| cauteloso: vitórias | 39 | 46 | 46 |
| cauteloso: tempo médio da vitória | 502 s | 446 s | 435 s |
| descuidado: vitórias | 16 | 11 | 11 |
| perdido: vitórias | 43 | 44 | 45 |
| perdido: tempo médio da vitória | 788 s | 778 s | 773 s |

- O robô que "sabe" sabe onde tudo está: quem joga pela primeira vez vai demorar mais.
- O Daniel trancar portas custa 11 s por noite ao cauteloso e não muda as vitórias. `HE_LOCKS_DOORS` ficou
  ligada.
- O elevador demora 19 s para atender ao barulho do ponto. Sem isso o Daniel chegava aos servidores na
  hora e o descuidado vencia 0 de 48; há um degrau entre 19 e 20 s.
- Fuga, medida no meio da noite (com crachá e rede): foge 54% (antes 56%), só corre 64% (69%), bate portas
  60% (65%), com café 73% (77%). Com todas as portas trancadas cairia para cerca de 44%, 52% e 50%.
