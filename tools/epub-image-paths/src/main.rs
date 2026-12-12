use std::ffi::OsString;
use std::io;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use mdbook_epub_image_paths::run_preprocessor;

#[derive(Debug, Parser)]
#[command(
    name = "mdbook-epub-image-paths",
    disable_help_flag = true,
    disable_version_flag = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    Supports { renderer: String },
}

fn parse_command(args: Vec<OsString>) -> Result<Option<Command>, String> {
    let argument_count = args.len();
    if argument_count != 1 && argument_count != 3 {
        return Err(format!("unexpected argument count: {argument_count}"));
    }

    let parsed = Cli::try_parse_from(args).map_err(|error| error.to_string())?;
    match (argument_count, parsed.command) {
        (1, None) => Ok(None),
        (3, Some(command @ Command::Supports { .. })) => Ok(Some(command)),
        _ => Err("expected no arguments or `supports <renderer>`".to_owned()),
    }
}

fn main() -> ExitCode {
    let args = std::env::args_os().collect();
    match parse_command(args) {
        Ok(None) => {
            eprintln!("epub-image-paths: running preprocessor pass");
            match run_preprocessor(io::stdin().lock(), io::stdout().lock()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("epub-image-paths: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Ok(Some(Command::Supports { renderer })) => {
            let supported = renderer == "epub";
            eprintln!("epub-image-paths: supports({renderer:?}) -> {supported}");
            if supported {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("epub-image-paths: invalid invocation: {error}");
            ExitCode::FAILURE
        }
    }
}
