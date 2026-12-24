//! Links raylib 6.2. `RAYLIB_LINK` is the folder with `libraylib.a` and, without the X11 headers
//! package, a `libX11.so`; the README tells how to make it.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=RAYLIB_LINK");
    let folder = std::env::var_os("RAYLIB_LINK")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").expect("RAYLIB_LINK or HOME")).join(".local/raylib/link"));
    println!("cargo:rustc-link-search=native={}", folder.display());
    println!("cargo:rustc-link-lib=static=raylib");
    for library in ["X11", "m", "dl", "pthread"] {
        println!("cargo:rustc-link-lib=dylib={library}");
    }
}
