use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

const SITE: &str = "https://adventofcode.com";

#[derive(Args, Clone, Copy)]
pub struct AdventOfCode {
    #[arg(short, long, value_parser = clap::value_parser!(u16).range(2015..))]
    pub year: u16,

    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=25))]
    pub day: u8,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    #[value(name = "1")]
    PartOne,
    #[value(name = "2")]
    PartTwo,
}

impl Part {
    pub fn level(self) -> &'static str {
        match self {
            Part::PartOne => "1",
            Part::PartTwo => "2",
        }
    }
}

impl AdventOfCode {
    pub fn package(self) -> String {
        format!("advent_{}", self.year)
    }

    pub fn bin(self) -> String {
        format!("day_{:02}", self.day)
    }

    pub fn crate_dir(self) -> PathBuf {
        Path::new("calendars").join(self.year.to_string())
    }

    pub fn source(self) -> PathBuf {
        self.crate_dir().join("src").join("bin").join(format!("{}.rs", self.bin()))
    }

    pub fn input_file(self) -> PathBuf {
        Path::new("target")
            .join("aoc")
            .join(self.year.to_string())
            .join(format!("{}.txt", self.bin()))
    }

    pub fn url(self, path: &str) -> String {
        format!("{SITE}/{}/day/{}{path}", self.year, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_days_with_two_digits() {
        let aoc = AdventOfCode {
            year: 2026,
            day: 8,
        };

        assert_eq!(aoc.package(), "advent_2026");
        assert_eq!(aoc.bin(), "day_08");
        assert_eq!(aoc.url("/input"), "https://adventofcode.com/2026/day/8/input");
    }
}
