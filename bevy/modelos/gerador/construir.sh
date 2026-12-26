#!/bin/sh
# Monta os personagens em .. (bevy/modelos) com o Blender, sem abrir janela. Uso: ./construir.sh [quem...]; texturas de 512 e redução para ~10 mil triângulos
# Precisa do que preparar.sh baixa para MODELOS_CACHE (o padrão é ~/.cache/deploy-de-sexta-modelos).
set -eu
# SAIDA=<pasta> grava em outro lugar; RASCUNHO=4 pinta com um quarto do tamanho.
cd "$(dirname "$0")"
export MODELOS_CACHE="${MODELOS_CACHE:-$HOME/.cache/deploy-de-sexta-modelos}"
export BLENDER_USER_RESOURCES="$MODELOS_CACHE/blender"
[ $# -gt 0 ] || set -- leo brian michel daniel monstro gabriel benhur
export RASCUNHO="${RASCUNHO:-4}"
pids=
for who in "$@"; do
	blender -b --python-exit-code 1 --python montar.py -- "$who" "${SAIDA:-$PWD/..}" > "$MODELOS_CACHE/$who.log" 2>&1 &
	pids="$pids $!"
done
failed=0
for pid in $pids; do wait "$pid" || failed=1; done
for who in "$@"; do grep -vE '^\[|^$|Blender|OBJ import|WARNING' "$MODELOS_CACHE/$who.log" | tail -25; done
[ $failed -eq 0 ] || exit 1
work=$(mktemp -d)
for who in "$@"; do
	out="${SAIDA:-$PWD/..}/$who.glb"
	raw=$(sed -n "s/^$who.glb: .* \([0-9]*\) triângulos$/\1/p" "$MODELOS_CACHE/$who.log")
	ratio=$(awk "BEGIN { r = 10500 / $raw; print (r < 1 ? r : 1) }")
	pnpm dlx @gltf-transform/cli@4.5.1 weld "$out" "$work/w.glb" >/dev/null
	pnpm dlx @gltf-transform/cli@4.5.1 simplify "$work/w.glb" "$out" --ratio "$ratio" --error 0.02 >/dev/null
done
rm -rf "$work"
