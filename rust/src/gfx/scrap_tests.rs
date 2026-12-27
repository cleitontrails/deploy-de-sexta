//! O que se anota à mão: tudo o que as pistas dizem tem de poder ser escrito.

use super::pen::{Face, Letters};
use super::scrap::*;
use crate::prelude::*;

/// Um sinal que a letra não tem some sem aviso, e "1/3" vira "13".
#[test]
fn scrap_every_sign_of_the_clues_can_be_written() {
    let letters = Letters::read().unwrap();
    let mut all = Vec::new();
    for seed in 1..12 {
        let mut o = quiet_office(seed);
        for job in JOBS {
            all.extend(o.briefing_text(job).1.into_iter().map(|hint| hint.to_string()));
        }
        for clue in CLUES {
            let (title, lines) = clue_text(clue, &o.puzzles.solutions);
            all.push(title.to_string());
            all.extend(lines);
            o.puzzles.read_clue(clue);
            all.extend(o.clue_card(clue.job()).into_iter().flat_map(|card| [card.heading, card.text]))
        }
    }
    for text in all {
        let missing = |sign: &char| !sign.is_whitespace() && !letters.has(Face::Hand, *sign);
        assert_eq!(legible(&text).chars().find(missing), None, "{text}")
    }
}

#[test]
fn scrap_an_answer_is_only_numbers_and_gaps() {
    assert!(matches!(Said::of("5 7 _ _".into()), Said::Answer(_)));
    assert!(matches!(Said::of("Primeira: alavanca 2".into()), Said::Text(_)))
}
