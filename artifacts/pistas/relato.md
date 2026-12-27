# Pistas que parecem coisa de escritório

Branch `leonardoksn/pistas`, sobre `aa4b66b`.

## O que mudou

- **Celular.** Guarda só o que o Leo leu, com as palavras do objeto. Saíram "A procurar", as mensagens da
  Portaria que diziam onde estava cada chave e o desenho dos cabos já resolvido. Porta em que ele bateu vira
  objetivo sem resposta: "Achar um jeito de abrir o depósito."
- **15 objetos**, cada um com modelo, tamanho, texto de tecla e leitura de perto próprios, pintados por código.

| Puzzle | Uma parte | A outra | Quem aponta |
|---|---|---|---|
| Ponto (dia e mês) | cartão de aniversário: o dia | escala de plantão: o mês | e-mail impresso com resposta à caneta |
| Rede (cabos) | agenda do Rafael: cor e serviço | etiqueta de patrimônio: serviço e porta | crachá esquecido |
| Quadro geral | ata no quadro branco: ordem das salas | cartão dos disjuntores: sala de cada alavanca | ordem de serviço |
| Telão (opcional) | post-it: "a hora da foto da festa" | foto da confraternização | o próprio post-it |
| Chave do depósito | recibo: Dra. Helena, jurídico, segunda gaveta | - | - |

- **Do dia a dia, sem puzzle:** cardápio, aviso do RH e guardanapo. O guardanapo diz quem levou a chave da
  despensa. Brilham como os outros: quem joga julga.
- **O Leo comenta** uma frase na primeira leitura de cada objeto (só texto, sem gravação).
- **Erro tem custo** nos quatro painéis: barulho alto e o Daniel vai ao painel mesmo do outro lado do andar.
  Se ele ainda não chegou, se apressa.

## Para o agente `paineis`

- Evento novo: `Cue::Mistake { job, at }`, em `rust/src/world/office.rs`, um por erro. Hoje ninguém o desenha nem
  toca; o som de recusa que já existia subiu de 4 para 8 dB.
- **Território dele tocado, em `rust/src/gfx/panel.rs`:** saiu a leitura dos papéis (agora em `gfx/sheets.rs`) e o
  desenho dos cabos no cartão ao lado; o rodapé "Onde: no celular e na planta." virou "Errar aqui faz barulho.".
  O cartão ao lado mostra as partes lidas, sem juntar.
- `rust/src/gfx/interface.rs` (`acoes`): guarda a figura do objeto e desenha a fala e a tecla embaixo dela.

## Decisões minhas

- O painel não lista mais o que falta: diz o que pede e uma suspeita do Leo, sem lugar.
- A planta marca "?" só no primeiro objeto da sabotagem (ao abrir o painel) e nos que um objeto lido cita.
- A escala ficou nas mesas do sul, não na copa: a copa só abre no terceiro ato, e ela serve ao primeiro.
- O telão segue simples (post-it e foto), por ser opcional.
- Senha do ponto: dia de 1 a 28. Senha do telão: hora entre 18:00 e 23:59.
- Salvamentos antigos abrem, mas com os papéis por ler, porque os objetos são outros.

## Testes

- `rust/test.sh` (testes rápidos e clippy) e, em `bevy/`, `cargo test --release --workspace` e clippy: tudo passa.
- Novos: 300 sementes resolvidas só com as frases dos objetos; nenhum objeto traz a resposta inteira; o celular
  nunca junta as partes nem diz lugar antes da leitura; de objeto em objeto chega-se a todos; o erro chama o Daniel
  nos quatro painéis; toda palavra de cada objeto existe na fonte e cabe; o Leo comenta uma vez só.
- Amostra dos robôs, 12 noites cada: sem o Daniel, o que sabe e o perdido vencem 12 de 12. Com ele, o que sabe
  vence 9 e o perdido 12. **As 48 noites da suíte lenta não rodei**; ficam com a coordenação.

## Pendências

- Dois objetos têm algo de pegar por perto, e o `E` pega primeiro o mais próximo: o recibo (a planta caída) e,
  quando caem na mesma mesa, a ordem de serviço ou a ata (a chave da despensa). Basta apertar de novo.
- De longe os objetos são pequenos e a lanterna estoura a parede clara: distinguem-se pela cor e pela forma, e o
  detalhe só aparece na leitura.
- `cargo fmt --check` já acusava arquivos que não toquei; não formatei nada fora do meu trabalho.
- Ao copiar `target/` no começo o disco encheu. A cópia de `../rapidos` pode ter um `bevy_ecs` truncado; o cargo
  deve recompilar. Não mexi em nada lá.

## Fotos

Em `fotos/`: `92-papel-*` (leitura de perto dos 15), `a-objeto-*` (no andar), `c-painel-com-pista-*`,
`98-sem-pista-*`, `c-pagina-*` (celular) e `99-mapa-com-marca-andar`. Em algumas, a frase do Leo é a de entrada na
sala, porque a ferramenta o teleporta; no jogo o comentário do objeto vem em seguida.
