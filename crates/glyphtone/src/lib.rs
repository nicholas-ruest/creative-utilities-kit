#![forbid(unsafe_code)]
//! Deterministic text-to-melody composition and dependency-free PCM WAV rendering.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

const MAX_WAV_DATA_BYTES: usize = u32::MAX as usize - 36;

/// The musical scale used to map alphanumeric characters to notes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scale {
    MajorPentatonic,
    MinorPentatonic,
    Major,
    NaturalMinor,
}

impl Scale {
    fn intervals(self) -> &'static [u8] {
        match self {
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::MajorPentatonic => "major-pentatonic",
            Self::MinorPentatonic => "minor-pentatonic",
            Self::Major => "major",
            Self::NaturalMinor => "natural-minor",
        }
    }
}

impl Display for Scale {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Scale {
    type Err = ParseChoiceError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "major-pentatonic" | "pentatonic-major" => Ok(Self::MajorPentatonic),
            "minor-pentatonic" | "pentatonic-minor" => Ok(Self::MinorPentatonic),
            "major" => Ok(Self::Major),
            "natural-minor" | "minor" => Ok(Self::NaturalMinor),
            _ => Err(ParseChoiceError::new(
                "scale",
                value,
                "major-pentatonic, minor-pentatonic, major, natural-minor",
            )),
        }
    }
}

/// The oscillator used to synthesize each note.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Waveform {
    Sine,
    Triangle,
    SoftSquare,
}

impl Waveform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sine => "sine",
            Self::Triangle => "triangle",
            Self::SoftSquare => "soft-square",
        }
    }

    fn sample(self, phase: f32) -> f32 {
        let sine = phase.sin();
        match self {
            Self::Sine => sine,
            Self::Triangle => (2.0 / std::f32::consts::PI) * sine.asin(),
            Self::SoftSquare => (2.2 * sine).tanh() / 2.2_f32.tanh(),
        }
    }
}

impl Display for Waveform {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Waveform {
    type Err = ParseChoiceError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "sine" => Ok(Self::Sine),
            "triangle" => Ok(Self::Triangle),
            "soft-square" => Ok(Self::SoftSquare),
            _ => Err(ParseChoiceError::new(
                "waveform",
                value,
                "sine, triangle, soft-square",
            )),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseChoiceError {
    message: String,
}

impl ParseChoiceError {
    fn new(kind: &str, value: &str, choices: &str) -> Self {
        Self {
            message: format!("unknown {kind} '{value}'; expected one of: {choices}"),
        }
    }
}

impl Display for ParseChoiceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for ParseChoiceError {}

/// Composition and rendering settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// Root pitch class where C is 0 and B is 11.
    pub root: u8,
    /// Scientific pitch octave; 4 means the octave beginning at middle C.
    pub octave: u8,
    pub scale: Scale,
    pub waveform: Waveform,
    pub bpm: u16,
    pub note_beats: f32,
    pub sample_rate: u32,
    pub gain: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            root: 0,
            octave: 4,
            scale: Scale::MajorPentatonic,
            waveform: Waveform::Sine,
            bpm: 96,
            note_beats: 0.5,
            sample_rate: 44_100,
            gain: 0.72,
        }
    }
}

