use std::fs;
use std::sync::LazyLock;

use ureq::Agent;

use crate::Result;
use crate::advent_of_code::{AdventOfCode, Part};

static CLIENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .user_agent("Tien Dat Pham <hello@swyrin.me>")
        .http_status_as_error(false)
        .build()
        .into()
});

pub fn fetch_input(aoc: AdventOfCode) -> Result<()> {
    let path = aoc.input_file();

    let mut response = CLIENT
        .get(aoc.url("/input"))
        .header("Cookie", format!("session={}", get_session_token()?))
        .call()?;

    let body = response.body_mut().read_to_string()?;

    if response.status() != 200 {
        return Err(format!("{} {}: {}", response.status(), aoc.url("/input"), body.trim()).into());
    }

    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, body)?;
    tracing::info!("input for {} day {} is in {}", aoc.year, aoc.day, path.display());

    Ok(())
}

pub fn submit(aoc: AdventOfCode, part: Part, answer: String) -> Result<()> {
    tracing::info!("submitting {answer:?} for {} day {} {part:?}", aoc.year, aoc.day);

    let mut response = CLIENT
        .post(aoc.url("/answer"))
        .header("Cookie", format!("session={}", get_session_token()?))
        .send_form([("level", part.level()), ("answer", &answer)])?;

    // AoC answers 200 either way, so read the page.
    match verdict(&response.body_mut().read_to_string()?) {
        Verdict::Correct => {
            tracing::info!("{part:?} accepted");
            Ok(())
        },
        Verdict::Incorrect => Err(format!("{part:?} not accepted").into()),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    /// Also when the part was already solved.
    Correct,
    /// Also when rate-limited, or the page is unrecognized.
    Incorrect,
}

fn verdict(page: &str) -> Verdict {
    if page.contains("That's the right answer") || page.contains("already complete it") {
        Verdict::Correct
    } else {
        Verdict::Incorrect
    }
}

/// From `.session`, then `AOC_SESSION` in `.env`, then in the environment.
fn get_session_token() -> Result<String> {
    fs::read_to_string(".session")
        .ok()
        .or_else(|| {
            dotenvy::dotenv_override().ok();
            std::env::var("AOC_SESSION").ok()
        })
        .map(|token| token.trim().to_owned())
        .filter(|token| !token.is_empty())
        .ok_or_else(|| "no session token: put it in .session, or set AOC_SESSION".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_wrong_answer_as_incorrect() {
        assert_eq!(
            verdict("That's not the right answer; your answer is too low."),
            Verdict::Incorrect
        );
    }
}
