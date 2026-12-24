# Ambiente comum dos scripts: o Rust do rustup e a raylib estática em ~/.local.
PATH="$HOME/.cargo/bin:$PATH"
RAYLIB_LINK="${RAYLIB_LINK:-$HOME/.local/raylib/link}"
export PATH RAYLIB_LINK
