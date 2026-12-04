//! Parse, retime, validate, and render SubRip (`.srt`) captions.

use serde::Serialize;
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
    pub index: u32,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub input_ms: i64,
    pub output_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeMap {
    first: Anchor,
    second: Option<Anchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetimeReport {
    pub cues: usize,
    pub first_input_ms: i64,
    pub first_output_ms: i64,
    pub last_input_ms: i64,
    pub last_output_ms: i64,
    pub shift_at_start_ms: i64,
    pub shift_at_end_ms: i64,
    pub rate_ppm: i64,
    pub overlaps: usize,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CaptionError {
    #[error("subtitle contains no cues")]
    Empty,
    #[error("cue block {block} is missing an index")]
    MissingIndex { block: usize },
    #[error("cue block {block} has invalid index {value:?}")]
    InvalidIndex { block: usize, value: String },
    #[error("cue index {index} is duplicated")]
    DuplicateIndex { index: u32 },
    #[error("cue {index} is missing a timing line")]
    MissingTiming { index: u32 },
    #[error("cue {index} has invalid timing line {value:?}")]
    InvalidTiming { index: u32, value: String },
    #[error("cue {index} must end after it starts")]
    NonPositiveDuration { index: u32 },
    #[error("cue {index} has no caption text")]
    MissingText { index: u32 },
    #[error("invalid timestamp {0:?}; expected HH:MM:SS,mmm")]
    InvalidTimestamp(String),
    #[error("two input anchors must identify different times")]
    EqualInputAnchors,
    #[error("anchor mapping must move forward in time")]
    NonPositiveRate,
    #[error("cue {index} would begin before 00:00:00,000")]
    NegativeTime { index: u32 },
    #[error("retiming collapsed cue {index} to zero duration")]
    CollapsedCue { index: u32 },
}

impl TimeMap {
    pub fn new(first: Anchor, second: Option<Anchor>) -> Result<Self, CaptionError> {
        if let Some(other) = second {
            if first.input_ms == other.input_ms {
                return Err(CaptionError::EqualInputAnchors);
            }
            let input_delta = i128::from(other.input_ms - first.input_ms);
            let output_delta = i128::from(other.output_ms - first.output_ms);
            if input_delta.signum() != output_delta.signum() {
                return Err(CaptionError::NonPositiveRate);
            }
        }
        Ok(Self { first, second })
    }

    #[must_use]
    pub fn map(&self, value_ms: i64) -> i64 {
        let Some(second) = self.second else {
            return value_ms + (self.first.output_ms - self.first.input_ms);
        };

        let input_delta = i128::from(second.input_ms - self.first.input_ms);
        let output_delta = i128::from(second.output_ms - self.first.output_ms);
        let numerator = i128::from(value_ms - self.first.input_ms) * output_delta;
        let mapped_delta = div_round_nearest(numerator, input_delta);
        i64::try_from(i128::from(self.first.output_ms) + mapped_delta)
            .expect("mapped caption timestamp fits in i64")
    }

    #[must_use]
    pub fn rate_ppm(&self) -> i64 {
        let Some(second) = self.second else {
            return 0;
        };
        let input_delta = i128::from(second.input_ms - self.first.input_ms);
        let output_delta = i128::from(second.output_ms - self.first.output_ms);
        i64::try_from(div_round_nearest(
            (output_delta - input_delta) * 1_000_000,
            input_delta,
        ))
        .expect("caption rate fits in i64")
    }
}

fn div_round_nearest(numerator: i128, denominator: i128) -> i128 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder == 0 {
        return quotient;
    }
    let same_sign = remainder.signum() == denominator.signum();
    if remainder.abs() * 2 >= denominator.abs() {
        quotient + if same_sign { 1 } else { -1 }
    } else {
        quotient
    }
}

pub fn parse_srt(input: &str) -> Result<Vec<Cue>, CaptionError> {
    let normalized = input.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let normalized = normalized.replace('\r', "\n");
    let blocks: Vec<&str> = normalized
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .collect();
    if blocks.is_empty() {
        return Err(CaptionError::Empty);
    }

    let mut cues = Vec::with_capacity(blocks.len());
    let mut indexes = HashSet::with_capacity(blocks.len());
    for (position, block) in blocks.into_iter().enumerate() {
        let block_number = position + 1;
        let mut lines = block.lines();
        let raw_index = lines
            .next()
            .ok_or(CaptionError::MissingIndex {
                block: block_number,
            })?
            .trim();
        if raw_index.is_empty() {
            return Err(CaptionError::MissingIndex {
                block: block_number,
            });
        }
        let index = raw_index
            .parse::<u32>()
            .map_err(|_| CaptionError::InvalidIndex {
                block: block_number,
                value: raw_index.to_owned(),
            })?;
        if !indexes.insert(index) {
            return Err(CaptionError::DuplicateIndex { index });
        }
        let timing = lines
            .next()
            .ok_or(CaptionError::MissingTiming { index })?
            .trim();
        let (start_ms, end_ms) =
            parse_timing_line(timing).map_err(|_| CaptionError::InvalidTiming {
                index,
                value: timing.to_owned(),
            })?;
        if end_ms <= start_ms {
            return Err(CaptionError::NonPositiveDuration { index });
        }
        let text: Vec<String> = lines.map(ToOwned::to_owned).collect();
        if text.is_empty() || text.iter().all(|line| line.trim().is_empty()) {
            return Err(CaptionError::MissingText { index });
        }
        cues.push(Cue {
            index,
            start_ms,
            end_ms,
            text,
        });
    }
    Ok(cues)
}

fn parse_timing_line(line: &str) -> Result<(i64, i64), CaptionError> {
    let (start, end) = line
        .split_once("-->")
        .ok_or_else(|| CaptionError::InvalidTimestamp(line.to_owned()))?;
    Ok((parse_timestamp(start.trim())?, parse_timestamp(end.trim())?))
}

pub fn parse_timestamp(value: &str) -> Result<i64, CaptionError> {
    let (clock, millis) = value
        .split_once(',')
        .ok_or_else(|| CaptionError::InvalidTimestamp(value.to_owned()))?;
    if millis.len() != 3 || !millis.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(CaptionError::InvalidTimestamp(value.to_owned()));
    }
    let parts: Vec<&str> = clock.split(':').collect();
    if parts.len() != 3
        || parts[0].is_empty()
        || parts[1].len() != 2
        || parts[2].len() != 2
        || !parts
            .iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(CaptionError::InvalidTimestamp(value.to_owned()));
    }
    let hours = parts[0]
        .parse::<i64>()
        .map_err(|_| CaptionError::InvalidTimestamp(value.to_owned()))?;
    let minutes = parts[1]
        .parse::<i64>()
        .map_err(|_| CaptionError::InvalidTimestamp(value.to_owned()))?;
    let seconds = parts[2]
        .parse::<i64>()
        .map_err(|_| CaptionError::InvalidTimestamp(value.to_owned()))?;
    let millis = millis
        .parse::<i64>()
        .map_err(|_| CaptionError::InvalidTimestamp(value.to_owned()))?;
    if minutes >= 60 || seconds >= 60 {
        return Err(CaptionError::InvalidTimestamp(value.to_owned()));
    }
    Ok(((hours * 60 + minutes) * 60 + seconds) * 1000 + millis)
}

