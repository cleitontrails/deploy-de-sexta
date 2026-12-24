#!/bin/sh
# Compila o jogo (ou o ponto de entrada dado). Uso: ./build.sh [deploy.main [build/deploy]]
set -eu
cd "$(dirname "$0")"
. ./env.sh
mkdir -p build
exec blood build "${1:-deploy.main}" -o "${2:-build/deploy}"
