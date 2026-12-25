//! What the last screen says. There is only one ending: everybody out, and Daniel on the floor.

use crate::prelude::*;

/// The title of the victory and what comes under it.
pub fn victory_heading() -> (&'static str, &'static str) {
    let whole = line_of(ENDINGS, 3);
    let end = whole.find(". ").map_or(whole.len(), |i| i + 1);
    (&whole[..end], whole[end..].trim_start())
}

/// Another one at each defeat, except in the fire.
pub fn defeat_heading(reason: Reason, attempt: usize) -> &'static str {
    line_of(ENDINGS, if reason == Reason::Fire { 2 } else { [0, 4, 1][attempt % 3] })
}

pub fn victory_summary() -> String {
    format!("Os quatro soltos, {} no chão e você na rua.", names().manager)
}

/// One for each colleague, always in the same order.
pub fn ending_line(who: Who) -> String {
    let news = match who {
        Who::Expenses => "despesa aprovada. 4 reais e 50.",
        Who::Meeting => "saiu da reunião sem se despedir.",
        Who::Contract => "contrato renovado. Leu as letras miúdas.",
        Who::Deploy => "\"Nunca mais deploy na sexta.\"",
    };
    format!("{}: {news}", who.name())
}
