mod advent_of_code;
mod runner;
mod scaffold;
mod site;

use std::error::Error;
use std::fs;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::advent_of_code::{AdventOfCode, Part};
use crate::runner::{part_one_answer, part_two_answer, run, test};
use crate::scaffold::new;
use crate::site::{fetch_input, submit};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(bin_name = "cargo aoc", about = "Cook Advent of Code days.")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Scaffold a day.
    New {
        #[command(flatten)]
        aoc: AdventOfCode,

        #[arg(long)]
        force: bool,
    },

    /// Fetch the input.
    FetchInput {
        #[command(flatten)]
        aoc: AdventOfCode,
    },

    /// Run on your input.
    Run {
        #[command(flatten)]
        aoc: AdventOfCode,
    },

    /// Run the sample tests.
    Test {
        #[command(flatten)]
        aoc: AdventOfCode,
    },

    /// Run, then submit the answers.
    Submit {
        #[command(flatten)]
        aoc: AdventOfCode,

        #[arg(short, long)]
        part: Option<Part>,
    },
}

fn main() -> ExitCode {
    tracing_subscriber::fmt().without_time().with_target(false).init();

    let action = Cli::parse().command;

    let result = if is_root() {
        execute(action)
    } else {
        Err("run `cargo aoc` from the repository root, where exists `calendars/`".into())
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        },
    }
}

fn execute(action: Action) -> Result<()> {
    match action {
        Action::New {
            aoc,
            force,
        } => new(aoc, force),
        Action::FetchInput {
            aoc,
        } => fetch_input(aoc),
        Action::Run {
            aoc,
        } => run(aoc).map(drop),
        Action::Test {
            aoc,
        } => test(aoc),
        Action::Submit {
            aoc,
            part,
        } => {
            let output = run(aoc)?;

            match part {
                Some(Part::PartOne) => submit(aoc, Part::PartOne, part_one_answer(&output, aoc)?),
                Some(Part::PartTwo) => submit(aoc, Part::PartTwo, part_two_answer(&output, aoc)?),
                None => {
                    submit(aoc, Part::PartOne, part_one_answer(&output, aoc)?)?;
                    submit(aoc, Part::PartTwo, part_two_answer(&output, aoc)?)
                },
            }
        },
    }
}

fn is_root() -> bool {
    let root = fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).ok();

    root == std::env::current_dir().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_year_day_and_part_as_named_arguments() {
        let cli = Cli::try_parse_from(["cargo aoc", "submit", "-y", "2026", "-d", "8"]).unwrap();
        let Action::Submit {
            aoc,
            part,
            ..
        } = cli.command
        else {
            panic!()
        };

        assert_eq!((aoc.year, aoc.day, part), (2026, 8, None));

        let args = ["cargo aoc", "submit", "--year", "2026", "--day", "8", "--part", "2"];
        let Action::Submit {
            part, ..
        } = Cli::try_parse_from(args).unwrap().command
        else {
            panic!()
        };

        assert_eq!(part, Some(Part::PartTwo));
    }
}
