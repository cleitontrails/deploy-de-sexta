#!/bin/sh
# Monta o pacote do jogo para Linux: um programa só, com tudo dentro, que abre de qualquer pasta.
# Uso: ./package.sh → build/deploy-de-sexta-rust-linux.tar.gz
set -eu
cd "$(dirname "$0")"
. ./env.sh
name=deploy-de-sexta-rust
newest=2.34
raylib_license="${RAYLIB_LICENSE:-$HOME/.local/raylib/raylib-6.2_linux_amd64/LICENSE}"
folder="build/pacote/$name"
cargo build --release --locked
rm -rf build/pacote
mkdir -p "$folder"
cp target/release/deploy-de-sexta "$folder/"
# Uma função nova da glibc que entre sem querer deixaria de fora os sistemas mais antigos.
glibc="$(objdump -T "$folder/deploy-de-sexta" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)"
if [ "$(printf 'GLIBC_%s\n%s\n' "$newest" "$glibc" | sort -V | tail -1)" != "GLIBC_$newest" ]; then
	echo "o programa pede $glibc, mais nova que a $newest"
	exit 1
fi
cp LEIA-ME.txt "$folder/"
cp src/names.cfg "$folder/nomes-exemplo.cfg"
cp ../CREDITS.md "$folder/CREDITOS.md"
cp "$raylib_license" "$folder/LICENCA-raylib.txt"
# Mesma ordem, dono e data: o conteúdo igual dá o arquivo igual.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$(git log -1 --format=%ct)" \
	-C build/pacote -cf - "$name" | gzip -n -9 > "build/$name-linux.tar.gz"
rm -rf build/pacote
echo "glibc mínima: ${glibc#GLIBC_}"
ls -l "build/$name-linux.tar.gz"
