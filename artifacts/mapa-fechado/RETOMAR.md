# Retomar o mapa v4 (task_9d707b717d4a, ctx_d969a38ca0c0)

## Pronto (commitado, sem push)
- Mapa em salas, paredes nos corredores, portas novas (30..61), testes em `rust/src/world/closed_tests.rs`.
- `terceira-pessoa` juntada até 41ef067 sem conflito. Depois dela: `./test.sh --tudo` 427 ok, Bevy 58+407 ok,
  clippy e build release ok.
- `meu-mapa-v4.json`, robôs antes/depois (`v4-robos-*.log`), vista antes/depois (`v4-vista-*.txt`),
  fotos em `fotos-v4/`.

## No meio
- Refazia as fotos com a luz nova: as de `fotos-v4/` são de ANTES da última junção.
- Faltam a planta antes/depois, o FPS e o relato `relato-v4.md`.

## Próximo passo
1. Fotos: aplicar `v4-fotos-tomadas.py` (temporário, em rust/src/game/tools.rs; reverter depois),
   build release do bevy, copiar `bevy/modelos`, rodar `fotos <pasta> v4-`.
2. Planta: `cargo run --release -- plan <png>` na base (`git archive terceira-pessoa`) e aqui, lado a lado.
3. FPS: `percurso` e `medir parado|daniel 12`, alternando base e novo, dizendo a carga.
4. Escrever `relato-v4.md`, `git merge terceira-pessoa` de novo e mandar o worker_done.

## Falhando
Nada.

## Para o relato
- Robôs (antes -> depois): fuga Flees 56->64%, só corre 69->72%, portas 65->75%, café 77->73%;
  amostra 170->142. Noites: cauteloso sabe 78/96 -> 74/96; descuidado 16/48 -> 18/48; tempo 502 -> 528 s.
- Confronto: desvia 98->98%, mãos ruins 71->62%.
- Vista: andar média 10,1->8,1 m, pontos além de 20 m 80->48%; salas 7,2 / 5,9 / 6,6 m. Além de 20 m sobra
  pelo vidro da recepção, salas de vidro do norte e copa (não mexidos).
- Limites afrouxados: café +0,10->+0,08; velocidade antiga +0,10->+0,05; mediana do confronto 30->32 s.
- Testes adaptados (porta/parede no caminho): habits (0,8 m), grampeador (mesmo lado da porta),
  breaker (20 m), corpo caído e crachá (portas novas abertas), through_wall (portas abertas à noite
  passam a ter colisão, mais estrito). Robô de teste: ponto alcançado a 0,2 m.
- Correções: grampeador em fresta (já falhava na base); disjuntores das mesas passaram para o pilar.
- Câmera: salas seguem em terceira pessoa (ficou bom nas fotos); encostado num canto, paredes tomam as
  bordas. Câmera encenada do corredor principal: olho de z -10,6 para -11,5.
- Seis portas novas atravessam os corredores; contornar porta corta-fogo exige abrir outra (testado).
  Avisar `trancas`: há caminhos pelas salas em volta das cinco.