#[must_use]
pub fn format_timestamp(value_ms: i64) -> String {
    let hours = value_ms / 3_600_000;
    let remainder = value_ms % 3_600_000;
    let minutes = remainder / 60_000;
    let remainder = remainder % 60_000;
    let seconds = remainder / 1000;
    let millis = remainder % 1000;
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}

pub fn retime(cues: &[Cue], map: TimeMap) -> Result<(Vec<Cue>, RetimeReport), CaptionError> {
    if cues.is_empty() {
        return Err(CaptionError::Empty);
    }
    let mut output = Vec::with_capacity(cues.len());
    for cue in cues {
        let start_ms = map.map(cue.start_ms);
        let end_ms = map.map(cue.end_ms);
        if start_ms < 0 {
            return Err(CaptionError::NegativeTime { index: cue.index });
        }
        if end_ms <= start_ms {
            return Err(CaptionError::CollapsedCue { index: cue.index });
        }
        output.push(Cue {
            index: cue.index,
            start_ms,
            end_ms,
            text: cue.text.clone(),
        });
    }

    let first = cues.first().expect("non-empty cues");
    let last = cues.last().expect("non-empty cues");
    let first_output_ms = map.map(first.start_ms);
    let last_output_ms = map.map(last.end_ms);
    let overlaps = output
        .windows(2)
        .filter(|window| window[1].start_ms < window[0].end_ms)
        .count();
    let report = RetimeReport {
        cues: cues.len(),
        first_input_ms: first.start_ms,
        first_output_ms,
        last_input_ms: last.end_ms,
        last_output_ms,
        shift_at_start_ms: first_output_ms - first.start_ms,
        shift_at_end_ms: last_output_ms - last.end_ms,
        rate_ppm: map.rate_ppm(),
        overlaps,
    };
    Ok((output, report))
}

