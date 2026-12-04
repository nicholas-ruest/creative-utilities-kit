use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    if arguments.next().as_deref() == Some("glyphtone") {
        return glyphtone::cli::run_args(arguments, "creative-utilities-kit glyphtone");
    }
    let command = clap::Command::new("creative-utilities-kit")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Creative Utilities Kit: 6 tools, one Rust executable")
        .subcommand_required(true)
        .arg_required_else_help(true);
    let command = command.subcommand(caption_fit::cli::command().name("caption-fit"));
    let command = command.subcommand(loop_stitch::cli::command().name("loop-stitch"));
    let command = command.subcommand(
        clap::Command::new("glyphtone")
            .about("Turn text into deterministic musical WAV postcards")
            .after_help(glyphtone::cli::HELP),
    );
    let command = command.subcommand(foldmark::cli::command().name("foldmark"));
    let command = command.subcommand(palette_guard::cli::command().name("palette-guard"));
    let command = command.subcommand(daytile::cli::command().name("daytile"));
    let matches = command.get_matches();
    match matches.subcommand() {
        Some(("caption-fit", args)) => caption_fit::cli::run_matches(args),
        Some(("loop-stitch", args)) => loop_stitch::cli::run_matches(args),

        Some(("foldmark", args)) => foldmark::cli::run_matches(args),
        Some(("palette-guard", args)) => palette_guard::cli::run_matches(args),
        Some(("daytile", args)) => daytile::cli::run_matches(args),
        _ => ExitCode::from(2),
    }
}
