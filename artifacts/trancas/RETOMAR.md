# Retomar (parada em 27/12, PC desligado)

## Feito (commitado, sem push)
- Spec, plano, planta anotada, trancas completas no jogo, robôs jogando com elas, fotos em `fotos/`.
- `terceira-pessoa` 41ef067 (achabilidade das pistas) já junta.
- `rust/`: `./test.sh --tudo` passou com 446 testes e clippy, já depois da junção.
- Causa do descuidado 0/48: o barulho do ponto chamava o Daniel na hora, ao lado dos servidores.
  Corrigido com `elevator_hurry = 19 s` (há um degrau entre 19 e 20 s).
- Robôs, base 41ef067 → com trancas: cauteloso 39/48 502 s → 46/48 446 s; descuidado 16 → 11/48;
  perdido 43/48 788 s → 44/48 778 s. Fuga (meio da noite): foge 56→54%, só corre 69→64%,
  bate portas 65→60%, com café 77→73%. Com tudo trancado cairia para ~44/52/50%.

## No meio
- Bevy: `cargo test --workspace`, clippy e `cargo build --release` em `bevy/`. Interrompidos sem resultado;
  nenhuma falha conhecida.

## Próximos passos
1. Rodar o Bevy (acima).
2. Juntar `leonardoksn/mapa-fechado` quando o mapa novo do sul estiver pronto (e o que mais houver em
   `terceira-pessoa`); rodar `./test.sh --tudo` de novo, refazer planta e fotos.
   No sul as fronteiras são as portas corta-fogo, que passam a fechar de verdade; não criar paredes.
3. Atualizar a tabela "Medições" e a de pistas na spec (números antigos; o começo da senha agora fica
   na divisória em frente ao começo, como o agente de pistas pôs; salas com número na porta).
4. Escrever `artifacts/trancas/relato.md` (decisões; olho do usuário: os 19 s do elevador, a porta de
   vidro da recepção que abre no alarme, a luz vermelha que parece alaranjada, a medição de fuga
   agora feita no meio da noite) e mandar o `worker_done` (task_8043a2703bfc, ctx_81273dbef4e1).

## Falhando
Nada conhecido em `rust/`. `bevy/` não verificado.
