//! Adds up what is playing. Pure arithmetic: whoever has a sound card asks it for samples.

use super::{CLEAR_CUTOFF, Clip, Echo, SAMPLE_RATE, Shelf, ShelfMemory};

/// How a sound reaches each ear at this moment.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Reaching {
    pub left: f32,
    pub right: f32,
    /// 0..1, how much of the treble is gone.
    pub dull: f32,
    /// Behind a wall: the treble goes from much lower on.
    pub walled: bool,
}

struct Voice {
    clip: Clip,
    /// Whether the room answers it. What plays inside the player's head has no echo.
    in_room: bool,
    playing: bool,
    /// In samples of the recording.
    at: f64,
    pitch: f64,
    now: Reaching,
    wanted: Reaching,
    memory: ShelfMemory,
}

/// The echo is forgotten this long after the last sound that fed it.
const TAIL: usize = SAMPLE_RATE * 2;

pub struct Mixer {
    voices: Vec<Voice>,
    shelves: [Shelf; 2],
    echoes: [Echo; 2],
    /// Samples of echo still to be heard.
    tail: usize,
    pub volume: f32,
    /// Everything holds where it is.
    pub is_paused: bool,
    /// What goes into the echo in this round.
    room: Vec<[f32; 2]>,
    sum: Vec<[f32; 2]>,
}

impl Mixer {
    /// One voice for each sound: the recording and whether it is in the room.
    pub fn new(sounds: impl Iterator<Item = (Clip, bool)>, walled_cutoff: f32) -> Mixer {
        let voices = sounds.map(|(clip, in_room)| Voice {
            clip,
            in_room,
            playing: false,
            at: 0.0,
            pitch: 1.0,
            now: Reaching::default(),
            wanted: Reaching::default(),
            memory: ShelfMemory::default(),
        });
        Mixer {
            voices: voices.collect(),
            shelves: [Shelf::new(CLEAR_CUTOFF), Shelf::new(walled_cutoff)],
            echoes: Default::default(),
            tail: 0,
            volume: 1.0,
            is_paused: false,
            room: Vec::new(),
            sum: Vec::new(),
        }
    }

    /// From the beginning, already as it reaches the ear.
    pub fn start(&mut self, id: usize, pitch: f32, how: Reaching) {
        let v = &mut self.voices[id];
        (v.playing, v.at, v.pitch) = (true, 0.0, f64::from(pitch));
        (v.now, v.wanted, v.memory) = (how, how, ShelfMemory::default());
    }

    /// Another recording for the same sound, which stops.
    pub fn load(&mut self, id: usize, clip: Clip) {
        (self.voices[id].clip, self.voices[id].playing) = (clip, false);
    }

    pub fn stop(&mut self, id: usize) {
        self.voices[id].playing = false;
    }

    /// The echo does not count.
    pub fn is_playing(&self, id: usize) -> bool {
        self.voices[id].playing
    }

    pub fn adjust(&mut self, id: usize, how: Reaching) {
        self.voices[id].wanted = how;
    }

    /// Silences everything but one, echo included.
    pub fn clear(&mut self, except: usize) {
        for (id, v) in self.voices.iter_mut().enumerate() {
            v.playing &= id == except;
        }
        self.tail = 0;
        self.echoes.iter_mut().for_each(Echo::hush);
    }

    /// Fills the pairs of left and right with what comes next.
    pub fn render(&mut self, out: &mut [i16]) {
        let count = out.len() / 2;
        if self.is_paused || (self.tail == 0 && self.voices.iter().all(|v| !v.playing)) {
            out.fill(0);
            return;
        }
        self.sum.clear();
        self.sum.resize(count, [0.0; 2]);
        self.room.clear();
        self.room.resize(count, [0.0; 2]);
        for v in self.voices.iter_mut().filter(|v| v.playing) {
            if v.is_silent() {
                v.skip(count);
                continue;
            }
            if v.in_room {
                self.tail = TAIL;
            }
            v.render(&self.shelves, if v.in_room { &mut self.room } else { &mut self.sum });
        }
        let echoing = self.tail > 0;
        for ((pair, dry), room) in out.as_chunks_mut::<2>().0.iter_mut().zip(&self.sum).zip(&self.room) {
            for side in 0..2 {
                let echo = if echoing { self.echoes[side].pass(room[side]) } else { 0.0 };
                pair[side] = ((dry[side] + room[side] + echo) * self.volume * 32767.0) as i16;
            }
        }
        if echoing {
            self.tail = self.tail.saturating_sub(count);
            if self.tail == 0 {
                self.echoes.iter_mut().for_each(Echo::hush);
            }
        }
    }
}

impl Voice {
    fn is_silent(&self) -> bool {
        [self.now.left, self.now.right, self.wanted.left, self.wanted.right].iter().all(|gain| *gain < 0.0001)
    }

    /// Goes on without being heard.
    fn skip(&mut self, count: usize) {
        self.now = self.wanted;
        self.advance(self.pitch * count as f64);
    }

    fn advance(&mut self, by: f64) {
        let length = self.clip.len() as f64;
        self.at += by;
        if self.at >= length {
            self.playing = self.clip.loops;
            self.at %= length;
        }
    }

    fn render(&mut self, shelves: &[Shelf; 2], out: &mut [[f32; 2]]) {
        let shelf = shelves[usize::from(self.wanted.walled)];
        // The volumes slide during the round, so that a step in them is not heard.
        let part = 1.0 / out.len() as f32;
        let slide = |from: f32, to: f32| (to - from) * part;
        let steps = [
            slide(self.now.left, self.wanted.left),
            slide(self.now.right, self.wanted.right),
            slide(self.now.dull, self.wanted.dull),
        ];
        for pair in out {
            let i = self.at as usize;
            let next = if i + 1 < self.clip.len() || !self.clip.loops { i + 1 } else { 0 };
            let part = (self.at - i as f64) as f32;
            let clear = self.clip.sample(i) * (1.0 - part) + self.clip.sample(next) * part;
            let dull = shelf.pass(&mut self.memory, clear);
            let heard = clear + (dull - clear) * self.now.dull;
            pair[0] += heard * self.now.left;
            pair[1] += heard * self.now.right;
            self.now.left += steps[0];
            self.now.right += steps[1];
            self.now.dull += steps[2];
            self.advance(self.pitch);
            if !self.playing {
                break;
            }
        }
        self.now = self.wanted;
    }
}
