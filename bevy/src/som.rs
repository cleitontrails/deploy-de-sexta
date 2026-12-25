//! A placa de som. Quem mistura é o jogo (`rust/src/audio`), a 22050 Hz; aqui só se acerta a frequência.

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use nucleo::prelude as jogo;
use nucleo::prelude::rl::{Feed, set_sound_card};
use nucleo::prelude::{Audio, Ear, Office, Session};
use std::cell::RefCell;

thread_local! {
    /// Enquanto existe, toca. Fica na linha de execução que abriu a placa: nem toda placa deixa mudar.
    static PLAYING: RefCell<Option<Stream>> = const { RefCell::new(None) };
}

pub struct Sound {
    pub audio: Audio,
    volume: f32,
    ear: Ear,
}

impl Sound {
    /// `with_card` falso deixa o jogo mudo, para fotos e medições.
    pub fn new(with_card: bool) -> Sound {
        if with_card {
            set_sound_card(open)
        }
        Sound { audio: Audio::new(), volume: -1.0, ear: Ear { at: jogo::Vec3::ZERO, yaw: 0.0 } }
    }

    /// O que as regras pediram que se ouvisse.
    pub fn pass_cues(&mut self, s: &mut Session) {
        self.ear = Ear { at: s.office.eye(), yaw: s.office.player.yaw };
        let mut cues = std::mem::take(&mut s.office.cues);
        for cue in cues.drain(..) {
            self.audio.play(&cue, &s.office, self.ear)
        }
        // A lista vazia volta, com o espaço que já tem.
        s.office.cues = cues
    }

    pub fn set_volume(&mut self, volume: f32) {
        if volume != self.volume {
            self.volume = volume;
            self.audio.set_volume(volume)
        }
    }

    pub fn update(&mut self, o: &Office, delta: f32) {
        self.audio.update(o, self.ear, delta)
    }

    pub fn close() {
        PLAYING.take();
    }
}

fn open(rate: u32, feed: Feed) -> bool {
    match start(rate, feed) {
        Ok(stream) => {
            PLAYING.set(Some(stream));
            true
        }
        Err(why) => {
            eprintln!("deploy: sem som: {why}");
            false
        }
    }
}

fn start(rate: u32, feed: Feed) -> Result<Stream, Box<dyn std::error::Error>> {
    let device = cpal::default_host().default_output_device().ok_or("não achei uma saída de som")?;
    let config = device.default_output_config()?;
    let format = config.sample_format();
    let config: StreamConfig = config.into();
    let stream = match format {
        SampleFormat::F32 => play::<f32>(&device, config, rate, feed),
        SampleFormat::I16 => play::<i16>(&device, config, rate, feed),
        SampleFormat::I32 => play::<i32>(&device, config, rate, feed),
        SampleFormat::U16 => play::<u16>(&device, config, rate, feed),
        other => return Err(format!("a placa pede um formato que não conheço: {other}").into()),
    }?;
    stream.play()?;
    Ok(stream)
}

fn play<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    rate: u32,
    feed: Feed,
) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels);
    let mut stretch = Stretch::new(rate as f32 / config.sample_rate as f32, feed);
    let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
        for frame in out.chunks_mut(channels) {
            let [left, right] = stretch.next();
            // Em mais de duas caixas, só as da frente tocam; em uma, a média.
            for (i, sample) in frame.iter_mut().enumerate() {
                *sample = T::from_sample(match i {
                    0 if channels == 1 => (left + right) * 0.5,
                    0 => left,
                    1 => right,
                    _ => 0.0,
                })
            }
        }
    };
    device.build_output_stream(config, fill, |why| eprintln!("deploy: a placa de som parou: {why}"), None)
}

/// Pares de amostras do jogo, na frequência da placa.
struct Stretch {
    feed: Feed,
    /// Quantos pares do jogo passam a cada par da placa.
    step: f32,
    /// Entre o par `before` e o `after`.
    part: f32,
    before: [f32; 2],
    after: [f32; 2],
    ready: Vec<[i16; 2]>,
    used: usize,
}

impl Stretch {
    /// Uns 6 ms por vez.
    const BLOCK: usize = 128;

    fn new(step: f32, feed: Feed) -> Stretch {
        let ready = vec![[0; 2]; Stretch::BLOCK];
        Stretch { feed, step, part: 0.0, before: [0.0; 2], after: [0.0; 2], ready, used: Stretch::BLOCK }
    }

    fn pull(&mut self) -> [f32; 2] {
        if self.used == self.ready.len() {
            (self.feed)(self.ready.as_mut_ptr().cast(), self.ready.len() as u32);
            self.used = 0
        }
        self.used += 1;
        self.ready[self.used - 1].map(|sample| f32::from(sample) / 32768.0)
    }

    fn next(&mut self) -> [f32; 2] {
        self.part += self.step;
        while self.part >= 1.0 {
            self.part -= 1.0;
            self.before = self.after;
            self.after = self.pull()
        }
        std::array::from_fn(|i| self.before[i] + (self.after[i] - self.before[i]) * self.part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicU32, Ordering};

    static ASKED: AtomicU32 = AtomicU32::new(0);

    /// Uma rampa: cada par é um a mais que o anterior.
    extern "C" fn ramp(out: *mut c_void, frames: u32) {
        let first = ASKED.fetch_add(frames, Ordering::Relaxed);
        // SAFETY: `Stretch` dá lugar para `frames` pares.
        let out = unsafe { std::slice::from_raw_parts_mut(out.cast::<[i16; 2]>(), frames as usize) };
        for (i, pair) in out.iter_mut().enumerate() {
            *pair = [(first as i16) + i as i16; 2]
        }
    }

    #[test]
    fn a_ramp_is_still_a_ramp_at_another_rate() {
        let mut stretch = Stretch::new(22050.0 / 48000.0, ramp);
        let all: Vec<f32> = (0..4800).map(|_| stretch.next()[0] * 32768.0).collect();
        // Um décimo de segundo gasta um décimo de segundo do jogo.
        let asked = ASKED.load(Ordering::Relaxed);
        assert!((2205..2205 + 256).contains(&asked), "{asked}");
        for pair in all.windows(2).skip(8) {
            let step = pair[1] - pair[0];
            assert!((step - 22050.0 / 48000.0).abs() < 0.01, "um salto de {step}")
        }
    }
}
