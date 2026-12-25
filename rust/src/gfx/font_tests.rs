use crate::prelude::*;

pub const TABLE: &str = "info face=\"DeployPixel\" size=12 bold=0
chars count=3
char id=32 x=0 y=0 width=3 height=12 xoffset=0 yoffset=0 xadvance=4 page=0 chnl=15
char id=65 x=8 y=0 width=5 height=12 xoffset=0 yoffset=0 xadvance=6 page=0 chnl=15
char id=227 x=16 y=13 width=5 height=12 xoffset=0 yoffset=0 xadvance=6 page=0 chnl=15
";

#[test]
fn the_font_table_is_read_accents_included() {
    let f = Font::parse(TABLE);
    assert!(f.glyphs.len() == 3);
    assert!(f.glyph(227) == Some(Glyph { code: 227, x: 16.0, y: 13.0, width: 5.0, height: 12.0, advance: 6.0 }));
    assert!(f.glyph(66).is_none());
}

/// A message in the middle of the fight hid how many staples were left.
#[test]
fn the_phone_covers_neither_the_staples_nor_the_way_to_the_box() {
    let f = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let phone = phone_panel(1.0);
    let boxes = ShowdownTuning::default().magazine as f32 * 9.0;
    let end = STAPLES_LEFT + f.layout("Grampos", 0.0, false).width + 5.0 + boxes;
    assert!(end < phone.x, "{end}");
    let (middle, limit) = staples_hint_place(1.0);
    assert!(middle - limit * 0.5 >= 0.0 && middle + limit * 0.5 < phone.x);
    // In one line, or it would run into the staples.
    let hint = f.layout("Caixa de grampos: 48 m à esquerda", limit, true);
    assert!(hint.height == LINE_HEIGHT && f.layout("Sem grampos: as caixas já voltam.", limit, true).height == LINE_HEIGHT);
    assert!(160.0 + hint.height <= STAPLES_TOP);
}

#[test]
fn lines_break_between_words_and_are_centred() {
    let f = Font::parse(TABLE);
    let one = f.layout("AA Aã", 0.0, false);
    assert!(one.width == 28.0 && one.height == 12.0);
    let two = f.layout("AA Aã", 20.0, false);
    assert!(two.height == 24.0 && two.letters[3].x == 0.0 && two.letters[3].y == 12.0);
    let centred = f.layout("AAAA\nA", 0.0, true);
    assert!(centred.letters[4].x == 9.0);
}
