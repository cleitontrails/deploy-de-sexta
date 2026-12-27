# Acabamento de paredes, portas e papéis

> As seções 1 a 4, "Testes" e "Pendências" falam do andar antigo. O que mudou com o andar novo está no fim, em
> "Andar v5".

Tudo por regra geral mais teste de varredura; as listas de salas, paredes e portas não foram tocadas. As
regras estão em `rust/src/world/encaixe.rs` e os testes em `encaixe_tests.rs`. Cada foto abaixo traz o antes à
esquerda e o depois à direita, da mesma posição.

## 1. Papéis e objetos soltos no ar

- **O "papel" de 13-18-09** era o difusor pendurado de uma luminária quebrada. Saiu, junto com as placas de
  forro penduradas; ficam o buraco e os fios. `a-mesas-leste.jpg`
- **O papel do início (13-17-01)** estava a 1,45 m, acima da divisória da mesa. Agora cada papel de parede
  procura o que há atrás e se prende ali, chapado ou pela borda de cima. `a-pista-mailstart.jpg`,
  `a-pista-diagram.jpg`
- **Coisas de parede** (telefones, disjuntores, painéis, relógio de ponto, mictórios, armário da cozinha,
  quadros, espelhos) encostam sozinhas na parede mais próxima. Estavam soltos: relógio de ponto (11 cm),
  mictórios (8 e 13 cm), espelho do banheiro acessível (19 cm), quadro da sala grande.
- **O que ficava pendurado na janela** ganhou um pilarete de alvenaria atrás. `a-painel-power.jpg`,
  `a-disjuntor-5.jpg`
- Luzes das trancas e plaquinhas de número ganharam uma caixa ou suporte preso ao batente.
- Dois achados da varredura: um extintor nascia dentro da parede, e a guirlanda da recepção cobria o telefone.
  A guirlanda foi a única coordenada mudada à mão (1 m para o lado). `a-telefone-5.jpg`

## 2. Faixa das paredes

Eram duas causas: a pintura foi feita para um pé-direito de 2,7 m e se repetia no de 4,2 m, o que punha uma tira
verde no meio da parede; e só as divisórias tinham, por cima, uma faixa de vidro azulado.

Agora a pintura vai uma vez do forro ao chão: verde embaixo, creme em cima, divisa a 1,68 m, igual em
alvenaria, divisória, pilar e pilarete, e contínua nos cantos. A faixa azulada saiu. As paredes das portas
corta-fogo seguem de concreto sem pintura, e as de vidro, sem faixa. `a-inicio.jpg`, `a-mesas-oeste.jpg`

## 3. Porta entrando na parede

O ângulo de abertura é calculado: o maior, até 96°, em que a folha com as maçanetas não toca parede, vidro,
móvel, batente nem outra folha. Das 63 portas, duas mudaram: a 46 (de 96° para 86°) e a 53 (para 90°). Nenhuma
trocou de lado. `a-porta-46.jpg`

## 4. Vidro fosco

Textura própria, cinza leitosa, no lugar da tinta esverdeada, com rodapé de chapa, travessa na altura das
portas e montantes grossos nas pontas. `a-vidro-fosco.jpg`

## Testes

| | Resultado |
|---|---|
| `rust/test.sh` (rápidos e clippy) | 459 passam, 0 falham, 25 lentos não rodados |
| `cargo test --release --workspace` em `bevy/` | 58 e 468 passam, 0 falham, 25 lentos não rodados |
| clippy em `bevy/` | sem avisos |

São 10 testes novos. Com as regras de encaixe e de portas desligadas, 7 falham e apontam os defeitos daqui (a
porta 46, o papel do início, o relógio de ponto). Os da pintura, das chapas penduradas e da guirlanda não
passaram por essa prova.

## Pendências

- A suíte lenta não foi rodada; fica com a coordenação.
- Se o andar mudar, as coordenadas de partida ainda precisam ficar perto da parede certa: o encaixe procura até
  32 cm (objetos) e 18 cm (papéis). Fora disso, o teste acusa.
- As portas da saída e do elevador têm regras próprias e não entram no cálculo do ângulo.
- As vistas novas ficaram no comando de fotos, com nomes que começam por `a-`.

## Andar v5

Junção de `terceira-pessoa` (05e5482). Em `rooms.rs` valem a geometria e as coordenadas do v5, com as coisas
presas por `mount` e `hang`; os banheiros apagados e os mictórios saíram. A correção do E na terceira pessoa em
`assist.rs` ficou como estava.

O que a varredura acusou no andar novo:

- **Recepção e auditório sem piso e sem forro.** `ground_of` ainda recortava o chão com os números do andar
  antigo. Agora o recorte é calculado a partir das áreas que ficam dentro de cada uma. O teste novo
  `there_is_ground_and_ceiling_everywhere` confere piso e forro a cada meio metro do andar.
- **Chave solta no ar**, a 26 cm do tampo em que devia estar. Chaves, pilhas e outras coisas de mesa vão agora
  para o tampo mais próximo, até 1,2 m. O teste passou a olhar também as pilhas, a munição e a chave da despensa.
- **Coisas de parede, papéis, portas, pintura e vidro fosco:** nada a consertar.

Fotos: 100 vistas, olhadas uma a uma nas folhas de `v5/m/` (clareadas para conferência): cada área de dois
cantos, cada porta aberta, os papéis, telefones, disjuntores e painéis. As vistas `a-` do comando de fotos são
agora calculadas a partir da planta, e não de coordenadas fixas.

| | Resultado no v5 |
|---|---|
| `rust/test.sh` (rápidos e clippy) | 466 passam, 0 falham, 28 lentos não rodados |
| `cargo test --release --workspace` em `bevy/` | 58 e 475 passam, 0 falham, 28 lentos não rodados |
| clippy em `bevy/` | sem avisos |
