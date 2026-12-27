#!/bin/sh
# Extrai o pacote numa pasta nova, salva as imagens e joga na janela e na tela inteira, a partir de
# outra pasta. Precisa do xvfb, do python3 e da libXtst.
set -eu
cd "$(dirname "$0")"
tests="$PWD"
package="$PWD/build/deploy-de-sexta-rust-linux.tar.gz"
place="$(mktemp -d)"
trap 'rm -rf "$place"' EXIT
mkdir "$place/pasta com espaço" "$place/casa"
tar xzf "$package" -C "$place/pasta com espaço"
game="$place/pasta com espaço/deploy-de-sexta-rust/deploy-de-sexta"
echo "Bibliotecas do sistema pedidas pelo programa:"
readelf -d "$game" | sed -n 's/.*NEEDED.*\[\(.*\)\]/  \1/p'
if ldd "$game" | grep "not found"; then exit 1; fi
# Sem -noreset o Xvfb se reinicia quando o jogo fecha e avisa o xvfb-run com um sinal, que às vezes cai no
# meio da limpeza dele e troca a saída do jogo por 5.
plain="-screen 0 640x480x24 -noreset"
# De outra pasta, sem HOME nem nada do repositório.
cd /
# Uso: run <saída> <comando...>; mostra a saída só se der errado.
run() {
	log="$1"
	shift
	"$@" > "$log" 2>&1 || { cat "$log"; return 1; }
}
# Uso: shots <programa> <pasta das imagens>
shots() {
	mkdir "$2"
	run "$2.log" env -i PATH=/usr/bin:/bin LIBGL_ALWAYS_SOFTWARE=1 \
		timeout 100 xvfb-run -a -s "-screen 0 960x720x24 -noreset" "$1" shots "$2"
}
# Os nomes de um nomes.cfg ao lado do programa valem no jogo todo; aqui, na tela de título.
for kind in utf8 ansi; do
	mkdir "$place/$kind"
	cp -r "$place/pasta com espaço/deploy-de-sexta-rust" "$place/$kind/jogo"
done
echo "empresa_completa = Firma do João" > "$place/utf8/jogo/nomes.cfg"
printf 'empresa_completa = Firma do Jo\343o\n' > "$place/ansi/jogo/nomes.cfg"
shots "$game" "$place/imagens" & first=$!
shots "$place/utf8/jogo/deploy-de-sexta" "$place/utf8/imagens" & second=$!
shots "$place/ansi/jogo/deploy-de-sexta" "$place/ansi/imagens" & third=$!
wait "$first"
wait "$second"
wait "$third"
count="$(ls "$place/imagens" | wc -l)"
if [ "$count" -lt 20 ]; then
	cat "$place/imagens.log"
	echo "só $count imagens"
	exit 1
fi
echo "ok: aberto de outra pasta, $count imagens salvas"
if cmp -s "$place/imagens/01-titulo.png" "$place/utf8/imagens/01-titulo.png"; then echo "nomes.cfg não mudou o título"; exit 1; fi
cmp "$place/imagens/21-rollback.png" "$place/utf8/imagens/21-rollback.png"
cmp "$place/utf8/imagens/01-titulo.png" "$place/ansi/imagens/01-titulo.png"
echo "ok: nomes trocados por nomes.cfg, em UTF-8 e em ANSI"
# O que não dá para fazer é dito com clareza e sai com 1. Uso: refuse <parte da mensagem> <comando...>
refuse() {
	expected="$1"
	shift
	code=0
	timeout 60 "$@" > "$place/log" 2>&1 || code=$?
	if [ "$code" != 1 ] || ! grep -q "$expected" "$place/log"; then
		cat "$place/log"
		echo "saiu com $code; esperava 1 e \"$expected\""
		exit 1
	fi
}
refuse "não consegui abrir a janela" env -i PATH=/usr/bin:/bin "$game"
refuse "maiores que zero" env LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "$plain" "$game" measure titulo 30 0
refuse "maiores que zero" env LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "$plain" "$game" measure parado 0 2
echo "ok: sem tela e com medidas zeradas, avisa e sai"
# Uso: screen <largura>x<altura>
screen() {
	mkdir "$place/$1"
	run "$place/$1.log" env LIBGL_ALWAYS_SOFTWARE=1 PYTHONDONTWRITEBYTECODE=1 \
		timeout 100 xvfb-run -a -s "-screen 0 $1x24 -noreset" python3 "$tests/test_screen.py" "$game" "$place/$1"
	grep "^ok" "$place/$1.log"
}
# 16:9 exato e quase, 16:10, 21:9 e 4:3. Dois por vez.
screen 1920x1080 & first=$!
screen 1366x768 & second=$!
wait "$first"
wait "$second"
screen 1680x1050 & first=$!
screen 2560x1080 & second=$!
wait "$first"
wait "$second"
screen 1024x768 & first=$!
# O que não se desenha por estar atrás de uma parede ou ao lado da imagem não faz falta nela.
hidden() {
	run "$place/paredes-$1.log" env -i PATH=/usr/bin:/bin LIBGL_ALWAYS_SOFTWARE=1 \
		timeout 150 xvfb-run -a -s "-screen 0 $1x24 -noreset" "$game" --janela "$1" --graficos leve amostra paredes
	echo "ok: $(grep imagens "$place/paredes-$1.log")"
}
hidden 1280x720 & second=$!
wait "$first"
hidden 1720x720 & first=$!
wait "$second"
hidden 960x720 & second=$!
wait "$first"
wait "$second"
# Os gráficos do Alto: as fotos provam que os shaders compilam e desenham; a troca é feita jogando.
mkdir "$place/alto" "$place/troca"
run "$place/alto.log" env -i PATH=/usr/bin:/bin LIBGL_ALWAYS_SOFTWARE=1 \
	timeout 100 xvfb-run -a -s "-screen 0 960x720x24 -noreset" "$game" --janela 960x540 --graficos baixa shots "$place/alto" \
	01-titulo 12-anda-frente 72-fogo 80-mapa-em-branco 87-mochila-com & first=$!
run "$place/troca.log" env LIBGL_ALWAYS_SOFTWARE=1 PYTHONDONTWRITEBYTECODE=1 \
	timeout 140 xvfb-run -a -s "-screen 0 960x720x24 -noreset" python3 "$tests/test_look.py" "$game" "$place/troca" & second=$!
wait "$first"
wait "$second"
count="$(ls "$place/alto" | wc -l)"
if [ "$count" != 5 ]; then
	cat "$place/alto.log"
	echo "só $count imagens no Alto"
	exit 1
fi
if grep -i "recusou" "$place/alto.log" "$place/troca.log"; then exit 1; fi
echo "ok: $count imagens nos gráficos do Alto"
grep "^ok" "$place/troca.log"
# Sozinho, porque mede o processador.
LIBGL_ALWAYS_SOFTWARE=1 timeout 150 xvfb-run -a -s "-screen 0 960x720x24 -noreset" python3 "$tests/test_window.py" "$game" "$place/casa" 2> "$place/log" || { cat "$place/log"; exit 1; }
