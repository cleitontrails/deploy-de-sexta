#!/bin/sh
# Compila o jogo para Windows a partir do Linux. NUNCA foi aberto num Windows.
# Pede o alvo x86_64-pc-windows-gnu do rustup, o mingw-w64 e a raylib 6.2 para mingw (veja o README).
set -eu
cd "$(dirname "$0")"
. ./env.sh
mingw="${MINGW:-$HOME/.local/mingw/usr}"
export RAYLIB_LINK="${RAYLIB_LINK_WINDOWS:-$HOME/.local/raylib/link-windows}"
PATH="$mingw/bin:$PATH"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$mingw/bin/x86_64-w64-mingw32-gcc-win32"
cargo build --release --locked --target x86_64-pc-windows-gnu
mkdir -p build
cp target/x86_64-pc-windows-gnu/release/deploy-de-sexta.exe build/
ls -l build/deploy-de-sexta.exe
