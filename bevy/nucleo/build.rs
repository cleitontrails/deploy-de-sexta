//! Um dos testes do jogo lê o próprio código para ver se nenhum nome ficou escrito nele: a pasta dele é a de lá.

fn main() {
    let game = std::fs::canonicalize("../../rust").expect("a pasta rust fica ao lado de bevy");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-env=CARGO_MANIFEST_DIR={}", game.display())
}
