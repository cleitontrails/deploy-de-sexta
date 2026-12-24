#!/usr/bin/env bash
# Renderiza uma cena sem monitor (Xvfb + llvmpipe) e salva um PNG.
# Uso: tools/run_headless.sh [saida.png] [res://cena.tscn] [segundos_de_benchmark]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
output="$(realpath -m "${1:-$root/artifacts/screenshot.png}")"
scene="${2:-res://scenes/proof/proof.tscn}"
bench="${3:-0}"
godot="${GODOT:-godot}"

mkdir -p "$(dirname "$output")"
# Impede o Godot de importar as imagens geradas.
if [[ -d "$root/artifacts" ]]; then touch "$root/artifacts/.gdignore"; fi
if [[ ! -d "$root/.godot" ]]; then "$godot" --headless --path "$root" --import; fi

LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe \
	timeout 180 xvfb-run -a -s "-screen 0 1280x1024x24" \
	"$godot" --path "$root" --rendering-driver opengl3 --audio-driver Dummy \
	res://tools/screenshot.tscn -- "$scene" "$output" "$bench"
