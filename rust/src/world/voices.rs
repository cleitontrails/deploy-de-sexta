//! The lines recorded in English, which `sounds/generate_voices.py` makes. The subtitle stays the one of the
//! script; a line without a recording is murmured.

use crate::prelude::*;

macro_rules! takes {
    ($moment:literal: $($i:literal)*) => {
        &[$(include_bytes!(concat!("../../sounds/voices/", $moment, "_", $i, ".wav")).as_slice()),*]
    };
}

/// Lines of the file that the game still does not use.
const LEO_ITEMS: Pool = Pool(0, "Itens");

/// The recordings of each moment, in the order of the lines in the file.
pub const TAKES: &[(Pool, &[&[u8]])] = &[
    (LEO_START, takes!("leo_start": 0 1 2 3)),
    (LEO_EXPLORES, takes!("leo_explores": 0 1 2 3 4)),
    (LEO_IN_THE_DARK, takes!("leo_dark": 0 1 2)),
    (LEO_AFRAID, takes!("leo_afraid": 0 1 2 3 4)),
    (LEO_HIDDEN, takes!("leo_hidden": 0 1 2)),
    (LEO_ESCAPED, takes!("leo_escaped": 0 1)),
    (LEO_ITEMS, takes!("leo_items": 0 1 2 3 4)),
    (LEO_FIGHT, takes!("leo_fight": 0 1 2 3 4 5)),
    (HE_ARRIVES, takes!("daniel_arrives": 0 1 2)),
    (HE_ROAMS, takes!("daniel_roams": 0 1 2 3 4 5)),
    (HE_SPOTS, takes!("daniel_spots": 0 1 2)),
    (HE_CHASES, takes!("daniel_chases": 0 1 2 3)),
    (HE_SEARCHES, takes!("daniel_searches": 0 1 2)),
    (HE_KNOCKS, takes!("daniel_knocks": 0 1)),
    (HE_CATCHES, takes!("daniel_catches": 0 1 2)),
    (HE_FIGHTS, takes!("daniel_fights": 0 1 2)),
    (HE_FALLS, takes!("daniel_falls": 0 1)),
    (HE_TAKES_NOTES, takes!("daniel_notes": 0)),
    (HE_HATES_REWORK, takes!("daniel_rework": 0)),
];

/// The recording of what somebody says, found by the words of the subtitle.
pub fn recording_of(who: Speaker, text: &str) -> Option<Clip> {
    let character = match who {
        Speaker::Leo => 0,
        Speaker::Daniel => 1,
    };
    let file = TAKES
        .iter()
        .filter(|(pool, _)| pool.0 == character)
        .find_map(|(pool, takes)| takes.get(lines_of(*pool).iter().position(|line| line == text)?))?;
    Clip::parse(file)
}

/// How long the subtitle stays: enough to read it, and never gone before the voice is.
pub fn line_seconds(who: Speaker, text: &str) -> f32 {
    let heard = recording_of(who, text).map_or(0.0, |clip| clip.len() as f32 / SAMPLE_RATE as f32 + 0.2);
    reading_seconds(text).max(heard)
}
