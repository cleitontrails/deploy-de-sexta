# Teste: as cenas da proposta C desenhadas pelo Bevy

**Recomendação: não migrar agora.** O Bevy desenha bem o jogo, mas a imagem ficou no mesmo nível da C, e não acima. Em troca, nesta máquina, cada quadro demora 11 vezes mais, a memória triplica, o executável fica quase 8 vezes maior e o desenho do jogo teria de ser refeito.

Falta uma informação que pode pesar: **nada foi medido em um PC com placa de vídeo**. O fim da página diz como fazer esse teste e o que mudaria a recomendação.

## O que ver

À esquerda, a C na raylib; à direita, o Bevy 0.20.1. São os mesmos modelos, texturas, câmeras e luzes do jogo.

| Cena | Folha comparativa |
| --- | --- |
| Área de trabalho | `folha-1-area-de-trabalho.jpg` |
| Corredor | `folha-2-corredor.jpg` |
| Daniel de perto | `folha-3-daniel-de-perto.jpg` |
| Colega de perto | `folha-4-colega-de-perto.jpg` |
| Lanterna no escuro | `folha-5-lanterna-no-escuro.jpg` |
| Extras | `folha-extra-*.jpg`: rosto do Daniel, incêndio e servidores |

- As imagens do Bevy em separado terminam em `-bevy.png`. As da C para os três extras estão em `raylib/`; as outras, em `artifacts/rust/ps2/`.
- `video-bevy.mp4` tem o mesmo roteiro de 12 segundos da C, e `video-comparativo.mp4` mostra os dois juntos. Foram gravados quadro a quadro: mostram o movimento, e não a velocidade nesta máquina.

## Comparação visual

| | Quem ficou melhor |
| --- | --- |
| Relevo e brilho do piso e do forro | **Bevy**: as tábuas têm fresta e reflexo da luminária |
| Sombras | **Bevy**: há sombra dos dedos no braço, das cadeiras e dos objetos na mesa |
| Rosto do Daniel de muito perto | **Bevy** mostra mais; a C deixa quase todo na sombra, o que pode ser mais assustador |
| Facho da lanterna | **C**: círculo bem definido e poeira iluminada; no Bevy ele se espalha |
| Reflexo no piso | **C**: o Daniel e as luzes aparecem refletidos; no Bevy só há brilho |
| Incêndio | **C**: tem fumaça e brasas, que não foram portadas para o Bevy |
| Névoa no ambiente | **C**: preenche a sala; no Bevy só aparece bem embaixo das luminárias |
| Pele e roupa sob a lanterna | **C**: no Bevy o claro estoura um pouco |

Parte dessas diferenças é ajuste, e não motor. A C recebeu mais tempo de ajuste que este teste, e quase tudo o que o Bevy fez melhor também pode ser melhorado na C.

## Medições

Mesma máquina da C: 2 núcleos, **sem placa de vídeo**, imagem de 960x720. Os dois foram medidos alternados, duas vezes, sem outro programa pesado aberto. Cena do Daniel, limite de 30 quadros.

| | C (raylib) | Bevy |
| --- | --- | --- |
| Tempo por quadro, mediana | 143 e 149 ms | 1.602 e 1.639 ms |
| Quadros por segundo | 6 a 7 | 0,6 |
| CPU (100% = um núcleo) | 173% e 175% | 175% e 177% |
| Memória em uso | 331 MB | 1.050 MB |
| Memória no pico | 582 MB | 1.052 MB |
| Tempo para abrir, mediana de três | 7,5 s | 8,5 s |
| Executável | 7,45 MB | 56,8 MB |
| Pacotes de terceiros (Rust) | nenhum, só a raylib | cerca de 360 |
| Compilação do zero | não medida | 15 min |
| Compilação depois de mudar uma linha | não medida | cerca de 45 s |

- A abertura foi medida com outro trabalho rodando na máquina: vale a comparação, não o número. No relatório da C, com a máquina livre, ela abre em 5,6 s.
- O Bevy desenha pelo Vulkan e a C pelo OpenGL, os dois por software. Com placa de vídeo, a proporção pode ser bem diferente.
- O executável do Bevy não tem menu nem textos na tela, e só foi reduzido com `strip`.
- Memória estável: 1.022 MB depois de um minuto gravando o vídeo.

### Quanto custa cada efeito

Tempo de CPU por quadro com o Daniel de perto. É a soma dos núcleos, por isso não se compara com a tabela de cima.

| Desligando | CPU por quadro |
| --- | --- |
| Nada | 4,6 s |
| Névoa volumétrica | 2,2 s |
| Sombras | 3,1 s |
| Cantos escurecidos (SSAO) | 3,4 s |
| Sombras de contato | 3,5 s |
| Reflexo na tela (SSR) | 3,6 s |
| Névoa, SSAO, SSR e sombras de contato | 1,3 s |
| Todos os efeitos | 0,7 s |

