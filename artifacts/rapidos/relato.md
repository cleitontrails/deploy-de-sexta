# Rápidos: menos canecas, portas sem luz de estado

Branch `leonardoksn/rapidos`, a partir de `aa4b66b`. Sem push. Suíte lenta não rodada (fica com a coordenação).

## Atenção na junção: arquivos fora do meu território

- `rust/src/gfx/pack_screen.rs` (`acoes`): saiu só a frase "Sobra a caneca." do café.
- `rust/src/world/breakers.rs`, `light.rs`, `assist.rs`: luz do disjuntor, luz do leitor da saída e trabalho de destrancar.
- `rust/docs/roteiro.json` e `script.rs`: lista nova "Porta trancada", 8 falas só de texto.
- `rust/src/world/furniture/*`, `pieces.rs`, `look.rs`, `bevy/src/facho.rs`: canecas de enfeite e botão do elevador.

## 1. Arremesso

| | Antes | Agora |
|---|---|---|
| Coisas de arremessar no andar | 28 | 6 |
| Por ato (sul, meio, norte) | 13, 5, 10 | 2, 2, 2 |
| Caminho do ponto de ronda até a mais próxima, mediana | 5,6 m | 15,5 m |
| Idem, média | 6,2 m | 15,6 m |
| Idem, pior caso | 15,2 m | 30,2 m |

Medido com um teste temporário, já removido. As posições "antes" foram transcritas da lista antiga. É medida de distância, não de partida: o efeito em fuga e em noites inteiras só sai na suíte lenta.

- Ato 1: caneca numa mesa de trabalho, grampeador na TI. Ato 2: caneca no balcão da recepção, caneca no púlpito do auditório. Ato 3: grampeador na mesa de reunião, caneca numa mesa da copa.
- **Café não vira mais caneca** (decisão minha). As máquinas refazem café, então seria arremesso sem fim.
- **Canecas de enfeite saíram** das mesas (decisão minha): eram iguais às de pegar. A caneca que se vê é a que se pega.
- Nenhum robô pega caneca ou grampeador; nenhum precisou de ajuste.

## 2. Portas

- Saíram a luz, a caixinha e o brilho.
- Toda porta diz "[E] Abrir porta" até ser tentada. Na primeira tentativa: som de maçaneta presa (`door_locked.wav`, já existia), fala curta do Leo e o motivo na dica. Cada fala sai uma vez por partida, e ele se cala se estiver sendo caçado.
- Porta que o Daniel trancou também trava na primeira tentativa, mesmo com o crachá na mão. O segurar para destrancar só aparece depois disso.
- As duas corta-fogo eletrônicas têm leitor de crachá nas duas faces, sem luz.
- O X na planta segue a mesma regra de antes (`tried`). Não há foto dele neste lote.

## 3. Varredura de indicadores coloridos

Removidos:
- luz verde/vermelha e caixinha das portas;
- luz verde/vermelha dos disjuntores (o estado fica na dica "Disjuntor quente"); no escuro eles agora só respondem a até 1 m;
- luz vermelha/âmbar/verde do leitor da saída;
- verde do botão do elevador e da parede em volta: não mudava de estado, mas ao lado de uma porta se lia como "aberta". Agora é âmbar fraco.

Achado e deixado: as três lâmpadas vermelhas do painel do auditório, acesas até o telão cair. **São estado feito/não feito**, mas o painel é do agente `paineis`.

Deixados por serem fixos, sem informar estado: LEDs dos racks, luzes do painel de rede, do relógio de ponto e do quadro geral, impressora de salvar, vitrine da arma, placas de saída, árvore de Natal.

## Testes rápidos

- `rust/./test.sh`: 468 passaram, 0 falharam, 28 ignorados; clippy limpo.
- `bevy/` `cargo test --release --workspace`: 59 + 477 passaram, 0 falharam, 28 ignorados; clippy limpo com `-D warnings`.

Testes que afrouxei, para conferência:
- `plan_tests`: "toda zona tem algo a usar" agora isenta o corredor do meio e o noroeste, que só tinham canecas.
- `through_wall_tests`: o mínimo de amostras caiu de 300 para 150, porque há menos itens.
- `tricks_tests`: saiu o mínimo de 20 itens soltos; entrou "duas coisas por ato".

## Fotos

40 em `artifacts/rapidos/fotos/` (PNG, só nesta worktree), olhadas uma a uma; seis versionadas em `m/`.

- `t-*-trancada`, `-tentada`, `-destrancada`: porta antes, na tentativa e aberta.
- `t-arremesso-0` a `5`: os seis lugares. Em várias o Leo cobre o objeto; a dica confirma que ele está lá.
- `03-saida`: elevador sem verde. `52-disjuntor-*`: disjuntor sem luz.
- `t-armario-*`: a dica mostra a mesa ao lado, não o armário. Não mexi nessa pose.

## Pendências

- Suíte lenta, com os números de noite inteira.
- Lâmpadas do painel do auditório (`paineis`).
- As 8 falas novas não têm voz gravada.
