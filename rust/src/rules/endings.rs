//! What the last screen says, by who left.

use crate::prelude::*;

pub const HEADINGS: [&str; 4] = ["VOCÊS SAÍRAM", "MAIS UM A SALVO", "QUASE TODOS", "NINGUÉM FICOU"];

/// Of the real victory; the ones above are of who only ran away.
pub const VICTORY_HEADING: &str = "FIM DO MINUTINHO";

/// Under the lesser endings.
pub const ESCAPE_HINT: &str = "Final menor: a vitória está na caixa vermelha.";

impl Roster {
    pub fn heading(&self) -> String {
        HEADINGS[self.escalation()].to_string()
    }

    pub fn summary(&self) -> String {
        match self.escalation() {
            0 => format!("Fuga 1 de 4. Três ficaram lá em cima, e {} também.", names().manager),
            1 => format!("Fuga 2 de 4. Dois ficaram lá em cima, e {} também.", names().manager),
            2 => format!("Fuga 3 de 4. Um ficou lá em cima, e {} também.", names().manager),
            _ => format!("Fuga completa. Na segunda, {} vai estar lá.", names().manager),
        }
    }

    /// With Daniel on the floor.
    pub fn victory_summary(&self) -> String {
        let him = &names().manager;
        match self.escalation() {
            3 => format!("Vitória completa: os quatro soltos e {him} no chão."),
            _ => format!("Vitória! {him} caiu. Ninguém mais convoca ninguém."),
        }
    }

    /// One for each colleague, always in the same order.
    pub fn ending_line(&self, who: Who) -> String {
        let saved = self.is_saved(who);
        let news = match who {
            Who::Expenses => {
                if saved {
                    "despesa aprovada. 4 reais e 50."
                } else {
                    &format!("ainda em análise no {}.", names().expenses)
                }
            }
            Who::Meeting => {
                if saved {
                    "saiu da reunião sem se despedir."
                } else {
                    "ainda em reunião."
                }
            }
            Who::Contract => {
                if saved {
                    "contrato renovado. Leu as letras miúdas."
                } else {
                    "trancado, com o contrato vencido."
                }
            }
            Who::Deploy => {
                if saved {
                    "\"Nunca mais deploy na sexta.\""
                } else {
                    "ainda no laço."
                }
            }
        };
        format!("{}: {news}", names().coworkers[who.index()])
    }
}