Mesmo sem efeito nenhum, o Bevy não serve de opção leve para PC sem placa de vídeo. O visual atual do jogo, que hoje cumpre esse papel, leva 13 ms por quadro. Migrar significaria perder essa opção ou manter dois desenhos.

## O que foi usado do Bevy

Materiais físicos (PBR), sombras da lanterna e das quatro luminárias mais próximas, sombras de contato, névoa volumétrica, bloom, SSAO, reflexo na tela, antialias temporal (TAA), ajuste de cor, vinheta e aberração cromática.

O jogo não foi copiado nem alterado: `bevy/` compila o código de `rust/src` e troca só a parte que chama a raylib. As regras, o mapa e os modelos são exatamente os mesmos.

## Dificuldades reais com a API

1. **A névoa ignora um ajuste da luz.** O shader dela (`volumetric_fog.wesl`) tem o número 0,1 fixo onde deveria ler `shadow_map_near_z`. Mudar esse valor cria um corte reto na névoa ou apaga os fachos.
2. **A névoa não tem força por luz e ignora a máscara da lanterna.** Foi preciso criar luzes extras só para ela.
3. **O material padrão não aceita brilho por vértice nem lista de texturas.** Os modelos do jogo usam os dois, então cada um teve de ser cortado em vários.
4. **Sem mipmaps automáticos** para textura criada por código. Foram feitos à mão.
5. **Não dá para limitar uma luz a certos objetos.** O jogo faz isso para a luz não atravessar paredes. No Bevy, só as luzes com sombra respeitam a parede.
6. **O reflexo só enxerga o que está na tela** e obriga a usar o modo de desenho "deferred". A C desenha a sala de novo e reflete tudo.
7. **Não há partículas nem granulado de filme** prontos.
8. **A API muda a cada versão.** Os shaders passaram de WGSL para WESL e tipos trocaram de módulo. Cada atualização pede trabalho.

Biblioteca de sistema: em janela, o Bevy precisou da `libxkbcommon-x11`, que faltava aqui. Foi baixada e extraída em uma pasta temporária, sem sudo. Fotos, vídeo e medições não precisam dela.

## Documentação consultada

- **Context7:** as ferramentas dele não apareceram nesta sessão, então usei o endereço público do serviço, com a versão v0.20.1 do Bevy. O que está indexado é quase só apresentação e guias de migração.
- **Fonte principal:** o código e os exemplos que vêm nos pacotes da versão 0.20.1. Foi neles que achei a causa do item 1.

## Esforço para o jogo inteiro

| Parte | Linhas hoje | O que aconteceria |
| --- | --- | --- |
| Regras, mapa, modelos e sessão | 17 mil | fica igual |
| Testes | 7,5 mil | ficam quase todos |
| Desenho e efeitos (`gfx`, `sample`) | 6,7 mil | os geradores de textura ficam; o resto é refeito |
| Menus, celular, mochila e mapa | 1 mil, incluídas acima | refazer |
| Janela, teclado e mouse | 0,5 mil | refazer |
| Som | 0,7 mil | adaptar ou refazer |
| Ferramentas de foto e medição | 0,8 mil | adaptar |

Este teste tem 1,7 mil linhas e cobre só o desenho da sala. Estimo o porte completo em **4 a 6 vezes este teste**, mais a conferência de todas as salas, do confronto e do final. É uma estimativa pelo tamanho do código, não uma medição.

Os maiores riscos são os menus e textos, a versão para Windows (não testada aqui) e o PC sem placa de vídeo.

## Por que não agora

- A C já foi escolhida e está sendo aplicada. O ganho visual do Bevy não paga refazer esse trabalho.
- O que faltava na imagem continua faltando: móveis com mais polígonos e textos em resolução melhor. Trocar de motor não resolve isso.
- O que o Bevy fez de melhor serve de guia para a C: brilho das tábuas, sombra em mais luminárias e sombras de contato.

**Mudaria a recomendação** se o Bevy rodasse folgado nos PCs dos jogadores **e** o jogo fosse crescer bastante, com mapas maiores ou muitas luzes. Aí os recursos prontos economizariam trabalho.

## Como testar em um PC com placa de vídeo

Na pasta `bevy/`, com o Rust 1.101 instalado:

```sh
cargo build --release
target/release/sala-bevy janela
```

O título da janela mostra os quadros por segundo. O modo foi conferido aqui em uma tela virtual, por software. Os outros comandos estão em `bevy/README.md`.
