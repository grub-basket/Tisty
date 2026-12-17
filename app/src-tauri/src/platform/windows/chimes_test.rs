use super::{samples, shape, wave};

const RATE: usize = 44_100;

#[test]
fn every_tone_the_window_knows_has_a_shape() {
    for tone in ["filed", "done", "due"] {
        assert!(shape(tone).is_some(), "{tone}");
    }
    assert!(shape("explosion").is_none());
    assert!(wave("explosion").is_none());
}

#[test]
fn a_wave_is_a_plain_pcm_file_windows_can_play() {
    let bytes = wave("done").unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(u16::from_le_bytes([bytes[20], bytes[21]]), 1, "PCM");
    assert_eq!(u16::from_le_bytes([bytes[22], bytes[23]]), 1, "mono");
    assert_eq!(
        u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
        44_100
    );
    assert_eq!(u16::from_le_bytes([bytes[34], bytes[35]]), 16, "16 bits");
    assert_eq!(&bytes[36..40], b"data");
    let data = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 44 + data);
    let riff = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    assert_eq!(riff, bytes.len() - 8);
}

#[test]
fn a_tone_lasts_as_long_as_in_the_window() {
    let done = samples(&shape("done").unwrap());
    let seconds = done.len() as f64 / RATE as f64;
    assert!(
        (seconds - (3.0 * 0.07 + 0.55 + 0.02)).abs() < 0.001,
        "{seconds}"
    );
    let due = samples(&shape("due").unwrap());
    let seconds = due.len() as f64 / RATE as f64;
    assert!(
        (seconds - (2.0 * 0.12 + 0.12 + 0.02)).abs() < 0.001,
        "{seconds}"
    );
}

#[test]
fn a_tone_starts_silent_and_stays_soft() {
    for tone in ["filed", "done", "due"] {
        let one = shape(tone).unwrap();
        let sound = samples(&one);
        assert_eq!(sound[0], 0, "{tone} starts from silence");
        let loudest = sound.iter().map(|one| i32::from(*one).abs()).max().unwrap();
        let ceiling = one.peak * one.hz.len() as f64 * f64::from(i16::MAX);
        assert!(loudest > 0, "{tone} is heard");
        assert!(
            f64::from(loudest) <= ceiling + 1.0,
            "{tone} never passes its notes' sum"
        );
        let end = sound.iter().rev().take(RATE / 100);
        assert!(
            end.map(|one| i32::from(*one).abs()).max().unwrap() < 50,
            "{tone} ends faded"
        );
    }
}
