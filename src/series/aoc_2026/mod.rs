pub mod posts;

use crate::{Series, SourceRepo};
pub use posts::DAY_1_POST;

pub const SERIES: Series = Series {
    slug: "advent-of-code-2026",
    title: "Advent of Code 2026",
    summary: "Daily write-ups for Advent of Code 2026 — setup notes and solutions for each day.",
    source_repos: &[SourceRepo {
        name: "jose-salcedo-sp/aoc-2026",
        description: "All the code and overengineering for Advent of Code 2026.",
        url: "https://github.com/jose-salcedo-sp/aoc2026",
    }],
    posts: &[DAY_1_POST],
};