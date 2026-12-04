use crate::{audit, parse_theme, AuditReport, Theme};
use clap::{Parser, Subcommand, ValueEnum};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Audit a TOML palette specification.
    Audit {
        /// Theme specification to audit.
        theme: PathBuf,
        /// Report format.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Render named palette swatches using 24-bit ANSI color.
    Preview {
        /// Theme specification to preview.
        theme: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

fn run_cli(cli: Cli) -> ExitCode {
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("palette-guard: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Command::Audit { theme, format } => {
            let theme = load_theme(&theme)?;
            let report = audit(&theme);
            match format {
                Format::Text => print_text(&report),
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&report)
                        .map_err(|error| format!("could not serialize report: {error}"))?
                ),
            }
            Ok(if report.passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            })
        }
        Command::Preview { theme } => {
            let theme = load_theme(&theme)?;
            print_preview(&theme)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn load_theme(path: &Path) -> Result<Theme, String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    parse_theme(&source).map_err(|error| format!("invalid {}: {error}", path.display()))
}

fn print_text(report: &AuditReport) {
    println!(
        "palette: {} colors, {} contrast checks, {} distinguishability checks",
        report.color_count,
        report.contrast.len(),
        report.distinguish.len()
    );
    for check in &report.contrast {
        println!(
            "{} contrast {:>7.4}:1  {} ({} on {})",
            marker(check.passed),
            check.ratio,
            check.rule,
            check.foreground,
            check.background
        );
    }
    for issue in &report.issues {
        println!("! {} [{}]: {}", issue.code, issue.rule, issue.message);
    }
    println!("result: {}", if report.passed { "PASS" } else { "FAIL" });
}

fn marker(passed: bool) -> &'static str {
    if passed {
        "PASS"
    } else {
        "FAIL"
    }
}

fn print_preview(theme: &Theme) -> Result<(), String> {
    for (name, value) in &theme.colors {
        let color: crate::Rgb = value
            .parse()
            .map_err(|error| format!("color {name:?}: {error}"))?;
        println!(
            "\x1b[48;2;{};{};{}m              \x1b[0m  {:<24} {}",
            color.red, color.green, color.blue, name, value
        );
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
