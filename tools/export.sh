#!/usr/bin/env bash
# Exporta as builds de Linux e Windows (x86_64, pck embutido) para build/.
# Requer os export templates da mesma versão do Godot.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
godot="${GODOT:-godot}"
mkdir -p "$root/build/linux" "$root/build/windows"
touch "$root/build/.gdignore"
"$godot" --headless --path "$root" --import
"$godot" --headless --path "$root" --export-release Linux "$root/build/linux/deploy-de-sexta.x86_64"
"$godot" --headless --path "$root" --export-release Windows "$root/build/windows/deploy-de-sexta.exe"
ls -l "$root"/build/linux "$root"/build/windows
