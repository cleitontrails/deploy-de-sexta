#!/bin/sh
# Monta o pacote do jogo para Linux: o programa e só os assets que ele usa, num arquivo que abre
# de qualquer pasta. Uso: ./package.sh → build/deploy-de-sexta-blood-linux.tar.gz
set -eu
cd "$(dirname "$0")"
. ./env.sh
name=deploy-de-sexta-blood
raylib_license="${RAYLIB_LICENSE:-$HOME/.local/raylib/raylib-6.2_linux_amd64/LICENSE}"
folder="build/pacote/$name"
rm -rf build/pacote
mkdir -p "$folder/assets/fonts" "$folder/assets/sounds" "$folder/assets/textures"
# O padrão do Blood exige AVX2. Assim abre em qualquer x86_64 desde 2009.
BLOOD_CPU=x86-64-v2 ./build.sh deploy.main "$folder/deploy-de-sexta"
cp ../assets/fonts/deploy_pixel.fnt ../assets/fonts/deploy_pixel.png "$folder/assets/fonts/"
cp ../assets/sounds/*.wav "$folder/assets/sounds/"
cp ../assets/textures/*.png "$folder/assets/textures/"
cp LEIA-ME.txt "$folder/"
cp ../CREDITS.md "$folder/CREDITOS.md"
cp "$raylib_license" "$folder/LICENCA-raylib.txt"
# Mesma ordem, dono e data: o conteúdo igual dá o arquivo igual.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$(git log -1 --format=%ct)" \
	-C build/pacote -cf - "$name" | gzip -n -9 > "build/$name-linux.tar.gz"
rm -rf build/pacote
ls -l "build/$name-linux.tar.gz"
