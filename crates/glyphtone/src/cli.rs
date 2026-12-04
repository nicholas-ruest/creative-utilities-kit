#![forbid(unsafe_code)]

use crate::{compose, parse_root, render_wav, Config, Scale, Waveform};
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

pub const HELP: &str = r#"glyphtone 0.1.0
Turn text into a deterministic musical WAV postcard.

USAGE:
    glyphtone [OPTIONS] <TEXT...>
    glyphtone [OPTIONS] --text-file <PATH>

OPTIONS:
    -o, --output <PATH>       Output WAV path [default: glyphtone.wav]
        --text-file <PATH>    Read the phrase from a UTF-8 file
        --root <NOTE>         Root note such as C, F#, or Bb [default: C]
        --scale <SCALE>       major-pentatonic, minor-pentatonic, major,
                              or natural-minor [default: major-pentatonic]
        --wave <WAVEFORM>     sine, triangle, or soft-square [default: sine]
        --bpm <BPM>           Tempo from 30 to 300 [default: 96]
        --octave <OCTAVE>     Scientific pitch octave from 2 to 6 [default: 4]
        --note-beats <BEATS>  Note length from 0.125 to 4 [default: 0.5]
        --sample-rate <HZ>    Sample rate from 8000 to 192000 [default: 44100]
        --gain <GAIN>         Peak gain from 0.01 to 1 [default: 0.72]
    -h, --help                Print help
    -V, --version             Print version

Spaces become full rests, punctuation becomes half rests, and capital letters
receive a gentle accent. The same text and options always produce the same WAV.
"#;

#[derive(Debug)]
struct Cli {
    output: PathBuf,
    text_file: Option<PathBuf>,
    text_parts: Vec<String>,
    config: Config,
}

enum Command {
    Run(Cli),
    Help,
    Version,
}

/// Execute the original manual argument parser without a child process.
pub fn run_args(arguments: impl Iterator<Item = String>, program: &str) -> ExitCode {
    match run(arguments, program) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            eprintln!("Try 'glyphtone --help' for usage.");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: impl Iterator<Item = String>, program: &str) -> Result<(), Box<dyn Error>> {
    match parse_cli(arguments)? {
        Command::Help => print!("{}", HELP.replace("glyphtone", program)),
        Command::Version => println!("glyphtone {}", env!("CARGO_PKG_VERSION")),
        Command::Run(cli) => {
            let text = match (&cli.text_file, cli.text_parts.is_empty()) {
                (Some(path), true) => fs::read_to_string(path)?,
                (None, false) => cli.text_parts.join(" "),
                (Some(_), false) => {
                    return Err("use either positional text or --text-file, not both".into())
                }
                (None, true) => return Err("missing text to compose".into()),
            };
            let composition = compose(&text, cli.config)?;
            let rendered = render_wav(&composition, cli.config)?;
            fs::write(&cli.output, &rendered.bytes)?;
            println!(
                "Wrote {} ({:.2}s, {} notes, {} rests, {} Hz, {}, {})",
                cli.output.display(),
                rendered.duration_seconds,
                composition.note_count(),
                composition.rest_count(),
                cli.config.sample_rate,
                cli.config.scale,
                cli.config.waveform,
            );
        }
    }
    Ok(())
}

fn parse_cli(arguments: impl Iterator<Item = String>) -> Result<Command, Box<dyn Error>> {
    let mut cli = Cli {
        output: PathBuf::from("glyphtone.wav"),
        text_file: None,
        text_parts: Vec::new(),
        config: Config::default(),
    };
    let mut arguments = arguments.peekable();

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "-o" | "--output" => cli.output = PathBuf::from(next_value(&mut arguments, &argument)?),
            "--text-file" => {
                cli.text_file = Some(PathBuf::from(next_value(&mut arguments, &argument)?))
            }
            "--root" => cli.config.root = parse_root(&next_value(&mut arguments, &argument)?)?,
            "--scale" => {
                cli.config.scale = Scale::from_str(&next_value(&mut arguments, &argument)?)?
            }
            "--wave" => {
                cli.config.waveform = Waveform::from_str(&next_value(&mut arguments, &argument)?)?
            }
            "--bpm" => cli.config.bpm = parse_number(&mut arguments, &argument)?,
            "--octave" => cli.config.octave = parse_number(&mut arguments, &argument)?,
            "--note-beats" => cli.config.note_beats = parse_number(&mut arguments, &argument)?,
            "--sample-rate" => cli.config.sample_rate = parse_number(&mut arguments, &argument)?,
            "--gain" => cli.config.gain = parse_number(&mut arguments, &argument)?,
            "--" => {
                cli.text_parts.extend(arguments);
                break;
            }
            unknown if unknown.starts_with('-') => {
                return Err(format!("unknown option '{unknown}'").into())
            }
            text => cli.text_parts.push(text.to_owned()),
        }
    }

    cli.config.validate()?;
    Ok(Command::Run(cli))
}

fn next_value(
    arguments: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, Box<dyn Error>> {
    arguments
        .next()
        .ok_or_else(|| format!("option '{option}' requires a value").into())
}

fn parse_number<T>(
    arguments: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<T, Box<dyn Error>>
where
    T: FromStr,
    T::Err: Error + 'static,
{
    let value = next_value(arguments, option)?;
    value
        .parse()
        .map_err(|error| format!("invalid value '{value}' for {option}: {error}").into())
}

/// Run the standalone command.
pub fn entry() -> ExitCode {
    run_args(env::args().skip(1), "glyphtone")
}
