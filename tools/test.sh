#!/usr/bin/env bash
# Importa o projeto e roda todas as cenas de teste de tests/, em paralelo (uma por núcleo).
# Sai com 0 se tudo passar e 1 se algo falhar.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
godot="${GODOT:-godot}"
logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT
jobs_max="$(nproc 2>/dev/null || echo 2)"
failed=0

# Falha também se o Godot reportar erro de script, mesmo saindo com 0.
run() {
	local name="$1"
	shift
	timeout 120 "$godot" --headless --path "$root" "$@" >"$logs/$name.log" 2>&1
	echo $? >"$logs/$name.status"
}

report() {
	local name="$1" status
	status="$(cat "$logs/$name.status")"
	echo "== $name"
	cat "$logs/$name.log"
	if [[ $status -ne 0 ]] || grep -qE "SCRIPT ERROR|Parse Error" "$logs/$name.log"; then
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
report import

shopt -s nullglob
tests=("$root"/tests/*.tscn)
if [[ ${#tests[@]} -eq 0 ]]; then
	echo "Nenhum teste encontrado em tests/"
	exit 1
fi
# --fixed-fps faz a simulação andar por quadros, sem esperar o relógio de parede.
for test_scene in "${tests[@]}"; do
	while (($(jobs -rp | wc -l) >= jobs_max)); do wait -n; done
	name="$(basename "$test_scene")"
	run "$name" --fixed-fps 60 "res://tests/$name" &
done
wait
for test_scene in "${tests[@]}"; do
	report "$(basename "$test_scene")"
done

if [[ $failed -eq 0 ]]; then echo "TODOS OS TESTES PASSARAM"; else echo "HÁ TESTES FALHANDO"; fi
exit "$failed"
