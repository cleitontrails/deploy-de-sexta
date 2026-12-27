# Junção com `terceira-pessoa` (ações, HUD limpo, rápidos)

- `roteiro.json`, `script.rs`, `speech_tests.rs`: entram as duas listas, "Lendo" (15 falas) e "Porta trancada" (8).
- `sounds.rs`: os números das ações ficam (64 a 86); os seis sons de painel passam para 87 a 92. `SOUNDS` tem 93.
- `mixer_tests.rs`: a contagem agora sai dos próprios nomes: último som de painel, logo depois das tosses.
- `interface.rs`: vale o HUD do `acoes`, sem ícones, mochila, barra do café, fogo e calor. `draw_hand` só com
  `tells_hand()` e sem painel aberto (esta segunda condição era minha). Ficam a figura de pista e os painéis.
- `locks.rs`: ações com começo e fim e a fala da porta trancada. A mensagem da portaria que contava onde está cada
  chave (`hint_at`) continua fora, como o `pistas` decidiu.
- `puzzles.rs`: abrir um painel larga a ação em curso (`drop_act`) e põe a mão do painel no lugar (`settle_hand`).
  `Cue::Mistake` e as pistas novas ficam. `gfx/panel.rs` e `gfx/icons.rs` continuam apagados.

As fotos exigem o link `bevy/target/release/modelos -> ../../modelos`; sem ele o Leo não aparece e nada avisa.
O jato do extintor quase não se vê em `x-extintor`, e já era assim no `acoes`.
