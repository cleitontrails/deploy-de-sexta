# Ambiente comum dos scripts: o Blood em ~/.blood, o Clang 18 e a raylib estática em ~/.local.
PATH="$HOME/.blood/bin:$PATH"
BLOOD_CC="${BLOOD_CC:-clang-18}"
LIBRARY_PATH="${RAYLIB_LINK:-$HOME/.local/raylib/link}"
export PATH BLOOD_CC LIBRARY_PATH
