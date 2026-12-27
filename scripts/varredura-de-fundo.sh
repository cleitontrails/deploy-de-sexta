#!/usr/bin/env bash
# Fotografa o andar todo com o fundo em magenta e diz em quantas fotos ele aparece. Qualquer uma é um buraco:
# algo que não se desenhou e que, no jogo, seria uma chapa azulada ao longe. Precisa do ImageMagick e de
# `bevy/target/release` compilado (com `modelos/` ao lado do binário).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/bevy/target/varredura}
rm -rf "$out"
DEPLOY_FUNDO=1 "$root/bevy/target/release/deploy-de-sexta-bevy" fotos "$out" varredura >"$out.log" 2>&1 || true
if grep -q "salvo = false\|panicked\|ERROR" "$out.log" || ! compgen -G "$out/*.png" >/dev/null; then
    echo "as fotos não saíram; veja $out.log"
    exit 2
fi
bad=0
total=0
for f in "$out"/*.png; do
    total=$((total + 1))
    # Magenta, mesmo escurecido pelo filme: vermelho e azul bem acima do verde.
    n=$(magick "$f" -fx '(r > 0.25 && b > 0.25 && g < 0.3 * min(r, b)) ? 1 : 0' -format '%[fx:int(mean*w*h)]' info:)
    if ((n > 20)); then
        bad=$((bad + 1))
        echo "$(basename "$f"): $n pixels de fundo"
    fi
done
echo "$bad de $total fotos com o fundo à mostra"
((bad == 0))
