//! Um dos testes do jogo lê o próprio código para ver se nenhum nome ficou escrito nele: a pasta dele é a de lá.
//! E o commit de que o jogo foi feito, para o relato de um print dizer de onde veio.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok().filter(|out| out.status.success())?;
    Some(String::from_utf8(out.stdout).ok()?.trim().to_string()).filter(|text| !text.is_empty())
}

fn main() {
    let game = std::fs::canonicalize("../../rust").expect("a pasta rust fica ao lado de bevy");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-env=CARGO_MANIFEST_DIR={}", game.display());
    // O registro do HEAD muda a cada commit e a cada troca de ramo, também numa árvore à parte.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={log}")
    }
    let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "desconhecido".to_string());
    println!("cargo:rustc-env=DEPLOY_COMMIT={commit}")
}
