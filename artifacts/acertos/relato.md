# Quatro acertos pequenos

Branch `leonardoksn/acertos`, sem push. O worktree tinha nascido da `main` (jogo em Godot, sem `rust/`); avancei a
branch por fast-forward até `terceira-pessoa` cbf7f53 (0.10.0), que já tinha o mapa v4 e as trancas.

| Item | Antes | Depois |
|---|---|---|
| Café na fuga | 62% sem, 67% com (+5) | 62% sem, 75% com (+13) |
| Luz de porta trancada | (247, 123, 90), salmão | (230, 41, 16), vermelha |
| Porta de vidro no alarme | abre | abre: é intencional |
| Nomes nas telas e no aviso de fogo | "Gestão de Projetos", "Sala Grande 3" | sem o nome; "Sala 13" |

## 1. Café

**Causa:** o café só aumentava a velocidade máxima. No mapa em salas a fuga se decide em portas e esquinas; com a
mesma aceleração, quem corre mais passa reto e demora a virar. Por isso, mais velocidade ou duração não resolvia.

Fuga em 142 perseguições por semente, três sementes (426 no total):

| Aceleração | Velocidade | Duração | Escapa |
|---|---|---|---|
| sem café | | | 59,9% |
| 1x (como era) | 1,18x | 10 s | 66,7% |
| 1x | 1,18x | 20 s | 68,8% |
| **2x (escolhido)** | **1,18x** | **10 s** | **74,6%** |
| 2x | 1,18x | 20 s | 77,0% |
| 2x | 1,3x | 20 s | 80,8% |

- Novo `coffee_grip: 2.0` em `rust/src/rules/tuning.rs`, usado em `world/player.rs`. Os 10 s e o texto da mochila
  não mudam.
- Margem do teste de volta a **0,10**. Acrescentei um teto: com café, menos de 85%.
- Quem não bebe não muda: só corre 64%, bate portas 70%.
- Noites inteiras na bateria final: cauteloso 44 de 48, descuidado 9 de 48, perdido 43 de 48. No relato do v4:
  88 de 96, 9 de 48 e 44 de 48.

## 2. Luz das trancas

**Causa:** a cor tinha verde e brilhava demais; o tom da câmera leva um vermelho muito claro para o laranja.
Agora é mais escura e sem verde (`bevy/nucleo/src/vitrine.rs`). Comparação em `luzes-antes-depois.jpg`.

- Vermelha, ela sumia no batente vermelho das corta-fogo. Nelas, foi para a parede logo depois do batente.
- Os disjuntores usam o mesmo modelo e também ficaram vermelhos.
- **De fora:** a versão raylib. A cor dela fica em `rust/src/gfx/renderer.rs`, que eu não podia tocar.

## 3. Porta de vidro da recepção

**Intencional, não mexi.** A spec `docs/superpowers/specs/2026-12-27-alas-e-trancas-design.md` (linha 45) diz que
pegar a arma dispara o alarme, solta todas as trancas e abre essa porta, porque o Daniel pode cair em qualquer
lugar. O código é `release_all`, em `rust/src/world/locks.rs`.

## 4. Textos antigos

- O mapa v4 não tem nome equivalente a "Gestão de Projetos". Decisão minha: os monitores mostram só o estado
  ("atrasado", "vencido"); a TV dos marcos leva o número da sala; na TV dos sistemas, a linha virou SGL.
- As salas de vidro grandes passam a ser chamadas de Sala 11, 12 e 13, como nas plaquinhas. Vale para o aviso de
  fogo e para os nomes no celular, que usam a mesma função.
- A chave `sistema_projetos` saiu de `names.cfg`; um `nomes.cfg` antigo com ela continua sendo lido.
- **Defeito achado nas fotos:** os textos das duas TVs flutuavam no meio da Sala 2, longe das telas. Agora estão nas
  TVs das salas 1 e 3, com um teste que confere isso.

## Conferência

- `rust/`: `./test.sh --tudo` passou, 448 testes e clippy.
- `bevy/`: `cargo test --workspace` (58 + 428), clippy e `cargo build --release` passaram.
- Fotos olhadas: luzes, disjuntor, aviso "Fogo em Sala 11", monitores e a TV da Sala 3. A da Sala 1 saiu de lado e
  não dá para ler; a posição dela está coberta pelo teste.
- Com o filtro retrô, os textos de TVs e monitores quase não se leem nessas fotos. As marcadas `sem-filtro` são sem ele.
- As fotos de `antes/` são do programa que estava em `terceira-pessoa`, já com a planta de papel: por isso o Leo
  aparece nelas. A cor "antes" da tabela foi medida na base cbf7f53.
- Ninguém jogou: o café foi medido só por robôs.

## Para juntar

`terceira-pessoa` avançou para a7d9410 durante o trabalho. A junção simulada dá um conflito, em
`rust/src/world/player.rs`. Fica assim:

```rust
} * if self.player.paper.is_in_hand() { READING_PACE } else { self.player.handset.pace() }
    * if hurried { tuning.coffee_pace } else { 1.0 };
```

Os testes não rodaram com as duas branches juntas.
