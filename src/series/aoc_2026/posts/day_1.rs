use crate::{CodeExcerpt, Li, Link, P, Post, Section, TocSection, Ul, site_url};
use leptos::prelude::*;

pub const DAY_1_POST: Post = Post {
    slug: "day-1",
    title: "Day 1",
    date: "2026-12-01",
    summary: "Advent of Code 2026, Day 1 — setup, Part 1, and Part 2.",
    sections: &[
        TocSection {
            id: "setup",
            title: "Setup",
        },
        TocSection {
            id: "part-1",
            title: "Part 1",
        },
        TocSection {
            id: "part-2",
            title: "Part 2",
        },
    ],
    body: Day1,
};

const SETUP_EXCERPT: &str = 
r#"mod days;
use clap::Parser;

#[derive(Parser)]
#[command(name = "aoc-2026", about = "Advent of Code 2026 solutions")]
struct Args {
    /// Puzzle day (1-25)
    #[arg(long)]
    day: u8,
    /// Puzzle part (1 or 2)
    #[arg(long, default_value_t = 1)]
    part: u8,
}

fn main() {
    let args = Args::parse();
    days::run(args.day, args.part);
}"#;

const DAY_1_PART_1_EXCERPT: &str = 
r#"use std::collections::HashMap;

pub fn solution() {
    let input = include_str!("./input.txt");
    let mut map: HashMap<usize, usize> = HashMap::new();

    input.lines().into_iter().for_each(|line| {
        let n = line.parse::<usize>().expect("This should be parseable lol");
        *map.entry(n).or_insert(0) += 1;
    });

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let res = sorted.iter().take(3).fold(1, |acc, entry| acc * (*entry.0));

    println!("{res}");
}"#;

const DAY_1_PART_2_EXCERPT: &str = r#"let mut sorted: Vec<_> = map.iter().collect();
sorted.sort_by(|a, b| a.1.cmp(b.1));"#;

const BUFFER_EXCERPT: &str = r#"let mut count_buff = [0; 1000];"#;

#[component]
fn Day1() -> AnyView {
    view! {
        <div class="space-y-6 leading-relaxed text-zinc-300">
            <P>"This will be a small series for showing my work through the Advent of Code 2026 challenges. I will try to finish it using Rust and will put my attempts and pitfalls here. You can try to solve the puzzles yourself by going to the " <Link href="https://adventofcode.com/2026" title="Advent of Code 2026"/> " website."</P>
            <Section title="Setup" id="setup">
                <P>"The setup is a Clap CLI that will accept two arguments; " <code>"--day"</code> " and " <code>"--part"</code> " both defaulting to 1 in case nothing is provided."</P>

                <CodeExcerpt code=SETUP_EXCERPT />

                <P>"It's a pretty simple setup. I just didn't want to copy and paste over and over again. The gist of it is that we define all folders inside " <code>"days"</code> "folder, every day has a " <code>"day-N"</code> " folder and each day has it's own " <code>"mod.rs"</code> " which exports everything, " <code>"part-1.rs"</code> ", " <code>"part-2.rs"</code> " and " <code>"input.txt"</code> " which are the solutions for each part and the input file respectively."</P>

                <P>"We resolve the arguments with the use of the " <code>"run"</code> " function inside " <code>"days/mod.rs"</code> " which will then call the appropriate part function based on the arguments. So yeah a ton of setup and overengineering in order to not copy and paste but whatever."</P>
            </Section>

            <Section title="Part 1" id="part-1">
                <P>"Okay so let's get going. As usual; day 1 is pretty simple. In this case we get a list of IDs and we have to find the three most repeated IDs, multiply them and then return the result."</P>

                <P>"My first idea was doing a buffer of ID counts which I called" <code>"count_buff"</code> " (you could've guessed that lol). I looked through the input file and found out that all the IDs were just 3 characters long so I new that: " <code>"0 < N < 1000"</code> ". So we could just initialize a buffer with a thousand zeroes and be done with it."</P>

                <CodeExcerpt code=BUFFER_EXCERPT />

                <P>"The idea was pretty simple. Loop through the input file, increment the count for the ID of the current line, sort the buffer and multiply. The issue is that I'm dumb basically. We have to multiply the three most repeated IDs and sorting the buffer would mess that up and looping through the buffer again to preserve the IDs would defeat the purpose of the buffer. So let's go back to the tried and true: "</P>

                <img
                    src=site_url("/hashmap_meme.jpeg")
                    alt="Hashmap meme"
                    width="1920"
                    height="1080"
                    loading="lazy"
                    decoding="async"
                    class="w-full rounded-xl border border-zinc-800 object-cover transition duration-300 hover:scale-[1.01] motion-reduce:transition-none motion-reduce:hover:scale-100"
                />

                <P>"The code is so simple that it's almost embarrassing but here we go with the algorithm:"</P>

                <Ul>
                    <Li>"Include the string from the input file"</Li>
                    <Li>
                        <P>"Create a " <code>"HashMap<usize, usize>"</code> " to count the number of ocurrences of each ID. Where the " <code>"key"</code> " is the ID and the " <code>"value"</code> " is the count of occurrences."</P>
                    </Li>
                    <Li>
                        <P>"Go through each of the lines in the file and parse the line as a " <code>"usize"</code> " and increment the count for the ID in the HashMap if it exists, otherwise insert the ID with a count of 0 (it should be 1 but since elements that haven't showed don't even exist this detail doesn't really matter althought it is a nice place to have an \"off by one\" bug that will ruin your afternoon)."</P>
                    </Li>
                    <Li>
                        <P>"Create a vector from the entries on the hashmap and sort it by the count of occurrences"</P>
                    </Li>
                    <Li>
                        <P>"And finally take the three most repeated IDs and multiply them"</P>
                    </Li>
                </Ul>

                <CodeExcerpt code=DAY_1_PART_1_EXCERPT />

                <P>"And that's it for this part of the problem. Pretty easy right? Probably the second part is a lot harder but we'll see."</P>
            </Section>

            <Section title="Part 2" id="part-2">
                <P>"Nopee. Part two is a one line change since it only asks us to do the exact same thing but with the three least repeated IDs."</P>

                <P>"So the solution is to swap our comparison operator or sort the vector in reverse. Either way you have it solved already. I went with the first solution"</P>

                <CodeExcerpt code=DAY_1_PART_2_EXCERPT />

                <P>"So that's it for day 1. It's good to get a couple freebies before this thing turns into a math olympiad."</P>
            </Section>
        </div>
    }
    .into_any()
}
