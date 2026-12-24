#!/bin/sh
# Roda todos os testes e o clippy. Sai com 0 se tudo passar. Aceita os argumentos de `cargo test`.
set -eu
cd "$(dirname "$0")"
. ./env.sh
cargo test --locked "$@"
cargo clippy --locked --all-targets -- -D warnings
