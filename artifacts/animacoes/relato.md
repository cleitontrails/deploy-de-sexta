# Animações do Leo: gestos, mancar, esconderijo e visão

Branch `leonardoksn/animacoes`, commits locais, sem push.

## De onde veio cada movimento

Todos os movimentos novos são **pose por código no Blender** (como o agarrão). Não havia clip de beber, de celular nem
de mancar na UAL ou nos FBX do Mixamo da máquina. Nada foi baixado. Licença: o código e as poses são do projeto; a
malha (Tripo), o esqueleto e os clips de base continuam sob os termos já descritos em `bevy/modelos/FONTES.md`.

| Animação | Clip | Duração no jogo | Trava o jogador? |
|---|---|---|---|
| Beber café | `beber` (mão esquerda, com a caneca) | 1,4 s (o `DRINK_SECONDS` de antes) | não, só o desenho |
| Celular como lanterna | `iluminar` (braço direito) | sobe 0,4 s, desce 0,3 s | não |
| Celular para ler | `ler` (braço direito e cabeça) | tirar 0,65 s, guardar 0,45 s (as regras de antes) | não |
| Ferido | `mancando_parado`, `mancando`, `mancando_correndo` | enquanto a vida está baixa | não |
| Entrar e sair de baixo da mesa | `esconder` | 1,0 s entrar, 0,8 s sair (os de antes) | como antes |
| Agachado | `agachado` e `agachado_andando` refeitos (abaixo) | `agachar` de antes | não |

O celular e a caneca são malhas feitas em `gerador/objetos.py`; só aparecem durante o gesto. Cada gesto mexe só no
braço (e na cabeça), então anda-se, corre-se e manca-se enquanto se bebe ou se lê.

## Esconderijo embaixo da mesa

Ele agora vira de frente para fora, entra de costas e se encolhe, abraçando os joelhos, antes de a cabeça chegar ao
tampo (topo da cabeça a 69 cm; o tampo está a 76 cm), e respira de leve (`escondido`, ciclo de 3 s). Nas mesas abertas o caminho passa ao lado da cadeira. Antes, o
corpo agachado só afundava 0,5 m no chão.

## Agachado (refeito)

Partiu das pernas do passo agachado de antes, com os joelhos para a frente, e os braços junto do corpo.

- **Parado**: um joelho no chão, sentado no calcanhar, tronco dobrado. Topo da cabeça a **0,75 m**, abaixo do tampo
  da mesa (0,76 m).
- **Andando**: passo abaixado. Topo da cabeça a **1,05 m**: só se esconde atrás do que é mais alto (divisória de
  1,25 m, armário); passa por cima de mesa e de balcão (0,96 m).

## Lanterna, mancar e cabeça

- O facho sai do celular na mão (nó `facho` do `leo.glb`); o alcance termina onde terminava. O corpo de quem joga não
  faz sombra.
- Mancando, a velocidade é a mesma; a passada ficou mais longa (1,75 m andando, 3,0 m correndo por ciclo).
- **A cabeça vira** para o que há por perto (`rust/src/world/interest.rs`, `bevy/src/olhar.rs`), só desenho:
  - coisas que o `E` usa (a mesma lista: o que for posto nela entra sozinho) a até **4 m**; o Daniel a até **12 m**,
    com prioridade;
  - até **80°** para cada lado, com linha de visão livre e luz; o giro desenhado vai até **70°** para o lado, 35° para
    baixo e 20° para cima, repartido em tronco (20%), pescoço (30%) e cabeça (50%), a 12 poses/s;
  - só troca de alvo se o outro estiver 0,5 m mais perto; desliga mirando, lendo, bebendo, no agarrão e escondido.
  - Fotos: `fotos/olha-nada`, `olha-esquerda`, `olha-direita`, `olha-daniel`.

## Visão do Daniel

**Como era:** a linha ia do olho dele (1,9 m) até o "olho" do jogador pela altura das regras (0,83 m agachado, 1,58 m em
pé) e até a cintura. Os móveis contavam em 3D (não só a planta), mas o corpo **desenhado** agachado tinha a cabeça a
cerca de 1,3 m: aparecia por cima da mesa e a regra não sabia.

**Como é agora:**
- A linha vai até o topo da cabeça na altura em que o corpo é desenhado: 0,75 m agachado parado, 1,05 m agachado
  andando, 1,82 m em pé, 1,76 m mirando.
- Um móvel a até 1 m do corpo, do lado do Daniel, esconde o que é mais baixo que ele. Sem isso, olhando de 1,9 m ele
  veria por cima de qualquer mesa e agachar atrás dela não serviria para nada (só esconderia a mais de 16 m). O número
  (`COVER_REACH`, em `daniel.rs`) é escolha minha e precisa do seu olho.

**Robôs** (`escape_` e `robot`, 198 fugas e 48 partidas por tipo), na `terceira-pessoa` atual, sem → com este ramo:

| Medida | Sem | Com |
|---|---|---|
| Foge (escapa) | 60% | 60% |
| Só corre | 68% | 68% |
| Bate portas | 62% | 62% |
| Corre reto | 12% | 12% |
| Fica parado | 0% | 0% |
| Anda reto | 1% | 1% |
| Com café | 77% | 77% |
| Robô cauteloso vence | 39 de 48 | 39 de 48 |
| Robô descuidado vence | 18 de 48 | 18 de 48 |

Os robôs pouco usam agachar atrás de móvel, então jogando a diferença pode ser maior do que a tabela mostra. Nenhum
outro número do Daniel foi mexido.

## O que ficou fraco e precisa do seu olho

- **Os dedos parecem garras** nas vistas de perto: é a mão do modelo.
- **Agachado encostado de frente num móvel**, as mãos entram nele: o corpo vai até 60 cm à frente e o raio de colisão
  é 28 cm.
- **A virada da cabeça é discreta** na câmera por trás quando a sala está escura.
- **Não há divisória baixa solta** no mapa: a foto "atrás da divisória" é atrás de uma ilha de mesas.
- A visão usa o ponto no centro do corpo, não a posição exata da cabeça desenhada (que fica um pouco à frente).
- Nada foi visto em movimento numa janela: tudo foi conferido por prévias do Blender e fotos sem janela.

## Arquivos para olhar

- `previas/`: cada animação em duas fileiras (quase de frente e de lado); `agachado*.jpg` em três vistas.
- `fotos/`: fotos do jogo. `-frente`, `-lado` e `-costas` usam uma câmera de conferência, temporária, fora do código entregue;
  `-camera-do-jogo` é a câmera normal; `atras-*-abaixo/acima` são agachado e em pé.

## Refazer o `leo.glb` depois de juntar ramos

De `bevy/modelos/`:

```sh
blender -b --factory-startup --python-exit-code 1 -P gerador/leo.py -- leo
# só se mudou pose de gesto (ou a `agachado`); depois rode o comando de cima outra vez:
blender -b --factory-startup --python-exit-code 1 -P gerador/gestos.py -- --dados
```

As fontes (`.py` e `.npz`) juntam-se como texto ou por escolha; o `.glb` se gera de novo.
