use std::fs;

use crate::Result;
use crate::advent_of_code::AdventOfCode;

const DAY_TEMPLATE: &str = include_str!("../template/day.rs");

pub fn new(aoc: AdventOfCode, force: bool) -> Result<()> {
    let crate_dir = aoc.crate_dir();

    if !crate_dir.join("Cargo.toml").exists() {
        fs::create_dir_all(&crate_dir)?;
        fs::write(crate_dir.join("Cargo.toml"), year_manifest(aoc.year))?;
        tracing::info!("created {}", crate_dir.join("Cargo.toml").display());
    }

    let source = aoc.source();

    if source.exists() && !force {
        return Err(format!("{} exists; pass --force to replace it", source.display()).into());
    }

    fs::create_dir_all(source.parent().unwrap())?;
    fs::write(&source, DAY_TEMPLATE)?;
    tracing::info!("created {}", source.display());

    Ok(())
}

fn year_manifest(year: u16) -> String {
    format!(
        r#"[package]
name = "advent_{year}"
version = "0.1.0"
edition.workspace = true
publish.workspace = true
license-file.workspace = true
repository.workspace = true
authors.workspace = true

[dependencies]
kitchensink.workspace = true
macros.workspace = true
macros_impl.workspace = true
"#
    )
}
