#!/bin/sh
# Monta as folhas lado a lado, C (raylib) à esquerda e Bevy à direita.
# Uso: folhas.sh <pasta com as fotos do Bevy, onde as folhas também ficam>
set -eu
aqui="$(cd "$(dirname "$0")" && pwd)"
pasta="$1"
letra="$(fc-match -f '%{file}' 'DejaVu Sans:bold')"
for foto in "$pasta"/[1-5]-*-bevy.png "$pasta"/extra-*-bevy.png; do
    nome="$(basename "$foto" -bevy.png)"
    outra="$aqui/../artifacts/rust/ps2/$nome-c.png"
    [ -f "$outra" ] || outra="$pasta/raylib/$nome.png"
    [ -f "$outra" ] || continue
    ffmpeg -v error -y -i "$outra" -i "$foto" -filter_complex "
        [0]pad=iw+8:ih+48:0:48:color=0x101214,drawtext=fontfile=$letra:text='C (raylib)':x=16:y=12:fontsize=26:fontcolor=white[a];
        [1]pad=iw:ih+48:0:48:color=0x101214,drawtext=fontfile=$letra:text='Bevy 0.20.1':x=16:y=12:fontsize=26:fontcolor=white[b];
        [a][b]hstack" -frames:v 1 -q:v 2 "$pasta/folha-$nome.jpg"
done
