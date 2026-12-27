# Alas e trancas: plano

Spec: [2026-12-27-alas-e-trancas-design.md](../specs/2026-12-27-alas-e-trancas-design.md)

1. Linha de base dos robôs e da fuga numa cópia intacta.
2. Regra pura das trancas e dos bolsos (`rust/src/rules/locks.rs`), com teste antes.
3. No andar (`rust/src/world/locks.rs`): tranca de cada porta, gavetas e armários, pé de cabra, crachá no
   relógio de ponto (que vai para o RH), pistas nos lugares definitivos, salvamento e ponto de controle.
4. Daniel: caminho sem portas de chave e barradas; do estágio 1 em diante tranca atrás de si.
5. Testes: toda ordem de ações sem prender nada, nada através de parede, salvamento, portas e luzes.
6. Desenho nas duas versões: luz, barra, gaveta, folha do armário, crachá e chaves.
7. Robôs jogando a cadeia nova; medir vitórias, tempo, fuga e o Daniel trancando, ligado e desligado.
8. Planta anotada, fotos, `./test.sh --tudo`, Bevy, junção com `terceira-pessoa` e relato.
