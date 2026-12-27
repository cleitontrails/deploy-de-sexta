# Áudios do jogo

Os sons trocados estão em `assets/sounds_novos/`, gerados por `python3 tools/audios_novos.py <pasta audios>` (corte, emenda dos loops e nível próximo do som anterior). Os arquivos originais dessa pasta não estão no repositório.

Para voltar um som ao antigo, mova o nome dele, em `rust/src/world/sounds.rs` (`sound_file`), da lista `assets/sounds_novos` para a lista `assets/sounds` ou `rust/sounds`. A versão de Godot continua usando `assets/sounds`.

**Antes de publicar:**

- Trocar tudo o que está como **nenhuma** (sem origem, extraído de jogo) ou **não verificável**: não há licença para distribuir.
- Os **CC BY** exigem crédito ao autor (está em `CREDITS.md`).
- As licenças foram lidas nas páginas do freesound em 26/12/2026.

Ninguém ouviu as escolhas: a última coluna diz no que cada uma se baseou. Todas pedem confirmação de ouvido.

## Trocados

| Som | No jogo | Arquivo de origem (em `audios/`) | Origem | Licença | Escolhido por |
| --- | --- | --- | --- | --- | --- |
| `ambient` | Fundo do andar (loop) | `ambiente/Ambience Scary 320568__doty21__scary-ambience.wav` | [doty21](https://freesound.org/s/320568/) | CC0 | nome e espectro |
| `chase_loop` | Música de perseguição (loop) | `musica/chase theme 5.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `phone_static` | Celular chiando com o Daniel por perto (loop) | `ambiente/Tv Static 116395__funnyman374__tv-static.wav` | [DiArchangeli](https://freesound.org/s/116395/) (o nome do arquivo guarda o antigo) | CC0 | nome e espectro |
| `server_hum` | Sala dos servidores (loop) | `ambiente/Boiler Room Machinery 496221__subtletransmissions__machinery-whine.wav` | [subtletransmissions](https://freesound.org/s/496221/) | CC BY 3.0 | nome e espectro |
| `lamp_hum` | Zumbido das lâmpadas e da máquina de venda (loop) | `ambiente/VHS Hum 166178__jacobzeier__vhs-hum.wav` | [jacobzeier](https://freesound.org/s/166178/) | CC0 | nome e espectro |
| `sting_spotted` | Ele te viu | `musica/Jumpscare 380785__sapisvr__fuzzy-jumpscare.wav` | [sapisvr](https://freesound.org/s/380785/) | **não verificável** (som apagado do freesound) | nome e forma de onda |
| `sting_caught` | Captura | `musica/Death Music 108619__nikolino__goodsound.wav` | [nikolino](https://freesound.org/s/108619/) | CC BY 3.0 | nome e forma de onda |
| `save_room` | Música das salas seguras | `musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav` | [orangefreesounds](https://freesound.org/s/263479/) | CC BY 3.0 | nome apenas |
| `victory` | Vitória | `musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav` | [orangefreesounds](https://freesound.org/s/263479/) | CC BY 3.0 | nome apenas |
| `hurt_gasp` | Leo agarrado (o instante do dano) | `sfx/gritos_e_vozes_de_efeito/Gasp Male 140585__thecluegeek__pain-gasp.wav` | [thecluegeek](https://freesound.org/s/140585/) | **não verificável** (som apagado do freesound) | nome, duração e espectro |
| `hurt_breath_1` | Leo ferido: respiração 1 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `hurt_breath_2` | Leo ferido: respiração 2 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `hurt_breath_3` | Leo ferido: respiração 3 | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `fire_gasp` | Leo entrando no fogo | `sfx/gritos_e_vozes_de_efeito/Bunny Breath 369294__georgisound__creepy-breathing.wav` | [georgisound](https://freesound.org/s/369294/) | CC0 | nome, duração e espectro |
| `lamp_flicker` | Lâmpada falhando | `sfx/objetos_e_interface/Light Failing 2 143915__scotchio__flickeringlight.wav` | [scotchio](https://freesound.org/s/143915/) | CC0 | nome e forma de onda |
| `step_player_1` | Passo do Leo 1 | `sfx/passos_e_movimento/IndoorMan_B_2.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_player_2` | Passo do Leo 2 | `sfx/passos_e_movimento/IndoorMan_B_3.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_player_3` | Passo do Leo 3 | `sfx/passos_e_movimento/Footstep01.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `step_manager_1` | Passo do Daniel 1 | `sfx/passos_e_movimento/Simple_Slow_B_Indoor_1 low pass.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `step_manager_2` | Passo do Daniel 2 | `sfx/passos_e_movimento/Simple_Slow_B_Indoor_2 low pass.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `step_manager_3` | Passo do Daniel 3 | `sfx/passos_e_movimento/Footstep02.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e espectro |
| `door_open` | Porta abrindo | `sfx/portas_e_moveis/Door Open 431117__inspectorj__door-front-opening-a.wav` | [inspectorj](https://freesound.org/s/431117/) | CC BY 4.0 | nome e duração |
| `door_close` | Porta fechando | `sfx/portas_e_moveis/Door Close 431118__inspectorj__door-front-closing-a.wav` | [inspectorj](https://freesound.org/s/431118/) | CC BY 4.0 | nome e duração |
| `door_locked` | Porta trancada | `sfx/portas_e_moveis/Door Locked Jiggle 104531__skyumori__door-locked-03.wav` | [skyumori](https://freesound.org/s/104531/) | CC0 | nome e forma de onda |
| `door_held` | Porta batida e segurada | `sfx/portas_e_moveis/Door Slam 361167__funwithsound__door-slam (1).wav` | [funwithsound](https://freesound.org/s/361167/) | CC BY 4.0 | nome e duração |
| `locker` | Armário / esconderijo | `sfx/portas_e_moveis/Stall Close 455956__imagery2__light-metal-door-closing-and-locking.wav` | [imagery2](https://freesound.org/s/455956/) | CC0 | nome e forma de onda |
| `exit_open` | Saída destrancando | `sfx/portas_e_moveis/Unlock Lock 491111__brickhario__door-unlock-brickhario.wav` | [brickhario](https://freesound.org/s/491111/) | CC0 | nome e forma de onda |
| `key` | Chave na porta | `sfx/portas_e_moveis/Unlock Door (edit) 249935__hintringer__unlock-and-lock-a-door-with-keys.wav` | [hintringer](https://freesound.org/s/249935/) | CC0 | nome e duração |
| `flashlight` | Lanterna e teclas do celular | `sfx/objetos_e_interface/Flashlight toggle 366897__marissrar__flashlight-clicking.wav` | [marissrar](https://freesound.org/s/366897/) | CC0 | nome e duração |
| `pickup` | Pegar objeto | `sfx/objetos_e_interface/Pickup 51160__rutgermuller__picking-something-up-from-a-table.wav` | [rutgermuller](https://freesound.org/s/51160/) | CC0 | nome e duração |
| `switch_off` | Disjuntor, chave e leitor | `sfx/madeira_vidro_metal/Button Metal Press 254713__greekirish__projector-button-push.wav` | [greekirish](https://freesound.org/s/254713/) | CC0 | nome e duração |
| `meeting_off` | Reunião derrubada | `sfx/madeira_vidro_metal/Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav` | [modulationstation](https://freesound.org/s/131599/) | CC0 | nome e duração |
| `mug_break` | Caneca quebrando | `sfx/madeira_vidro_metal/Glass Break 260434__roganderrick__glass-break-medium-jar.wav` | [roganderrick](https://freesound.org/s/260434/) | CC BY 3.0 | nome e duração |
| `stapler_drop` | Grampeador caindo | `sfx/madeira_vidro_metal/Metal Drop 322477__fartbiscuit1700__metal-being-dropped-on-concrete-surface.wav` | [fartbiscuit1700](https://freesound.org/s/322477/) | CC BY 3.0 | nome apenas |
| `gun_shot` | Tiro | `sfx/armas/Pistol Shot 9mm.wav` | sem origem (extraído do jogo) | **nenhuma** | nome e forma de onda |
| `gun_hit` | Tiro acertando | `sfx/sangue_e_violencia/Hit Wall 2 346059__martingunchev__punch-a-wall.wav` | [martingunchev](https://freesound.org/s/346059/) | CC0 | nome apenas |
| `body_fall` | Corpo caindo | `sfx/sangue_e_violencia/Fall 504617__neospica__body-falling.wav` | [neospica](https://freesound.org/s/504617/) | CC0 | nome e duração |

## A voz do Leo

Antes havia um só som, `breath` (uma respiração de **cavalo**), para o ferido e para o fogo. Agora:

- No agarrão toca `hurt_gasp`; a primeira respiração de ferido espera 1,2 s.
- Ferido (meia vida ou menos), `hurt_breath_1`, `2` e `3` se revezam a cada 2,4 s, junto do coração, a -8 dB.
- Ao pisar no fogo toca `fire_gasp`.

As quatro respirações saem da mesma gravação, um pouco mais grave e mais rápida (tabela `LEO` em `tools/audios_novos.py`). Os sons são só das versões em Rust e Bevy; o `assets/sounds/breath.wav` continua sendo o do Godot.

Se o `hurt_gasp` tiver de sair antes de publicar, dá para fazer o grito com um trecho do próprio `Bunny Breath` (CC0): troque a linha dele em `LEO` por `(RESPIRA, 10.9, 11.65, 0.9, 1.1, 5000, 0.01, 0.25, "body_fall")`.

## Mantidos

Todos gerados pelos scripts do repositório.

| Som | No jogo | Motivo |
| --- | --- | --- |
| `elevator` | Elevador | não há som de elevador no material |
| `heartbeat` | Coração | não há batimento no material |
| `phone_notify` | Mensagem no celular | não há toque de notificação |
| `phone_vibrate` | Celular vibrando | não há vibração |
| `phone_call` | Ligação (sem uso hoje no código) | o material só tem discagem |
| `reader_denied` | Leitor recusando | não há bipe |
| `reader_alarm` | Alarme de incêndio (loop) | não há alarme |
| `rollback_done` | Sabotagem concluída | os bipes de vitória do material destoam |
| `typing` | Digitação (sem uso: cada painel tem as teclas dele) | só há som de lápis |
| `panel_key` | Tecla do ponto e do telão | não há tecla de borracha |
| `panel_lever` | Alavanca do quadro geral | não há alavanca |
| `panel_plug`, `panel_unplug` | Cabo de rede que entra e que sai | não há conector |
| `panel_right`, `panel_wrong` | Painel que aceita e que recusa | não há bipe |
| `fire` | Fogo (loop) | não há fogo |
| `spray` | Extintor | só há borrifador de mão |
| `gulp` | Gole de café | não há gole |
| `murmur_0a`, `0b`, `0c` | Resmungos do Daniel | pedido: manter em português |
| `murmur_1a`, `1b`, `1c` | Resmungos do Leo | pedido: manter em português |

O jogo não tem música de esconderijo; `musica/Hiding Theme 9695__suonho__suonho-scaryscape-01.wav` não foi usado, porque pediria um som novo no código.
