# Notas de trabalho v4 (task_9d707b717d4a, ctx_d969a38ca0c0, terminal term_2b210b58-...)
Brief: tirar "Arquivo alto" e biombos; corredores com parede (x=6 e 9, z -68..0; x=-15 e -12);
salas de trabalho (2-3 ilhas) com porta e 2 saídas; portas abertas/fechadas ao acaso; portas
corta-fogo 25..29 NÃO mudam; teste "com tudo fechado os lados não se ligam"; vista <=~20 m, média
salas <9 m; não mexer em rust/src/rules; JSON + meu-mapa-v4.json + relato-v4.md; robôs, FPS, fotos
(portas corta-fogo dos dois lados); merge terceira-pessoa antes de entregar; sem rm -rf com variável,
sem builds em /tmp; worker_done 1x.
Desenho: centro paredes z -10.5 -20.5 -30.5 -40.5 -55.5 (portas p/ os 2 corredores);
leste z -40.5 -55.5 (porta corredor + internas x 26.2); oeste z -35.5 -45.5 -55.5 (porta corredor x=-15 +
internas x -22.5); TI parede z -23 e x=-15 z -23..-20. Portas novas = índices 30+.
Antes: base = HEAD 29810ec (mapa fechado v3).