#[must_use]
pub fn render_srt(cues: &[Cue]) -> String {
    let mut rendered = String::new();
    for cue in cues {
        rendered.push_str(&cue.index.to_string());
        rendered.push('\n');
        rendered.push_str(&format_timestamp(cue.start_ms));
        rendered.push_str(" --> ");
        rendered.push_str(&format_timestamp(cue.end_ms));
        rendered.push('\n');
        for line in &cue.text {
            rendered.push_str(line);
            rendered.push('\n');
        }
        rendered.push('\n');
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "1\r\n00:00:01,000 --> 00:00:02,500\r\nHello.\r\n\r\n2\r\n00:01:00,000 --> 00:01:02,000\r\nSecond line.\r\n";

    #[test]
    fn parses_crlf_and_round_trips_as_lf() {
        let cues = parse_srt(SAMPLE).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start_ms, 1_000);
        assert!(render_srt(&cues).contains("00:01:00,000 --> 00:01:02,000"));
    }

    #[test]
    fn one_anchor_applies_constant_offset() {
        let map = TimeMap::new(
            Anchor {
                input_ms: 60_000,
                output_ms: 62_500,
            },
            None,
        )
        .unwrap();
        assert_eq!(map.map(1_000), 3_500);
        assert_eq!(map.rate_ppm(), 0);
    }

    #[test]
    fn two_anchors_correct_linear_drift() {
        let map = TimeMap::new(
            Anchor {
                input_ms: 0,
                output_ms: 1_000,
            },
            Some(Anchor {
                input_ms: 3_600_000,
                output_ms: 3_603_000,
            }),
        )
        .unwrap();
        assert_eq!(map.map(1_800_000), 1_802_000);
        assert_eq!(map.rate_ppm(), 556);
    }

    #[test]
    fn rejects_negative_output() {
        let cues = parse_srt(SAMPLE).unwrap();
        let map = TimeMap::new(
            Anchor {
                input_ms: 5_000,
                output_ms: 0,
            },
            None,
        )
        .unwrap();
        assert_eq!(
            retime(&cues, map).unwrap_err(),
            CaptionError::NegativeTime { index: 1 }
        );
    }

    #[test]
    fn rejects_duplicate_indexes() {
        let duplicate = SAMPLE.replace("\r\n2\r\n", "\r\n1\r\n");
        assert_eq!(
            parse_srt(&duplicate).unwrap_err(),
            CaptionError::DuplicateIndex { index: 1 }
        );
    }

    #[test]
    fn reports_existing_overlaps() {
        let source = "1\n00:00:01,000 --> 00:00:03,000\nA\n\n2\n00:00:02,000 --> 00:00:04,000\nB\n";
        let cues = parse_srt(source).unwrap();
        let map = TimeMap::new(
            Anchor {
                input_ms: 0,
                output_ms: 0,
            },
            None,
        )
        .unwrap();
        assert_eq!(retime(&cues, map).unwrap().1.overlaps, 1);
    }
}

/// Command-line adapter shared with the kit.
pub mod cli;
