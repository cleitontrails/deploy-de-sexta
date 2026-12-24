#!/bin/sh
# Extrai o pacote numa pasta nova e joga alguns quadros a partir de outra. Precisa do xvfb.
set -eu
cd "$(dirname "$0")"
package="$PWD/build/deploy-de-sexta-blood-linux.tar.gz"
place="$(mktemp -d)"
trap 'rm -rf "$place"' EXIT
mkdir "$place/pasta com espaço" "$place/imagens"
tar xzf "$package" -C "$place/pasta com espaço"
game="$place/pasta com espaço/deploy-de-sexta-blood/deploy-de-sexta"
echo "Bibliotecas do sistema pedidas pelo programa:"
readelf -d "$game" | sed -n 's/.*NEEDED.*\[\(.*\)\]/  \1/p'
if ldd "$game" | grep "not found"; then exit 1; fi
# De outra pasta, sem HOME nem nada do repositório.
cd /
env -i PATH=/usr/bin:/bin LIBGL_ALWAYS_SOFTWARE=1 \
	timeout 100 xvfb-run -a -s "-screen 0 960x720x24" "$game" shots "$place/imagens" > "$place/log" 2>&1 || { cat "$place/log"; exit 1; }
count="$(ls "$place/imagens" | wc -l)"
if [ "$count" -lt 20 ]; then
	cat "$place/log"
	echo "só $count imagens"
	exit 1
fi
echo "ok: aberto de outra pasta, $count imagens salvas"
