# Sem lanterna, preto

Sobre `terceira-pessoa` (861839b) mesclada. Sem push. O jogo não foi aberto na tela: só fotos sem janela.

Antes e depois, lanterna apagada e acesa, nos dois lugares dos prints (MESAS DO CENTRO e corredor principal): `preto-antes-depois.jpg`. O "antes" é a 25bdea0.

## Causa

1. A névoa do Bevy se conta da **lente**, que anda atrás do Leo e acima. Com ela apagada, via-se até cerca de 5,4 m além do Leo **contados da câmera**: forro, janelas e móveis em volta da lente ficavam limpos.
2. O quadrado que escurece fora do cone (`facho.rs`) só existia com a lanterna **acesa**.
3. O vidro é desenhado depois desse quadrado, e aparecia a qualquer distância.

A faixa azulada era a noite nas janelas, que tem brilho próprio.

## Correção

- O quadrado vale sempre e conta a distância a partir dos **olhos do Leo**: começa a escurecer a 1,2 m e fecha a 5,4 m. Com a lanterna, o cone continua até 13 m; fora dele é a mesma coisa que com ela apagada.
- O vidro ganhou um material próprio (`shaders/vidro.wesl`) que some pela mesma conta.
- Nada mudou nas regras do Daniel, na câmera nem no mapa.

Brilho médio da foto (0 a 255), depois: mesas 14,9 apagada e 16,0 acesa; corredor 19,0 e 20,1. Antes: 16,0 / 17,2 e 21,7 / 22,9.

## O que tem luz própria

Além dos 5,4 m, o ponto que emite forte fica com **45%** do que teria, sem mostrar o que está em volta. A distância máxima continua sendo a da câmera (uns 5,4 m além do Leo sem lanterna, 13 m com ela): mais longe que isso nada aparece, como antes.

- **Lâmpada acesa e luzes da árvore:** continuam como pontos.
- **Placa de saída e tela ligada:** continuam, fracas, pela parte clara das letras e da imagem.
- **Janelas com a noite:** ficam pretas. São uma faixa larga, não um ponto, e eram o "fundo azul".
- **Fogo:** não mudou a regra: o escuro abre até 9 m durante o incêndio.
- **Brilhos muito fracos** (miudezas de destaque): ficam pretos.

## O que ainda se vê, e por quê

- O que está a menos de 5,4 m do Leo, forro inclusive, apagando aos poucos.
- No corredor, o alto do painel de vidro à direita continua cinza: está perto do Leo e sob a lâmpada acesa. Se incomodar, é o raio (`DARK` em `camera.rs`) ou a lâmpada.
- Poeira e fumaça são desenhadas depois do quadrado e não seguem o corte.

## Conferências

- `./test.sh --tudo` em `rust/`: saída 0, 399 passaram.
- `cargo test --workspace` em `bevy/`: 54 + 381 passaram, 22 ignorados; clippy `-D warnings` limpo; `cargo build --release` ok. Nenhum limite de teste mudou.
- Todas as cenas de foto foram geradas e olhadas antes do último merge (273); depois dele, as de câmera e de armário, além das quatro dos prints.
- Tempo de quadro (mediana, 16 núcleos, carga 20 a 28), sem a máscara → com ela: parado 24,5 → 15,4 ms; daniel 20,0 → 14,8 ms. A diferença é ruído da carga; não apareceu custo.
