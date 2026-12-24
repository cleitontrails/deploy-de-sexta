#!/bin/sh
# Extrai o pacote numa pasta nova, salva as imagens e joga duas vezes na janela, a partir de outra
# pasta. Precisa do xvfb, do python3 e da libXtst.
set -eu
cd "$(dirname "$0")"
window="$PWD/test_window.py"
package="$PWD/build/deploy-de-sexta-rust-linux.tar.gz"
place="$(mktemp -d)"
trap 'rm -rf "$place"' EXIT
mkdir "$place/pasta com espaço" "$place/imagens" "$place/casa"
tar xzf "$package" -C "$place/pasta com espaço"
game="$place/pasta com espaço/deploy-de-sexta-rust/deploy-de-sexta"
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
# Os nomes de um nomes.cfg ao lado do programa valem no jogo todo; aqui, na tela de título.
mkdir "$place/outros"
cp -r "$place/pasta com espaço/deploy-de-sexta-rust" "$place/outros/jogo"
echo "empresa_completa = Firma de Teste" > "$place/outros/jogo/nomes.cfg"
mkdir "$place/outros/imagens"
env -i PATH=/usr/bin:/bin LIBGL_ALWAYS_SOFTWARE=1 \
	timeout 100 xvfb-run -a -s "-screen 0 960x720x24" "$place/outros/jogo/deploy-de-sexta" shots "$place/outros/imagens" > "$place/log" 2>&1 || { cat "$place/log"; exit 1; }
if cmp -s "$place/imagens/01-titulo.png" "$place/outros/imagens/01-titulo.png"; then echo "nomes.cfg não mudou o título"; exit 1; fi
cmp "$place/imagens/21-rollback.png" "$place/outros/imagens/21-rollback.png"
echo "ok: nomes trocados por nomes.cfg"
LIBGL_ALWAYS_SOFTWARE=1 timeout 150 xvfb-run -a -s "-screen 0 960x720x24" python3 "$window" "$game" "$place/casa" 2> "$place/log" || { cat "$place/log"; exit 1; }
