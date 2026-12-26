# Câmera híbrida

Tabela e regras em `bevy/src/planos.rs`. Tecla de recentrar: `X` (dispensa o plano até sair da área).
Daniel: alarme a menos de 14 m, à vista ou perseguindo (volta em 0,2 s); o plano só retorna com ele além de
17 m, sem ver nem perseguir, por 4 s seguidos.

Fotos: `camera-1` a `camera-6` (dois lugares por área) e `camera-7-daniel-perto` (câmera que segue).

## O que ficou fraco

- Ninguém jogou. As transições e o `X` não foram vistos em movimento (as fotos aplicam o plano de uma vez);
  só a lógica da escolha tem teste. Os valores 14 m, 17 m, 4 s e as margens são um primeiro palpite.
- Imagem escura, com muito teto. Na entrada (1a) e na reunião (4b) o personagem fica pequeno e quase some.
- Banheiros: as divisórias tapam as pernas e, em cerca de 1 de cada 8 lugares, a cabeça; aí a câmera avança,
  o que pode parecer um solavanco. Os dois planos são quase iguais.
- Corredor: o plano cobre só 12 m dos 95 (z de -24 a -12), e a placa do banheiro pesa na imagem.
- Sala de vidro: só a SALA 6 tem plano.
- A câmera que segue continua atravessando vidro, como antes; só o plano encenado o respeita.
- Os pontos de foto estão em `rust/src/game/tools.rs`, comum às duas versões: na raylib, `fotos` passa a gerar
  essas imagens também, em primeira pessoa.
