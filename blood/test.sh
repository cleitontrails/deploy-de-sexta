#!/bin/sh
# Roda todos os testes. Sai com 0 se tudo passar. Aceita os argumentos de `blood test`.
set -eu
cd "$(dirname "$0")"
. ./env.sh
exec blood test "$@"
