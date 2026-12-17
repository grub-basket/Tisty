use std::sync::LazyLock;

use crate::platform::{Chimes, Current};

const RATE: u32 = 44_100;
const RISE: f64 = 0.012;
const HUSH: f64 = 0.0001;
const STOP: f64 = 0.02;

pub(crate) struct Shape {
    pub hz: &'static [f64],
    pub apart: f64,
    pub tail: f64,
    pub peak: f64,
}

// The same notes as `app/src/chime.ts`, so a tone sounds alike from the window and from here.
pub(crate) fn shape(tone: &str) -> Option<Shape> {
    match tone {
        "filed" => Some(Shape {
            hz: &[523.25, 659.25, 783.99],
            apart: 0.05,
            tail: 0.42,
            peak: 0.045,
        }),
        "done" => Some(Shape {
            hz: &[523.25, 659.25, 783.99, 1046.5],
            apart: 0.07,
            tail: 0.55,
            peak: 0.05,
        }),
        "due" => Some(Shape {
            hz: &[660.0, 880.0, 1100.0],
            apart: 0.12,
            tail: 0.12,
            peak: 0.09,
        }),
        _ => None,
    }
}

fn level(shape: &Shape, since: f64) -> f64 {
    if since < 0.0 || since > shape.tail + STOP {
        return 0.0;
    }
    if since < RISE {
        return shape.peak * since / RISE;
    }
    if since >= shape.tail {
        return HUSH;
    }
    shape.peak * (HUSH / shape.peak).powf((since - RISE) / (shape.tail - RISE))
}

pub(crate) fn samples(shape: &Shape) -> Vec<i16> {
    let last = (shape.hz.len().saturating_sub(1)) as f64 * shape.apart;
    let whole = ((last + shape.tail + STOP) * f64::from(RATE)).ceil() as usize;
    (0..whole)
        .map(|at| {
            let now = at as f64 / f64::from(RATE);
            let sum: f64 = shape
                .hz
                .iter()
                .enumerate()
                .map(|(step, hz)| {
                    let since = now - step as f64 * shape.apart;
                    level(shape, since) * (std::f64::consts::TAU * hz * since).sin()
                })
                .sum();
            (sum.clamp(-1.0, 1.0) * f64::from(i16::MAX)).round() as i16
        })
        .collect()
}

pub(crate) fn wave(tone: &str) -> Option<Vec<u8>> {
    let sound = samples(&shape(tone)?);
    let data = u32::try_from(sound.len() * 2).ok()?;
    let mut out = Vec::with_capacity(44 + sound.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for one in sound {
        out.extend_from_slice(&one.to_le_bytes());
    }
    Some(out)
}

struct Waves {
    filed: Vec<u8>,
    done: Vec<u8>,
    due: Vec<u8>,
}

static WAVES: LazyLock<Option<Waves>> = LazyLock::new(|| {
    Some(Waves {
        filed: wave("filed")?,
        done: wave("done")?,
        due: wave("due")?,
    })
});

fn waved(tone: &str) -> Option<&'static [u8]> {
    let waves = WAVES.as_ref()?;
    match tone {
        "filed" => Some(&waves.filed),
        "done" => Some(&waves.done),
        "due" => Some(&waves.due),
        _ => None,
    }
}

impl Chimes for Current {
    fn ready(&self) {
        LazyLock::force(&WAVES);
    }

    fn rang(&self, tone: &str) -> bool {
        waved(tone).is_some_and(played)
    }
}

// The bytes are static, so they outlive the asynchronous play that reads them.
#[allow(unsafe_code)]
fn played(bytes: &'static [u8]) -> bool {
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    use windows::core::PCWSTR;

    unsafe {
        PlaySoundW(
            PCWSTR(bytes.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        )
    }
    .as_bool()
}

#[cfg(test)]
#[path = "chimes_test.rs"]
mod tests;
