//! What the last screen says. There is only one ending: everybody out, and Daniel on the floor.

use crate::prelude::*;

pub const VICTORY_HEADING: &str = "FIM DO MINUTINHO";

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
