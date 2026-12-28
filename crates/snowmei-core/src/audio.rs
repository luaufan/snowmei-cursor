//! Short procedural sound effects, stored as mono PCM in the shared v2 cache.
use crate::{config::atomic_write, rig::smooth};
use std::f64::consts::TAU;
use std::io;
use std::path::{Path, PathBuf};

pub const SAMPLE_RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    Meow,
    Swat,
    Purr,
    Tumble,
    Roll,
    Yawn,
}

impl Sound {
    pub const ALL: [Self; 6] = [
        Self::Meow,
        Self::Swat,
        Self::Purr,
        Self::Tumble,
        Self::Roll,
        Self::Yawn,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Meow => "meow",
            Self::Swat => "swat",
            Self::Purr => "purr",
            Self::Tumble => "tumble",
            Self::Roll => "roll",
            Self::Yawn => "yawn",
        }
    }

    pub fn min_gap(self) -> f64 {
        match self {
            Self::Meow | Self::Roll => 0.25,
            Self::Swat => 0.08,
            Self::Purr => 1.2,
            Self::Tumble => 0.6,
            Self::Yawn => 0.8,
        }
    }

    pub fn cache(self, dir: &Path) -> io::Result<PathBuf> {
        let path = dir.join("sounds").join(format!("v2-{}.wav", self.name()));
        if !path.is_file() {
            atomic_write(&path, &self.wav())?;
        }
        Ok(path)
    }

    pub fn wav(self) -> Vec<u8> {
        use Sound::*;
        let (duration, attack, release) = match self {
            Meow => (0.40, 0.13, 0.72),
            Swat => (0.085, 0.10, 0.82),
            Purr => (1.45, 0.16, 0.29),
            Tumble => (0.46, 0.25, 0.68),
            Roll => (0.16, 0.30, 0.60),
            Yawn => (0.58, 0.32, 0.68),
        };
        let n = (f64::from(SAMPLE_RATE) * duration) as u32;
        let data_len = n * 2;
        let mut out = Vec::with_capacity(44 + data_len as usize);
        out.extend(b"RIFF");
        out.extend((36 + data_len).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16_u32.to_le_bytes());
        out.extend(1_u16.to_le_bytes()); // PCM
        out.extend(1_u16.to_le_bytes()); // mono
        out.extend(SAMPLE_RATE.to_le_bytes());
        out.extend((SAMPLE_RATE * 2).to_le_bytes());
        out.extend(2_u16.to_le_bytes());
        out.extend(16_u16.to_le_bytes());
        out.extend(b"data");
        out.extend(data_len.to_le_bytes());

        let mut phase: f64 = 0.0;
        let mut noise = 0.0;
        let mut rng = PythonNoise::new(if self == Swat { 42 } else { 43 });
        for i in 0..n {
            let t = f64::from(i) / f64::from(SAMPLE_RATE);
            let u = f64::from(i) / f64::from(n - 1);
            let breath = (TAU * 1.45 * t).sin();
            let freq = match self {
                Meow => {
                    420.0 + 260.0 * smooth(u / 0.26) - 275.0 * smooth((u - 0.26) / 0.74)
                        + 7.0 * (TAU * 2.5 * u).sin()
                }
                Swat => 165.0 - 65.0 * u,
                Purr => 27.0 + 1.2 * breath,
                Tumble => 290.0 - 145.0 * smooth(u) + 28.0 * (2.0 * TAU * u).sin(),
                Roll => 195.0 + 105.0 * smooth(u),
                Yawn => 450.0 + 70.0 * smooth(u / 0.27) - 255.0 * smooth((u - 0.22) / 0.78),
            };
            phase += TAU * freq / f64::from(SAMPLE_RATE);
            let h = |n: f64| (n * phase).sin();
            let (tone, gain) = match self {
                Meow => (h(1.0) + (0.20 - 0.10 * u) * h(2.0) + 0.06 * h(3.0), 0.27),
                Swat => {
                    noise += (0.15 - 0.09 * u) * (rng.bipolar() - noise);
                    (0.27 * (h(1.0) * (-4.0 * u).exp()) + 0.14 * noise, 1.0)
                }
                Purr => (
                    (0.43 * h(1.0) + 0.29 * h(2.0) + 0.16 * h(3.0) + 0.08 * h(5.0) + 0.04 * h(7.0))
                        * (0.86 + 0.14 * breath),
                    0.25,
                ),
                Tumble => (
                    (h(1.0) + 0.16 * h(2.0)) * (0.68 - 0.32 * (2.0 * TAU * u).cos()),
                    0.23,
                ),
                Roll => (
                    (h(1.0) + 0.12 * h(2.0)) * (0.86 + 0.14 * (3.0 * TAU * u).sin()),
                    0.15,
                ),
                Yawn => {
                    noise += 0.11 * (rng.bipolar() - noise);
                    let tone = h(1.0) + 0.16 * (1.0 - u) * h(2.0);
                    (0.19 * tone + (0.025 + 0.10 * u) * noise, 1.0)
                }
            };
            let envelope = smooth(u / attack) * smooth((1.0 - u) / release);
            let sample = (tone * envelope * gain * 32767.0).round_ties_even() as i16;
            out.extend(sample.to_le_bytes());
        }
        out
    }
}

/// Match Python's seeded MT19937 noise so the shared v2 WAVs are reproducible.
struct PythonNoise {
    words: [u32; 624],
    index: usize,
}

impl PythonNoise {
    fn new(seed: u32) -> Self {
        let mut words = [0_u32; 624];
        words[0] = 19_650_218;
        for i in 1..624 {
            words[i] = (words[i - 1] ^ (words[i - 1] >> 30))
                .wrapping_mul(1_812_433_253)
                .wrapping_add(i as u32);
        }
        let mut i = 1;
        for _ in 0..624 {
            words[i] = (words[i] ^ (words[i - 1] ^ (words[i - 1] >> 30)).wrapping_mul(1_664_525))
                .wrapping_add(seed);
            i += 1;
            if i == 624 {
                words[0] = words[623];
                i = 1;
            }
        }
        for _ in 0..623 {
            words[i] = (words[i]
                ^ (words[i - 1] ^ (words[i - 1] >> 30)).wrapping_mul(1_566_083_941))
            .wrapping_sub(i as u32);
            i += 1;
            if i == 624 {
                words[0] = words[623];
                i = 1;
            }
        }
        words[0] = 0x8000_0000;
        Self { words, index: 624 }
    }

    fn next_word(&mut self) -> u32 {
        if self.index == 624 {
            for i in 0..624 {
                let pair =
                    (self.words[i] & 0x8000_0000) | (self.words[(i + 1) % 624] & 0x7fff_ffff);
                self.words[i] =
                    self.words[(i + 397) % 624] ^ (pair >> 1) ^ ((pair & 1) * 0x9908_b0df);
            }
            self.index = 0;
        }
        let mut v = self.words[self.index];
        self.index += 1;
        v ^= v >> 11;
        v ^= (v << 7) & 0x9d2c_5680;
        v ^= (v << 15) & 0xefc6_0000;
        v ^ (v >> 18)
    }

    fn bipolar(&mut self) -> f64 {
        let high = f64::from(self.next_word() >> 5);
        let low = f64::from(self.next_word() >> 6);
        -1.0 + 2.0 * ((high * 67_108_864.0 + low) / 9_007_199_254_740_992.0)
    }
}
