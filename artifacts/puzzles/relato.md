# Parte 2: puzzles nas sabotagens

Branch `leonardoksn/puzzles`, já com a `terceira-pessoa` (ba5dae9) mesclada. Commits locais, sem push.

## O que foi feito

- As sabotagens deixaram de ser "segurar E": um painel em close, sem mouse, com o jogo correndo.
  - Ponto e e-mail: terminal com senha de 4 dígitos.
  - Rede: ligar 4 cabos conforme um diagrama.
  - Quadro geral: subir 6 disjuntores na ordem.
  - Telão (opcional): teclado com a senha de um post-it.
- Sete papéis com as pistas; lidos, ficam no celular, na página **Pistas**.
- Soluções sorteadas a cada partida. Errar faz barulho; Esc mantém o que foi feito.
- O salvamento (parte 3) guarda os papéis lidos e o estado dos painéis.

## Verificação (árvore mesclada)

- `rust/`: 392 testes, com os lentos, todos passam; clippy limpo.
- `bevy/`: 50 + 374 testes passam (22 lentos ignorados); clippy limpo; `build --release` ok.
- Nenhum limite de teste foi afrouxado.
- Fotos em `artifacts/puzzles/`, tiradas sem abrir janela. O jogo não foi lançado na sua tela.

## Números dos robôs (48 noites)

Antes = `terceira-pessoa` 2991d14 sem os puzzles; depois = com eles.

| Robô | Venceu antes | Venceu depois | Tempo para vencer antes (mediana, faixa) | Depois |
|---|---|---|---|---|
| Cauteloso (limite do teste: 16) | 39 | 36 | 331 s (286–480) | 537 s (416–692) |
| Descuidado | 18 | 11 | 149 s (142–219) | 224 s (183–268) |

Os números foram medidos sobre 2991d14; os commits que entraram depois só tiram cartazes e um
letreiro do cenário.

A noite fica cerca de 60% mais longa. O robô leva 3 s em cada papel; uma pessoa lendo e procurando
deve levar mais que isso.

## Decisões que tomei (para você mudar se quiser)

- Painel no molde da mochila: WASD/setas, E, Esc; não se anda com ele aberto; Tab e B saem abrindo o
  celular ou a mochila; o agarrão e o incêndio fecham.
- Terminal: errar mantém os dígitos. Cabos: conferem com os 4 ligados e soltam todos se errado.
  Disjuntores: a alavanca errada derruba todas. Teclado: confere no quarto dígito e apaga.
- Errar faz o mesmo barulho de uma sabotagem.
- A senha do ponto está em dois papéis e a ordem dos disjuntores em três.
- O painel diz onde procurar o papel que falta, por desenho ou cor, sem nome de setor.
- O papel de pista tem tarja vermelha e brilha um pouco.
- Apaguei `rules/jobs.rs` (os três botões antigos do telão).

## Provisório, à espera das outras partes

- Todos os papéis estão em lugares abertos (parte 1). O fim da senha do ponto vai para o armário do
  pé de cabra, e o diagrama para a estante.
- O sorteio das salas de vidro deixa de fora a que pede chave.
- `Office::puzzle_noise` guarda onde foi o último erro, para o Daniel usar depois; hoje o efeito é o
  barulho comum.
- Um save feito antes desta parte abre com os painéis zerados.

## O que precisa do seu olho

1. **Duração da noite.** Se ficou longa demais, os cortes mais fáceis são juntar os três pedaços da
   ordem em menos papéis ou aproximar as salas sorteadas.
2. **Papéis no escuro.** De longe são um ponto claro sob a lanterna, e a tarja mal se vê. Em
   `91-lugar-order1.png` e nas mesas com papel de enfeite, veja se dá para achar.
3. **Rodapé do terminal.** A linha das teclas quase encosta nas bordas do painel.
4. **Ritmo dos painéis** com o teclado de verdade: trocar os dígitos com cima/baixo, sem repetição
   ao segurar.
