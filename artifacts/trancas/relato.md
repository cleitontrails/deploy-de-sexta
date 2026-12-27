# Parte 1: alas e trancas

Spec: `docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md` (com a planta anotada).
Plano: `docs/superpowers/plans/2026-12-27-alas-e-trancas.md`. Planta: `planta.png`. Fotos: `fotos/`.

## As alas

| Ala | O que tem | Abre com |
|---|---|---|
| Sul | TI, jurídico, depósito, RH, baias, vestiários | começo |
| Centro | recepção, escada, elevador, servidores, auditório, salas de vidro 1 e 2 | crachá provisório |
| Norte | salas de vidro 3 a 10 e corredores de sala | rede derrubada |
| Fundo | copa, cozinha, despensa, quadro geral | rede derrubada |

Trancas: depósito (chave na gaveta do jurídico), despensa (chave numa sala de vidro sorteada), banheiro
feminino e sala de vidro 1 (a chave solta que já existia), escada (crachá do Daniel). Atalhos: a porta de
vidro da recepção e a corta-fogo do noroeste, cada uma barrada por um lado.

## Decisões (para você mudar se quiser)

- Três das cinco corta-fogo viraram fronteira ou atalho; as de z -30,5 e z -20 seguem livres.
- Trancada se reconhece por luz e aviso; atalho barrado tem uma barra atravessada.
- Crachá e chaves vão para os bolsos; o pé de cabra ocupa espaço na mochila e precisa estar na mão.
- O ponto saiu para o RH; o fim da senha está no armário emperrado; o diagrama, na estante da TI.
- Um armário opcional nos servidores, com pilhas. Forçar armário faz barulho.
- Portaria manda uma dica na primeira vez que se esbarra em cada tranca (depósito, despensa, crachá).
- O Daniel passa por crachá e fechadura eletrônica, contorna chave e barra, e tranca atrás de si as
  corta-fogo a partir do estágio 1 (2,5 s segurando `E` para abrir).
- Pegar a arma solta todas as trancas e abre a porta de vidro da recepção.
- O elevador demora 19 s para atender ao barulho do ponto.

## Robôs (48 noites)

| | antes | depois |
|---|---|---|
| cauteloso: vitórias / tempo | 39 / 502 s | 46 / 446 s |
| descuidado: vitórias / tempo | 16 / 213 s | 11 / 222 s |
| perdido (não sabe onde está nada): vitórias / tempo | 43 / 788 s | 44 / 778 s |
| fuga: foge | 56% | 54% |
| fuga: só corre | 69% | 64% |
| fuga: bate portas | 65% | 60% |
| fuga: com café | 77% | 73% |

- "Antes" é a base 41ef067. A noite não passou do limite de 40% a mais: ficou mais curta.
- Sem o Daniel trancar: cauteloso 46 / 435 s, descuidado 11, perdido 45 / 773 s. Trancar ficou ligado.
- O descuidado perdeu um terço das vitórias (16 para 11).
- A fuga agora é medida no meio da noite, com crachá e rede.

## Testes

- `rust/`: `./test.sh --tudo` passou com 446 testes. Depois dele mudou só a anotação de um aviso em
  `errands.rs`, que o clippy reprovava; `./test.sh` passou em seguida (422, clippy limpo).
- `bevy/`: `cargo test --workspace`, clippy e `cargo build --release` passam. O teste que joga a noite pelo
  teclado ainda não conhecia as trancas; agora passa pela gaveta, pé de cabra, armário e crachá.
- FPS (`medir daniel 20`, 1920x1080, sem janela): máquina ocupada, carga de 7 a 31, números ruidosos (mediana
  de 26 a 53 ms). Na rodada mais limpa: base 26,0 ms, com trancas 25,7 ms. Detalhe em `fps.txt`.

## Precisa do seu olho

- A luz "vermelha" sai alaranjada na tela.
- Os 19 s do elevador: é um ajuste de equilíbrio com um degrau logo ao lado (20 s).
- A porta de vidro da recepção abrindo sozinha no alarme.
- As fotos são de antes da última correção de luz da integração (o Leo não brilha mais).

## Falta

- `leonardoksn/mapa-fechado` (mapa novo do sul) está em wip e não entrou. Quando entrar na integração,
  é preciso rodar os testes de novo e refazer planta e fotos: as fronteiras do sul dependem das corta-fogo.
