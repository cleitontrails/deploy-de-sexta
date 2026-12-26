# Migração para o Bevy

**A partida inteira roda no Bevy, do título ao final, com as regras da 0.9.0.** Falta alguém jogar uma noite completa com teclado e mouse e julgar a imagem: até aqui, quem jogou foram os testes. A versão raylib continua sendo a oficial.

- Executável: `~/Games/deploy-de-sexta-bevy/deploy-de-sexta-bevy`
- Como compilar, tirar fotos e trocar personagens: [`bevy/README.md`](../../bevy/README.md)
- Arquitetura e critérios: [`bevy/PLANO.md`](../../bevy/PLANO.md)

## O que já é igual

As regras, o andar, as falas, a mistura do som e as telas são os mesmos arquivos de `rust/src`, compilados sem cópia. Nenhum arquivo de `rust/` foi mudado para isso.

| Parte | Situação | Conferido por |
| --- | --- | --- |
| Andar, colisão, portas, portas de vidro | igual | testes de `rust/src` e fotos |
| Daniel: ronda, perseguição, captura, reunião | igual | testes e fotos |
| Colegas: resgate, fuga, reações ao Daniel | igual | testes e fotos |
| Missão, itens, letreiros, terminal, disjuntores | igual | testes e fotos |
| Mochila, celular, mapa, notas, senha | igual | testes e fotos |
| Título, pausa, opções, captura, fim | igual | testes com teclado e mouse simulados |
| Confronto, munição, incêndio, extintor, final | igual | testes e fotos |
| Som e falas | mesma mistura; a saída abriu no PipeWire | ninguém ouviu ainda |
| Tela inteira | sem faixas em 4:3, 16:10, 16:9, 21:9 e em pé | fotos |

Passam 382 testes: 358 de regras e telas e 24 do lado do Bevy. Um deles joga a noite inteira por mensagens de teclado e mouse.

## O que há a mais no Bevy

- Sombra em até 9 lâmpadas ao mesmo tempo, além da lanterna.
- Fachos de luz no ar, reflexos no piso e sombra de contato.
- Bolas de papel, latas e caixinhas com física (`avian3d`). Não mudam nenhuma regra: Daniel não as ouve.
- Personagens com esqueleto por arquivo `.glb`. Os rascunhos de `monstro.glb` do worktree `personagens` abriram e se animaram sem mudar o código.

## O que falta

1. **Jogar de verdade.** Sensação do mouse, volume e clareza no escuro só se julgam jogando.
2. **Modelos finais.** Não foram instalados, porque o outro worker ainda não os entregou. O `monstro.glb` testado tem só `parado`, `andando`, `correndo` e `agarrando`. Sem as outras, ele não se ajoelha nem se abaixa: fica em pé, parado.
3. **Manchas de tiro no modelo com esqueleto.** Só o corpo feito por código as mostra.
4. **Segundo andar e segundo inimigo.** O desenho aceita vários; as regras ainda têm um de cada, e o corpo feito por código também é um só.
5. **Windows e placas fracas.** Nada foi testado fora deste PC. A versão oficial roda sem placa de vídeo; esta pede Vulkan.
6. **Tamanho.** O executável tem 89 MB; o oficial, 7 MB.

## Diferenças de imagem

À esquerda, raylib; à direita, Bevy. O tamanho das fotos da raylib é o que a janela dela teve.

![Título, recepção, porta de vidro, perseguição e reunião](migracao/folha-1.jpg)
![Munição, confronto, incêndio, final e mapa](migracao/folha-2.jpg)

- A borda da lanterna é mais suave no Bevy, e o facho dela aparece menos no ar.
- O piso reflete menos que na raylib.
- O fogo é mais claro no meio.

## Medições

Ryzen 7 5700X (8 núcleos, 16 linhas), RX 6700 XT, tela inteira em 1920x1080, sem limite de quadros, 4 s por cena, em duas rodadas que deram quase o mesmo. Havia outros workers compilando, então com o PC livre deve ser igual ou melhor.

| Gráficos | Perseguição: mediana | 99% | Incêndio: mediana | 99% |
| --- | --- | --- | --- | --- |
| Leve | 3,5 ms | 9 ms | 6,3 ms | 10 ms |
| Alto, baixa | 6,4 ms | 12 ms | 9,0 ms | 14 ms |
| **Alto, média (padrão)** | **12,8 ms** | 18 ms | **18,0 ms** | 28 ms |
| Alto, alta | 15,0 ms | 22 ms | 20,4 ms | 33 ms |

- Para 60 quadros por segundo, cada um pode levar 16,7 ms. A média passa disso no incêndio, com uns 55 por segundo; a baixa fica abaixo.
- No Automático, o jogo baixa a qualidade sozinho quando a máquina não acompanha.
- O pior quadro de cada medição levou de 200 a 235 ms. A causa não foi investigada.
- A raylib marcou 5,5 ms nas duas cenas, que é o limite do monitor de 180 Hz: ela pode ser mais rápida que isso.
- O processo ocupa cerca de 1 GB de memória.

## Decisão que cabe ao usuário

O padrão ficou em **média**, a 60 quadros, porque a prioridade é imagem. Se o incêndio parecer travado, a **baixa** resolve e perde os reflexos e as sombras suaves.
