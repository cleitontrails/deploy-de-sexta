#!/bin/sh
# Roda os testes rápidos e o clippy; com --tudo, também os lentos (os de partidas simuladas).
# Sai com 0 se tudo passar. Aceita os argumentos de `cargo test`.
set -eu
cd "$(dirname "$0")"
. ./env.sh
if [ "${1:-}" = "--tudo" ]; then
    shift
    # O `--` separa os argumentos do cargo dos argumentos dos testes e só pode aparecer uma vez.
    case " $* " in
        *" -- "*) set -- "$@" --include-ignored ;;
        *) set -- "$@" -- --include-ignored ;;
    esac
fi
cargo test --locked "$@"
cargo clippy --locked --all-targets -- -D warnings
