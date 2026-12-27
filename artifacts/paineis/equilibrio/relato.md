# Por que o robô não vencia mais, e o conserto

Noites vencidas de 48 (`cargo test --release medida_do_ritmo -- --ignored --nocapture`). No corredor, noites em que é pego.

| Versão | Sabe | Perdido | Correndo de luz: pego |
|---|---|---|---|
| `aa4b66b`, antes do lote | 42 | 40 | 38 |
| `73249b2`, só pistas | 40 | 44 | 19 |
| `5e3a9d7`, só ações e rápidos | 1 | 0 | 38 |
| `efda347`, junção | 0 | 0 | 19 |
| junção, sem as portas que o Daniel tranca | 44 | 43 | 19 |
| junção, tranca guardando o progresso | 40 | 41 | 19 |
| junção, só o robô segurando a tecla sem apertar de novo | 43 | 42 | 19 |
| **final** | **42** | **41** | **39** |
| **final, em terceira pessoa** | **43** | **44** | **47** |

## Defeito do jogo, consertado

A porta que o Daniel tranca pede 2,5 s segurando `E`. Desde as ações com animação, apertar `E` de novo ou soltar um
instante zerava o que já se tinha feito; antes ficava guardado. O robô aperta a cada 10 quadros, nunca abria a porta, e
era pego minutos depois, parado diante dela. Agora o progresso fica, como o do café (`acts.rs`, `drop_act`).

## Os suspeitos

1. Som das ações: **não**. O Daniel só ouve `make_noise`, e o som da ação não passa por ali. Há teste.
2. Erro no painel: **não**. O robô não erra nenhum; `play_as` agora confere isso em toda noite.
3. Ações longas: **não**. Na primeira pessoa, em que os robôs jogavam, as novas são de um toque; em terceira, medida
   agora pela primeira vez, vence-se o mesmo.
4. Seis arremessos: **não**. Nenhum robô arremessa. Para quem joga e arremessa, isto não mede nada.

## O robô aprendeu

Na porta dele, tenta uma vez e segura. Em terceira pessoa (`Robot::third`): espera a ação acabar, larga se o Daniel
vem, chega mais perto do que quer usar e fecha o painel que abriu por engano.

## Dificuldade que mudou

Com as pistas novas, quem corre de luz acesa passou de 38 para 19 noites pego. O Daniel agora chama o elevador aos 70 s,
não 75 (`arrival_delay`). Com 65 s o corredor é pego em 42, então 70 não está na beirada. Só a luz (1,6 para 1,8) daria
24, o limite exato.

## Fugas (186 encontros)

Reagindo 60%, só correndo 60%, batendo portas 66%, com café 72%; parado ou em linha reta 0%.

## Para saber

- Em terceira pessoa, com o corpo do Daniel caído junto a uma porta, `E` pode abrir a porta em vez de pegar o crachá.
  Um passo a mais resolve, e a dica na tela diz qual dos dois será.
- Testes novos: a tranca que cede a quem aperta de novo, as ações que ele não ouve, e a noite em terceira pessoa (lento).
  Os dois primeiros falham se o defeito voltar. Nenhum limite de teste mudou.
