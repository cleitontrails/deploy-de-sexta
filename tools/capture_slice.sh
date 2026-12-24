#!/usr/bin/env bash
# Encena os momentos da fatia sem monitor (Xvfb + llvmpipe) e salva os PNGs.
# Uso: tools/capture_slice.sh [pasta_de_saida] [nome_da_cena ...]
#      tools/capture_slice.sh --bench [segundos] [parte do nome da vista]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
godot="${GODOT:-godot}"
if [[ "${1:-}" == "--bench" ]]; then
	args=(--bench "${2:-10}" "${@:3}")
else
	output="$(realpath -m "${1:-$root/artifacts/fase4}")"
	mkdir -p "$output"
	args=("$output" "${@:2}")
fi
# Impede o Godot de importar as imagens geradas.
if [[ -d "$root/artifacts" ]]; then touch "$root/artifacts/.gdignore"; fi
if [[ ! -d "$root/.godot" ]]; then "$godot" --headless --path "$root" --import; fi

LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe \
	timeout 240 xvfb-run -a -s "-screen 0 1280x1024x24" \
	"$godot" --path "$root" --rendering-driver opengl3 --audio-driver Dummy \
	res://tools/capture_slice.tscn -- "${args[@]}"
