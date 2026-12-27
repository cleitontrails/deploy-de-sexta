# Câmera em sala fechada e troca de câmeras

Fotos em `antes/` e `depois/`, uma por sala fechada, em pé (dois pontos) e
escondido. O caso do usuário é `sala-09-rh-escondido-mesa.jpg`.

## 1. Sala fechada

- Sala fechada é a que tem passagem de porta (`porta::has_passage`): depósito,
  RH, os banheiros, servidores e despensa. Sala nova com porta entra sozinha.
- A câmera fica parada num canto alto ou numa parede e só gira para seguir o
  Leo. Sala comprida tem um plano por região, com folga na divisa.
- Escondido, o plano é de fora do móvel. Embaixo da mesa do RH aparecem o Leo
  e a porta. O enquadramento de esconderijo também vale fora de sala fechada.
- Controles: a direção se mantém enquanto a tecla estiver apertada, como já
  era nos planos encenados.
- Mirando e no agarrão a câmera volta às costas. Celular na mão fica no plano
  fixo. A tecla X (recentrar) não faz nada no plano fixo.
- A névoa recua um pouco nos planos fixos, para a sala e a porta aparecerem.

### O que ainda não está bom

- **Banheiro feminino** (armário): a porta não entra no quadro junto com o
  armário. São 5 de 6 esconderijos de sala com a porta enquadrada.
- **Despensa** (armário): porta e armário entram, mas longe e escuros; mal se
  vê o Leo pelas frestas.
- **Depósito** (armário): o armário fica na borda direita do quadro.
- **Armário fora de sala** (corredor): a câmera fica perto e os armários tomam
  boa parte da tela.
- **Banheiros do norte**, em pé: uma parede ocupa uma faixa larga do quadro.

Não joguei na tela: conferi por fotos e testes. O corte entre planos e os
controles em movimento pedem uma partida do usuário.

## 2. Voltar da primeira pessoa

- **Mão na frente do rosto:** o grafo de animação é de todos os corpos e
  guardava a máscara do gesto do corpo anterior. Se o gesto acabava na
  primeira pessoa, o braço voltava sem animação nenhuma. O corpo novo agora
  reescreve a máscara.
- **Mouse na terceira pessoa:** vazava escondido, na passagem de porta e
  mirando sem alvo. Agora fora da primeira pessoa o mouse não vira nem inclina.
- **Primeira pessoa:** o mouse continua olhando, como antes. Deixei assim.
- **Mirar** ainda exige o botão direito do mouse, também na terceira pessoa.
  Se o jogo é sem mouse, falta uma tecla para isso; não criei.

Testes: `switching_cameras_in_any_state_leaves_no_arm_behind` (lanterna,
celular, café, mirando, ferido, agachado, escondido) e
`in_third_person_the_mouse_never_turns_nor_tilts_anything` (os mesmos estados
e parado). Os dois falhavam antes da correção.

## Verificação

Depois do merge de `terceira-pessoa`: `./test.sh --tudo` em `rust/`, e em
`bevy/` testes, clippy com `-D warnings` e build release. Tudo passou.
