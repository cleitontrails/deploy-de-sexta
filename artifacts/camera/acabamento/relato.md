# Acabamento das câmeras e mira pelo teclado

Fotos em `antes/` e `depois/`.

## Atenção: o escuro sem lanterna apaga a porta

Depois destes ajustes entrou na `terceira-pessoa` o "sem lanterna fica preto
além de poucos metros do Leo" (98470d4). Escondido, o Leo está sem lanterna, e
a porta, que o plano enquadra, fica **preta ou quase**: RH, depósito, banheiro
feminino e banheiro acessível; em servidores ainda se distingue. A luz fraca
que pus na porta não vence esse escuro. Não mexi nele. Se a porta tiver de
aparecer, o escuro precisa abrir exceção para ela nos planos fixos.

As fotos de `depois/` já são com o escuro. A tabela abaixo descreve o
enquadramento.

## Enquadramentos

| Caso | Como ficou |
| --- | --- |
| Banheiro feminino, armário | resolvido: o Leo e a porta juntos, com a lente mais aberta e a câmera no alto do canto |
| Depósito, armário | o armário saiu da borda; a porta aparece; o Leo fica pequeno, a 6 m |
| Depósito, em pé | resolvido: impressora, baú e Leo no mesmo quadro |
| Despensa, armário | o Leo de frente, perto e legível; **sem a porta** |
| Despensa, em pé junto ao canto de salvar | impressora, baú e Leo no quadro |
| Armário do corredor | **não resolvido** |
| Banheiros do norte, em pé | **melhora pequena**: a parede lateral ainda toma uma faixa |

- A porta da despensa fica a 19 m do armário, atrás das estantes. Varrendo a
  sala a cada 25 cm, só há pontos colados no armário que veem os dois, e neles
  a porta é um ponto no escuro. Porta a mais de 12 m não entra no plano.
- O corredor tem 2 m de largura: de viés o Leo some atrás da grade, e de
  frente a câmera fica colada. Ficou a distância média, com os armários
  tomando boa parte da tela e a porta de perfil.
- O plano do RH e o da mesa fora de sala são os mesmos de antes.
- A impressora e o baú só ficam no quadro pelo plano da região onde estão: a
  despensa é comprida e tem três.
- A porta mostrada ganha uma luz fraca; hoje ela não basta (ver acima).

## Mirar e atirar sem mouse

- **G segurado** mira; **espaço** atira (e usa o que está na mão, também na
  primeira pessoa). Os botões do mouse continuam valendo.
- Sem alvo travado, A e D viram o corpo de quem mira.
- A ajuda do título, os avisos e os READMEs do Bevy e da raylib foram
  atualizados. O README da raiz é o do Godot e não mudou.
- A raylib aceita o espaço para atirar, porque os avisos são os mesmos; ela não
  tem terceira pessoa, então não ganhou o G.
- Teste: `one_aims_and_shoots_with_the_keyboard_alone`.

Conferido por testes e fotos; não joguei na tela.
