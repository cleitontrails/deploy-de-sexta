//! Four mathematical functions that newer versions of glibc offer again under a new number, only
//! because they stopped writing `errno`. Asking for the old number, which every glibc has, lets the
//! game open on systems from 2.34 on instead of 2.38.

use std::arch::global_asm;

/// Both the game and raylib find this one first. It only goes on to the one of the system, and has
/// to be hidden: otherwise the system would take it for its own, and it would go on to itself.
macro_rules! old {
    ($($name:literal)*) => {
        $(global_asm!(
            concat!(".symver ", $name, "_old, ", $name, "@GLIBC_2.2.5"),
            concat!(".globl ", $name),
            concat!(".hidden ", $name),
            concat!(".type ", $name, ", @function"),
            concat!($name, ":"),
            concat!("jmp *", $name, "_old@GOTPCREL(%rip)"),
            options(att_syntax)
        );)*
    };
}

old! { "fmod" "fmodf" "hypot" "hypotf" }
