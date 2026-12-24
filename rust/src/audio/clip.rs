//! A recording inside the program. Nothing is decoded ahead: each sample is read when it plays, so
//! that only what is being heard takes memory.

/// Samples per second of all the files, and of the mixer.
pub const SAMPLE_RATE: usize = 22050;

/// 16-bit mono samples, as they are in the file.
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    data: &'static [u8],
    pub loops: bool,
}

fn word_at(data: &[u8], at: usize) -> Option<usize> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize)
}

impl Clip {
    /// 16-bit mono WAV, as all the sounds of the game are. None for anything else.
    pub fn parse(file: &'static [u8]) -> Option<Clip> {
        let mut clip = Clip { data: &[], loops: false };
        let mut known = false;
        let mut at = 12;
        if file.get(0..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
            return None;
        }
        while at + 8 <= file.len() {
            let size = word_at(file, at + 4)?;
            let body = file.get(at + 8..at + 8 + size)?;
            match &file[at..at + 4] {
                // Plain samples and one channel, the rate of all the files, 16 bits.
                b"fmt " => {
                    known =
                        word_at(body, 0)? == 0x0001_0001 && word_at(body, 4)? == SAMPLE_RATE && word_at(body, 12)? >> 16 == 16;
                }
                b"data" => clip.data = body,
                b"smpl" => clip.loops = word_at(body, 28).is_some_and(|count| count > 0),
                _ => {}
            }
            at += 8 + size + size % 2;
        }
        (known && clip.len() > 0).then_some(clip)
    }

    /// In the place of a recording that cannot be read.
    pub const SILENCE: Clip = Clip { data: &[], loops: false };

    /// How many samples it has.
    pub fn len(&self) -> usize {
        self.data.len() / 2
    }

    /// From -1 to 1; silence after the end.
    pub fn sample(&self, i: usize) -> f32 {
        match self.data.get(i * 2..i * 2 + 2) {
            Some(b) => f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0,
            None => 0.0,
        }
    }
}
