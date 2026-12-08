use std::fmt::Display;

struct Parameters<'a> {
    seed: &'a str,
    password_start: usize,
    password_length: usize,
}

/// The value after the colon of a line such as `Seed: abcde`.
fn value_of(line: &str) -> &str {
    line.split_once(':').expect("line without a colon").1.trim()
}

fn parse_parameters(input: &str) -> Parameters<'_> {
    let mut lines = input.lines();
    let seed = value_of(lines.next().expect("missing seed"));
    let password_start = value_of(lines.next().expect("missing password start"))
        .parse()
        .expect("password start is not a number");
    let password_length = value_of(lines.next().expect("missing password length"))
        .parse()
        .expect("password length is not a number");

    Parameters { seed, password_start, password_length }
}

/// Extends the seed step by step until it holds the whole password, then reads the password.
/// Positions count from 1. The letters that no later step reads are dropped from the front
/// of the string, never going past the password start, and `deleted` counts them.
fn extend_seed_and_read_password(parameters: &Parameters) -> String {
    let start = parameters.password_start;
    let length = parameters.password_length;
    let last_needed = start + length - 1;

    let mut text = parameters.seed.to_string();
    let mut deleted = 0;
    let mut step = 1;

    while deleted + text.len() < last_needed {
        let removable = (step - 1).min(start - 1) - deleted;
        text.drain(..removable);
        deleted += removable;

        let from = step - 1 - deleted;
        let copied: String = text[from..from + step].chars().rev().collect();
        text.push_str(&copied);
        step += 1;
    }

    let from = start - 1 - deleted;
    text[from..from + length].to_string()
}

pub fn part1(input: &str) -> impl Display {
    let parameters = parse_parameters(input);
    extend_seed_and_read_password(&parameters)
}

const PASSWORD_START_OFFSET: usize = 100_000_000_000_000;

pub fn part2(input: &str) -> impl Display {
    let mut parameters = parse_parameters(input);
    parameters.password_start += PASSWORD_START_OFFSET;
    extend_seed_and_read_password(&parameters)
}
