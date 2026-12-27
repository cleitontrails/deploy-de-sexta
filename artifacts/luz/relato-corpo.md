# O Leo deixou de ser uma lanterna ambulante

## O que era

- Uma luz pontual presa ao corpo, acesa **mesmo sem lanterna** (`BODY_GLOW`, em cima da cabeça), somada ao
  rebote (`Bounce`). Nas paredes e no piso ela fazia o ponto de reflexo que andava junto.
- O material do próprio Leo (`leo.glb`) emitia luz (0,035), então ele ficava mais claro que o entorno.
- Pisos e azulejos tinham verniz (até 0,75) e refletiam qualquer luz perto do jogador.

## O que mudou

1. **Sem lanterna nada preso ao corpo ilumina.** Saíram o rebote, o brilho do corpo, o do esconderijo e o da
   porta. O que se vê em volta vem da máscara do escuro: a cor de cada coisa, com metade da saturação,
   vezes 0,028 (`ADAPTED` e `HUE` em `facho.wesl`), sem direção nem brilho, até os mesmos 5,4 m.
2. **Com lanterna** a fonte é o celular: facho e derramado fraco saem dele. O rebote foi removido de vez.
3. **Corpo:** luz própria e brilho zerados. A tela do celular e o clarão do tiro continuam.
4. **Cenário fosco:** reflexo zero e rugosidade 1 em tudo (menos na arma, que já tinha ajuste próprio
   de força), e o mesmo no vidro e no sangue. Os pisos deixaram de espelhar.

As regras do Daniel não mudaram.

## O que ficou

- A **tela do celular levantado** (ler mensagens) ainda é uma luz curta no rosto: a regra do Daniel conta com
  ela, e apagá-la na imagem criaria o desacordo de antes.
- Os planos de esconderijo estão um pouco mais legíveis que antes. Se for demais, baixar `ADAPTED`.

## Conferido

Fotos em `corpo-antes-depois.jpg` (corredor, parede, sala de vidro e banheiro; lanterna apagada e acesa);
esconderijos fotografados depois (RH, depósito, banheiro feminino e um fora de sala). Varredura de fundo:
0 de 720. Depois de juntar a `terceira-pessoa`: testes do Bevy (58 + 407) e clippy sem avisos. As fotos
foram tiradas antes dessa junção. `rust/` não foi tocado. FPS não medido (máquina carregada).
