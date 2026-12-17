use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use crate::Result;
use crate::advent_of_code::AdventOfCode;

pub fn run(aoc: AdventOfCode) -> Result<String> {
    let input = aoc.input_file();

    if !input.exists() {
        return Err(format!(
            "no input yet: run `cargo aoc fetch-input -y {} -d {}` first",
            aoc.year, aoc.day
        )
        .into());
    }

    let mut child = Command::new(env!("CARGO"))
        .args(run_args(aoc))
        .arg(input)
        .stdout(Stdio::piped())
        .spawn()?;
    let mut output = String::new();

    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let line = line?;
        tracing::info!("{line}");
        output.push_str(&line);
        output.push('\n');
    }

    if !child.wait()?.success() {
        return Err(format!("{} {} failed", aoc.package(), aoc.bin()).into());
    }

    Ok(output)
}

pub fn test(aoc: AdventOfCode) -> Result<()> {
    cargo(&["test".into(), "-p".into(), aoc.package(), "--bin".into(), aoc.bin()])
}

pub fn part_one_answer(stdout: &str, aoc: AdventOfCode) -> Result<String> {
    answer_of(stdout, aoc, "part_one")
}

pub fn part_two_answer(stdout: &str, aoc: AdventOfCode) -> Result<String> {
    answer_of(stdout, aoc, "part_two")
}

/// Finds `Result of {function}: <answer>`.
fn answer_of(stdout: &str, aoc: AdventOfCode, function: &str) -> Result<String> {
    let prefix = format!("Result of {function}: ");

    stdout
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .map(str::to_owned)
        .ok_or_else(|| format!("{} printed no answer for {function}", aoc.bin()).into())
}

/// The input path goes after these.
fn run_args(aoc: AdventOfCode) -> Vec<String> {
    ["run", "-q", "--release", "-p", &aoc.package(), "--bin", &aoc.bin(), "--"]
        .map(String::from)
        .to_vec()
}

fn cargo(args: &[String]) -> Result<()> {
    let status = Command::new(env!("CARGO")).args(args).status()?;

    if status.success() { Ok(()) } else { Err(format!("cargo {} failed", args.join(" ")).into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_each_part_in_the_output() {
        let output = "Result of part_one: 7\nResult of part_two: a,b\n";
        let aoc = AdventOfCode {
            year: 2026,
            day: 8,
        };

        assert_eq!(part_one_answer(output, aoc).unwrap(), "7");
        assert_eq!(part_two_answer(output, aoc).unwrap(), "a,b");
    }
}
