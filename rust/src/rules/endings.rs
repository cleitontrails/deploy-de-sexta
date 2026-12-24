//! What the last screen says, by who left.

use crate::prelude::*;

pub const HEADINGS: [&str; 4] = ["VOCÊS SAÍRAM", "MAIS UM A SALVO", "QUASE TODOS", "NINGUÉM FICOU"];

impl Roster {
    pub fn heading(&self) -> String {
        HEADINGS[self.escalation()].to_string()
    }

    pub fn summary(&self) -> String {
        match self.escalation() {
            0 => "Final 1 de 4. Três ficaram lá em cima.".to_string(),
            1 => "Final 2 de 4. Dois ficaram lá em cima.".to_string(),
            2 => "Final 3 de 4. Um ficou lá em cima.".to_string(),
            _ => format!("Final completo. Na segunda, ninguém deu bom dia ao {}.", names().manager),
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
