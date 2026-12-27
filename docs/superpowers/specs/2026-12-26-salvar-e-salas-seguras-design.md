# Salvar a partida e salas seguras (parte 3)

Parte 3 da [expansão](2026-12-26-expansao-do-jogo-design.md), fase 1. As escolhas abaixo foram feitas
sem consulta e podem mudar.

## Salas seguras

- Depósito e despensa. **Provisório:** as duas estão destrancadas; a chave numa gaveta vem com a parte 1.
- "Estar seguro" é estar dentro das paredes (10 cm para dentro da linha). No vão da porta ainda não é.
- Daniel nunca pisa numa sala segura: o caminho dele não passa por ela, ele não abre a porta dela, não
  patrulha nem revista lá dentro, e um passo ou um empurrão que o levaria para dentro não acontece.
- Com o Leo dentro, ele não o vê, não o ouve, não o agarra e não aprende onde se escondeu.
- **Quando ele vai embora:** se estava caçando (perseguindo, procurando ou revistando), vai até a frente
  da porta, fica **4 s** e sai. Enquanto o Leo estiver dentro, a ronda só se afasta da região dele.
- No confronto vale o mesmo, e a arma não atira de dentro de uma sala segura (senão ele apanharia na
  porta sem poder responder).
- Barulho feito fora (caneca arremessada para o corredor) continua puxando o Daniel.

## Ponto de salvar e baú

- Em cada sala, um de cada. Sem letreiro: o ponto de salvar é uma impressora matricial numa mesinha, com
  o formulário contínuo caindo até o chão e uma luminária âmbar; o baú é um cofre de madeira verde-escuro
  com cintas de latão e tampa abaulada, sob uma luz fria.
- `E` na impressora salva na hora. Modo normal: à vontade. O cartucho de tinta é da parte 7.
- Depois de pegar a arma não se salva mais (confronto, incêndio e fuga), para o arquivo nunca nascer sem
  saída e não precisar guardar o fogo.
- Baú: 8 lugares, o mesmo nas duas salas. Tela em duas listas, mochila e baú: `W`/`S` escolhe, `A`/`D`
  troca de lista, `E` passa a coisa para o outro lado, `B` ou `Esc` fecha. O jogo continua rodando.
- Só as coisas que ocupam a mochila vão para o baú.

## O arquivo

- Um só, `save.cfg`, na mesma pasta do `settings.cfg` (cada versão do jogo tem a sua), gravado em um
  rascunho e renomeado, como as opções.
- Texto `chave=valor`, com `version=1` na primeira linha. Chave desconhecida é ignorada e chave ausente
  vale o padrão, então acrescentar um campo não invalida arquivos antigos. Arquivo estragado ou de versão
  mais nova não mostra "Continuar".
- Guarda: semente, tempo, missão, sabotagens (com o progresso), vida, portas, baterias pegas, coisas no
  chão, mochila, baú, disjuntores, máquinas de café, mapa visitado, posição, lanterna, café no corpo,
  e de Daniel: se chegou, quando chega, onde está e um barulho pendente.
- **Daniel ao carregar:** em ronda, com o diretor em descanso; no lugar em que estava, ou no ponto mais
  longe se estava a menos de 15 m; e sem agarrar por 5 s.

## Jogo

- O título ganha **Continuar** (primeira linha) quando há um arquivo que se lê. "Entrar" começa uma noite
  nova e só sobrescreve o arquivo quando se salvar nela.
- Ficar sem vida, **tendo salvado ou carregado nesta partida**, volta ao último salvamento. Sem isso, fica
  como era: o ponto de controle da última sabotagem, ou uma noite nova.
- Música própria dentro das salas (`Save Room`, orangefreesounds, CC BY 3.0); o ambiente baixa.

## Testes

- Salvar, escrever, ler e carregar devolve o mesmo estado.
- Um campo novo em `Office` (ou nas partes dele) faz o teste parar de compilar até ser classificado como
  salvo ou não; salvo e não restaurado, o teste falha.
- Daniel não entra nem agarra; desiste na porta e vai embora dentro do prazo.
- Os robôs continuam terminando a noite.
- Nenhum teste escreve na pasta real do usuário.
