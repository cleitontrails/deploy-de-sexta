//! The game's own pixel font: reads the BMFont table and lays out lines. No drawing here.

pub const FONT_WIDTH: f32 = 128.0;
/// Of the tile, which is larger than the picture.
pub const FONT_HEIGHT: f32 = 128.0;
pub const LINE_HEIGHT: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
pub struct Glyph {
    pub code: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub advance: f32,
}

#[derive(Clone)]
pub struct Font {
    pub glyphs: Vec<Glyph>,
}

impl Font {
    /// Takes the numbers of each `char id=.. x=.. y=.. width=.. height=.. xoffset=.. yoffset=.. xadvance=..`
    /// line. The font has no offsets.
    pub fn parse(table: &str) -> Font {
        let mut glyphs: Vec<Glyph> = Vec::new();
        let mut numbers: Vec<u32> = Vec::new();
        let mut reading = false;
        for c in table.chars() {
            let code: u32 = c as u32;
            if code == 10 {
                // Only the lines of characters have ten numbers.
                if numbers.len() == 10 {
                    glyphs.push(Glyph {
                        code: numbers[0],
                        x: (numbers[1] as f32),
                        y: (numbers[2] as f32),
                        width: (numbers[3] as f32),
                        height: (numbers[4] as f32),
                        advance: (numbers[7] as f32),
                    })
                }
                numbers.clear();
                reading = false;
            } else if code == 61 {
                numbers.push(0);
                reading = true;
            } else if reading && (48..=57).contains(&code) {
                let last = numbers.len() - 1;
                numbers[last] = numbers[last] * 10 + code - 48;
            } else {
                reading = false;
            }
        }
        Font { glyphs }
    }

    /// A character the font does not have shows as nothing.
    pub fn glyph(&self, code: u32) -> Option<Glyph> {
        self.glyphs.iter().find(|&&g| g.code == code).copied()
    }
}

/// One character in its place, in pixels from the top left corner of the text.
#[derive(Clone, Copy)]
pub struct Placed {
    pub glyph: Glyph,
    pub x: f32,
    pub y: f32,
}

#[derive(Default)]
pub struct Layout {
    pub letters: Vec<Placed>,
    pub width: f32,
    pub height: f32,
    /// How wide each line is, while they are being measured.
    ends: Vec<f32>,
}

impl Layout {
    fn end_line(&mut self, width: f32) {
        self.ends.push(width);
        self.width = self.width.max(width);
    }
}

impl Font {
    /// Breaks at new lines and, when `limit` is positive, between words.
    pub fn layout(&self, text: &str, limit: f32, centered: bool) -> Layout {
        let mut out = Layout::default();
        self.layout_into(text, limit, centered, &mut out);
        out
    }

    /// The same, over whatever `out` had.
    pub fn layout_into(&self, text: &str, limit: f32, centered: bool, out: &mut Layout) {
        out.letters.clear();
        out.ends.clear();
        out.width = 0.0;
        out.height = LINE_HEIGHT;
        let mut line_start = 0;
        let mut word_start = 0;
        let (mut x, mut y) = (0.0, 0.0);
        for c in text.chars() {
            if c == '\n' {
                out.end_line(x);
                line_start = out.letters.len();
                word_start = line_start;
                x = 0.0;
                y += LINE_HEIGHT;
                continue;
            }
            let Some(glyph) = self.glyph(c as u32) else { continue };
            out.letters.push(Placed { glyph, x, y });
            x += glyph.advance;
            if c == ' ' {
                word_start = out.letters.len();
            } else if limit > 0.0 && x > limit && word_start > line_start {
                // The whole word goes down.
                let shift = out.letters[word_start].x;
                out.end_line(shift);
                y += LINE_HEIGHT;
                for l in &mut out.letters[word_start..] {
                    l.x -= shift;
                    l.y = y;
                }
                x -= shift;
                line_start = word_start;
            }
        }
        out.end_line(x);
        out.height = y + LINE_HEIGHT;
        if centered {
            for l in &mut out.letters {
                l.x += ((out.width - out.ends[(l.y / LINE_HEIGHT) as usize]) * 0.5).floor();
            }
        }
    }
}

/// Onde cada linha começa, a partir da esquerda do texto, e a largura dela.
pub fn text_lines(layout: &Layout, centered: bool) -> impl Iterator<Item = (f32, f32)> {
    layout.ends.iter().map(move |end| (if centered { ((layout.width - end) * 0.5).floor() } else { 0.0 }, *end))
}