impl Config {
    pub fn validate(self) -> Result<Self, GlyphtoneError> {
        if self.root > 11 {
            return Err(GlyphtoneError::InvalidConfig(
                "root pitch class must be between 0 and 11".into(),
            ));
        }
        if !(2..=6).contains(&self.octave) {
            return Err(GlyphtoneError::InvalidConfig(
                "octave must be between 2 and 6".into(),
            ));
        }
        if !(30..=300).contains(&self.bpm) {
            return Err(GlyphtoneError::InvalidConfig(
                "bpm must be between 30 and 300".into(),
            ));
        }
        if !self.note_beats.is_finite() || !(0.125..=4.0).contains(&self.note_beats) {
            return Err(GlyphtoneError::InvalidConfig(
                "note beats must be between 0.125 and 4".into(),
            ));
        }
        if !(8_000..=192_000).contains(&self.sample_rate) {
            return Err(GlyphtoneError::InvalidConfig(
                "sample rate must be between 8000 and 192000".into(),
            ));
        }
        if !self.gain.is_finite() || !(0.01..=1.0).contains(&self.gain) {
            return Err(GlyphtoneError::InvalidConfig(
                "gain must be between 0.01 and 1".into(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub source: char,
    pub midi_note: Option<u8>,
    pub beats: f32,
    pub accent: f32,
}

impl Event {
    pub fn frequency_hz(self) -> Option<f32> {
        self.midi_note
            .map(|note| 440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Composition {
    pub events: Vec<Event>,
}

impl Composition {
    pub fn note_count(&self) -> usize {
        self.events
            .iter()
            .filter(|event| event.midi_note.is_some())
            .count()
    }

    pub fn rest_count(&self) -> usize {
        self.events.len() - self.note_count()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderedWav {
    pub bytes: Vec<u8>,
    pub sample_count: u32,
    pub duration_seconds: f64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GlyphtoneError {
    EmptyText,
    InvalidConfig(String),
    OutputTooLarge,
}

impl Display for GlyphtoneError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyText => formatter.write_str("text must contain at least one character"),
            Self::InvalidConfig(message) => formatter.write_str(message),
            Self::OutputTooLarge => formatter.write_str("rendered WAV exceeds the PCM file limit"),
        }
    }
}

impl Error for GlyphtoneError {}

/// Parse a root note such as `C`, `F#`, or `Bb` into a pitch class.
pub fn parse_root(value: &str) -> Result<u8, ParseChoiceError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "C" | "B#" => Ok(0),
        "C#" | "DB" => Ok(1),
        "D" => Ok(2),
        "D#" | "EB" => Ok(3),
        "E" | "FB" => Ok(4),
        "F" | "E#" => Ok(5),
        "F#" | "GB" => Ok(6),
        "G" => Ok(7),
        "G#" | "AB" => Ok(8),
        "A" => Ok(9),
        "A#" | "BB" => Ok(10),
        "B" | "CB" => Ok(11),
        _ => Err(ParseChoiceError::new(
            "root note",
            value,
            "C, C#/Db, D, D#/Eb, E, F, F#/Gb, G, G#/Ab, A, A#/Bb, B",
        )),
    }
}

/// Convert text into a deterministic sequence. Alphanumeric characters become notes,
/// whitespace becomes a full rest, and punctuation becomes a half rest.
pub fn compose(text: &str, config: Config) -> Result<Composition, GlyphtoneError> {
    let config = config.validate()?;
    if text.is_empty() {
        return Err(GlyphtoneError::EmptyText);
    }

    let intervals = config.scale.intervals();
    let base_midi = 12_u16 * (u16::from(config.octave) + 1) + u16::from(config.root);
    let events = text
        .chars()
        .map(|source| {
            if source.is_alphanumeric() {
                let key = melodic_key(source);
                let interval = u16::from(intervals[key % intervals.len()]);
                let midi_note = u8::try_from(base_midi + interval)
                    .expect("validated octaves always fit in a MIDI note");
                Event {
                    source,
                    midi_note: Some(midi_note),
                    beats: config.note_beats,
                    accent: if source.is_uppercase() { 1.0 } else { 0.86 },
                }
            } else {
                Event {
                    source,
                    midi_note: None,
                    beats: if source.is_whitespace() {
                        config.note_beats
                    } else {
                        config.note_beats / 2.0
                    },
                    accent: 0.0,
                }
            }
        })
        .collect();

    Ok(Composition { events })
}

fn melodic_key(source: char) -> usize {
    if source.is_ascii_alphabetic() {
        usize::from(source.to_ascii_lowercase() as u8 - b'a')
    } else if source.is_ascii_digit() {
        usize::from(source as u8 - b'0')
    } else {
        source as usize
    }
}

/// Render a composition into a mono, 16-bit PCM WAV byte stream.
pub fn render_wav(
    composition: &Composition,
    config: Config,
) -> Result<RenderedWav, GlyphtoneError> {
    let config = config.validate()?;
    let samples_per_beat = f64::from(config.sample_rate) * 60.0 / f64::from(config.bpm);
    let mut samples = Vec::<i16>::new();

    for event in &composition.events {
        let frame_count = (samples_per_beat * f64::from(event.beats)).round().max(1.0) as usize;
        let additional_bytes = frame_count
            .checked_mul(std::mem::size_of::<i16>())
            .ok_or(GlyphtoneError::OutputTooLarge)?;
        let current_bytes = samples
            .len()
            .checked_mul(std::mem::size_of::<i16>())
            .ok_or(GlyphtoneError::OutputTooLarge)?;
        if current_bytes
            .checked_add(additional_bytes)
            .filter(|size| *size <= MAX_WAV_DATA_BYTES)
            .is_none()
        {
            return Err(GlyphtoneError::OutputTooLarge);
        }

        if let Some(frequency) = event.frequency_hz() {
            synthesize_note(&mut samples, frame_count, frequency, event.accent, config);
        } else {
            samples.resize(samples.len() + frame_count, 0);
        }
    }

    let sample_count = u32::try_from(samples.len()).map_err(|_| GlyphtoneError::OutputTooLarge)?;
    let data_len = sample_count
        .checked_mul(2)
        .ok_or(GlyphtoneError::OutputTooLarge)?;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&config.sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(config.sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }

    Ok(RenderedWav {
        bytes,
        sample_count,
        duration_seconds: f64::from(sample_count) / f64::from(config.sample_rate),
    })
}

fn synthesize_note(
    destination: &mut Vec<i16>,
    frame_count: usize,
    frequency: f32,
    accent: f32,
    config: Config,
) {
    let attack_frames = ((config.sample_rate as f32 * 0.012).round() as usize)
        .min(frame_count.saturating_sub(1) / 2)
        .max(1);
    let release_frames = ((config.sample_rate as f32 * 0.028).round() as usize)
        .min(frame_count.saturating_sub(1) / 2)
        .max(1);
    let phase_step = std::f32::consts::TAU * frequency / config.sample_rate as f32;
    let amplitude = config.gain * accent * f32::from(i16::MAX);

    for index in 0..frame_count {
        let attack = (index as f32 / attack_frames as f32).min(1.0);
        let frames_from_end = frame_count.saturating_sub(index + 1);
        let release = (frames_from_end as f32 / release_frames as f32).min(1.0);
        let envelope = attack.min(release);
        let value = config.waveform.sample(index as f32 * phase_step) * envelope * amplitude;
        destination.push(
            value
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_wrap_through_the_selected_scale() {
        let composition = compose("abcdef", Config::default()).unwrap();
        let notes: Vec<_> = composition
            .events
            .iter()
            .map(|event| event.midi_note.unwrap())
            .collect();
        assert_eq!(notes, vec![60, 62, 64, 67, 69, 60]);
    }

    #[test]
    fn case_changes_accent_but_not_pitch() {
        let composition = compose("aA", Config::default()).unwrap();
        assert_eq!(
            composition.events[0].midi_note,
            composition.events[1].midi_note
        );
        assert!(composition.events[1].accent > composition.events[0].accent);
    }

    #[test]
    fn whitespace_and_punctuation_create_different_rests() {
        let composition = compose("a ,b", Config::default()).unwrap();
        assert_eq!(composition.note_count(), 2);
        assert_eq!(composition.rest_count(), 2);
        assert_eq!(composition.events[1].beats, 0.5);
        assert_eq!(composition.events[2].beats, 0.25);
    }

    #[test]
    fn unicode_alphanumeric_characters_create_notes() {
        let composition = compose("Café 42", Config::default()).unwrap();
        assert_eq!(composition.note_count(), 6);
        assert_eq!(composition.rest_count(), 1);
    }

    #[test]
    fn root_parser_accepts_sharps_and_flats() {
        assert_eq!(parse_root("F#").unwrap(), 6);
        assert_eq!(parse_root("gb").unwrap(), 6);
        assert_eq!(parse_root("Bb").unwrap(), 10);
    }

    #[test]
    fn configuration_rejects_unsafe_audio_ranges() {
        let config = Config {
            gain: 1.1,
            ..Config::default()
        };
        let error = compose("hello", config).unwrap_err();
        assert_eq!(
            error,
            GlyphtoneError::InvalidConfig("gain must be between 0.01 and 1".into())
        );
    }

    #[test]
    fn empty_text_is_rejected() {
        assert_eq!(
            compose("", Config::default()).unwrap_err(),
            GlyphtoneError::EmptyText
        );
    }

    #[test]
    fn wav_has_a_valid_pcm_header_and_exact_length() {
        let config = Config::default();
        let composition = compose("Hi!", config).unwrap();
        let rendered = render_wav(&composition, config).unwrap();
        assert_eq!(&rendered.bytes[0..4], b"RIFF");
        assert_eq!(&rendered.bytes[8..12], b"WAVE");
        assert_eq!(&rendered.bytes[36..40], b"data");
        assert_eq!(
            rendered.bytes.len(),
            44 + rendered.sample_count as usize * 2
        );
        let declared_data_len = u32::from_le_bytes(rendered.bytes[40..44].try_into().unwrap());
        assert_eq!(declared_data_len, rendered.sample_count * 2);
    }

    #[test]
    fn note_envelope_starts_and_ends_at_silence() {
        let config = Config::default();
        let composition = compose("A", config).unwrap();
        let rendered = render_wav(&composition, config).unwrap();
        let first = i16::from_le_bytes(rendered.bytes[44..46].try_into().unwrap());
        let last = i16::from_le_bytes(
            rendered.bytes[rendered.bytes.len() - 2..]
                .try_into()
                .unwrap(),
        );
        assert_eq!(first, 0);
        assert_eq!(last, 0);
    }

    #[test]
    fn every_waveform_renders_non_silent_audio() {
        for waveform in [Waveform::Sine, Waveform::Triangle, Waveform::SoftSquare] {
            let config = Config {
                waveform,
                ..Config::default()
            };
            let composition = compose("tone", config).unwrap();
            let rendered = render_wav(&composition, config).unwrap();
            assert!(rendered.bytes[44..].iter().any(|byte| *byte != 0));
        }
    }
}

/// Command-line adapter shared with the kit.
pub mod cli;
