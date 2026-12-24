#!/usr/bin/env bash
# Importa o projeto e roda todas as cenas de teste de tests/.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
godot="${GODOT:-godot}"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
failed=0

# --fixed-fps faz a simulação andar por quadros, sem esperar o relógio de parede.
# Falha também se o Godot reportar erro de script, mesmo saindo com 0.
run() {
	local name="$1"
	shift
	echo "== $name"
	timeout 300 "$godot" --headless --path "$root" "$@" 2>&1 | tee "$log"
	local status=${PIPESTATUS[0]}
	if [[ $status -ne 0 ]] || grep -qE "SCRIPT ERROR|Parse Error" "$log"; then
		echo "== FALHOU: $name (código $status)"
		failed=1
	fi
}

# Num clone novo, o tema do projeto é lido antes de a fonte ser importada e o Godot
# reclama. A primeira importação prepara o cache; a segunda é a que vale.
if [[ ! -d "$root/.godot/imported" ]]; then
	"$godot" --headless --path "$root" --import >/dev/null 2>&1
fi
run import --import

shopt -s nullglob
tests=("$root"/tests/*.tscn)
if [[ ${#tests[@]} -eq 0 ]]; then
	echo "Nenhum teste encontrado em tests/"
	exit 1
fi
for test_scene in "${tests[@]}"; do
	run "$(basename "$test_scene")" --fixed-fps 60 "res://tests/$(basename "$test_scene")"
done

if [[ $failed -eq 0 ]]; then echo "TODOS OS TESTES PASSARAM"; else echo "HÁ TESTES FALHANDO"; fi
exit "$failed"
