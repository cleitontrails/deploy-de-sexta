//! Deploy de Sexta: a first-person horror game about leaving the office on a Friday night.
//!
//!   deploy-de-sexta                 plays
//!   deploy-de-sexta shots [folder]  saves one picture of each situation and leaves
//!   deploy-de-sexta plan [file]     saves the floor as built, seen from above
//!   deploy-de-sexta bench           measures a walk through the floor, as fast as it goes
//!   deploy-de-sexta measure <scene> <fps> <seconds>
//!                                   plays a scene by itself at the pace of a real game
//!   deploy-de-sexta amostra <atual|a|b|c> <fotos|medir|andar|abrir> ...
//!                                   the same, with one of the looks of `sample/`
//!
//! A `nomes.cfg` beside the program changes the names of the company and of the people.

// On Windows, no console behind the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
mod game;
mod gfx;
mod math;
mod names;
#[cfg(test)]
mod names_tests;
#[cfg(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
mod oldlibc;
mod rules;
mod sample;
mod world;

/// Every module sees the others.
mod prelude {
    pub use crate::audio::*;
    pub use crate::game::*;
    pub use crate::gfx::*;
    pub use crate::math::*;
    pub use crate::names::*;
    pub use crate::rules::*;
    pub use crate::sample::*;
    pub use crate::world::*;
    pub use std::collections::BinaryHeap;
    pub use std::ops::{Add, Mul, Sub};
}

use gfx::rl;
use prelude::*;
use std::process::ExitCode;

fn main() -> ExitCode {
    let started = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if let Some(text) = names_file() {
        use_names(&text);
    }
    let playing = args.is_empty();
    // The pictures and the measurements do not depend on who runs them.
    let path = if playing { settings_path() } else { None };
    let settings = path.as_deref().map(load_settings).unwrap_or_default();
    let seed = if playing { clock_seed() } else { 7 };
    if !rl::open_window(960, 720, c"Deploy de Sexta") {
        eprintln!("deploy: não consegui abrir a janela; precisa de uma tela (DISPLAY, no Linux) e de OpenGL 3.3");
        return ExitCode::FAILURE;
    }
    let style = if arg(0) == "amostra" { Style::named(arg(1)) } else { None };
    let Some(mut game) = Game::new(seed, settings, path, style) else {
        eprintln!("deploy: a placa de vídeo recusou os shaders (OpenGL 3.3)");
        return ExitCode::FAILURE;
    };
    let done = match arg(0) {
        "" => {
            game.run(None);
            true
        }
        "shots" => game.shots(std::path::Path::new(if args.len() > 1 { arg(1) } else { "." })),
        "plan" => save_blueprint(
            &Plan::build(Font { glyphs: Vec::new() }),
            std::path::Path::new(if args.len() > 1 { arg(1) } else { "planta.png" }),
        ),
        "bench" => {
            game.bench();
            true
        }
        "measure" => game.measure(arg(1), arg(2).parse().unwrap_or(30), arg(3).parse().unwrap_or(20.0)),
        "amostra" => game.sample(arg(2), &args[args.len().min(3)..], started),
        other => {
            eprintln!("deploy: não conheço \"{other}\"; sem nada, abre o jogo");
            false
        }
    };
    game.audio.close();
    rl::close_window();
    if done { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// The names that whoever has the game chose, if any.
fn names_file() -> Option<String> {
    let path = std::env::current_exe().ok()?.with_file_name("nomes.cfg");
    match std::fs::read(&path) {
        Ok(file) => Some(decode_names(&file)),
        Err(why) => {
            if why.kind() != std::io::ErrorKind::NotFound {
                eprintln!("deploy: não consegui ler {}: {why}", path.display());
            }
            None
        }
    }
}

/// Another office each time the game opens.
fn clock_seed() -> usize {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(1, |now| now.as_millis() as usize)
}
