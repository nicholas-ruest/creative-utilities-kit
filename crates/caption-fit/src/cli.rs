use crate::{Anchor, TimeMap, parse_srt, parse_timestamp, render_srt, retime};
use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(version, about = "Retiming SRT captions from known sync points")]
struct Cli {
    /// Input SubRip (.srt) file.
    input: PathBuf,

    /// Destination .srt file.
    #[arg(short, long)]
    output: PathBuf,

    /// Known INPUT=OUTPUT sync point. Supply once for offset, twice for drift.
    #[arg(long, value_parser = parse_anchor, required = true, num_args = 1..=2)]
    anchor: Vec<Anchor>,

    /// Replace the destination if it already exists.
    #[arg(long)]
    force: bool,

    /// Refuse subtitle files containing overlapping adjacent cues.
    #[arg(long)]
    deny_overlap: bool,

    /// Summary format written to stdout.
    #[arg(long, value_enum, default_value_t = ReportFormat::Text)]
    report: ReportFormat,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ReportFormat {
    Text,
    Json,
}

fn parse_anchor(value: &str) -> Result<Anchor, String> {
    let (input, output) = value
        .split_once('=')
        .ok_or_else(|| "anchor must be INPUT=OUTPUT".to_owned())?;
    let input_ms = parse_timestamp(input).map_err(|error| error.to_string())?;
    let output_ms = parse_timestamp(output).map_err(|error| error.to_string())?;
    Ok(Anchor {
        input_ms,
        output_ms,
    })
}

fn run_cli(cli: Cli) -> Result<()> {
    let source = fs::read_to_string(&cli.input)
        .with_context(|| format!("failed to read {}", cli.input.display()))?;
    let cues = parse_srt(&source).context("invalid SRT input")?;
    let map = TimeMap::new(cli.anchor[0], cli.anchor.get(1).copied())?;
    let (retimed, report) = retime(&cues, map)?;
    if cli.deny_overlap && report.overlaps > 0 {
        bail!("retimed captions contain {} overlap(s)", report.overlaps);
    }

    let rendered = render_srt(&retimed);
    let mut options = OpenOptions::new();
    options.write(true);
    if cli.force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut destination = options
        .open(&cli.output)
        .with_context(|| format!("failed to create {}", cli.output.display()))?;
    destination
        .write_all(rendered.as_bytes())
        .with_context(|| format!("failed to write {}", cli.output.display()))?;
    destination
        .sync_all()
        .with_context(|| format!("failed to sync {}", cli.output.display()))?;

    match cli.report {
        ReportFormat::Text => {
            println!("wrote {} cue(s) to {}", report.cues, cli.output.display());
            println!(
                "shift: {:+} ms at first cue, {:+} ms at last cue",
                report.shift_at_start_ms, report.shift_at_end_ms
            );
            println!(
                "rate adjustment: {:+} ppm; overlaps: {}",
                report.rate_ppm, report.overlaps
            );
        }
        ReportFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
    }
    Ok(())
}

/// Argument schema used by the kit and standalone binary.
#[must_use]
pub fn command() -> clap::Command {
    <Cli as clap::CommandFactory>::command()
}

/// Execute arguments validated against this tool's schema.
pub fn run_matches(matches: &clap::ArgMatches) -> std::process::ExitCode {
    match <Cli as clap::FromArgMatches>::from_arg_matches(matches) {
        Ok(cli) => std::process::Termination::report(run_cli(cli)),
        Err(error) => {
            let _ = error.print();
            std::process::ExitCode::from(2)
        }
    }
}

/// Run the original standalone command.
pub fn entry() -> std::process::ExitCode {
    run_matches(&command().get_matches())
}
