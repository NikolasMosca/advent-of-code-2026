use std::collections::HashMap;
use std::fmt::Display;

fn parse_ids(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().expect("non-numeric ID"))
        .collect()
}

fn count_ids(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in parse_ids(input) {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn take_best(counts: &mut Vec<(u64, usize)>, is_better: impl Fn(usize, usize) -> bool) -> u64 {
    assert!(!counts.is_empty(), "fewer than 3 distinct IDs");

    let mut best = 0;
    for i in 1..counts.len() {
        if is_better(counts[i].1, counts[best].1) {
            best = i;
        }
    }
    counts.swap_remove(best).0
}

pub fn identify_3_most_common_id(input: &str) -> [u64; 3] {
    let mut counts = count_ids(input);
    let more_common = |a: usize, b: usize| a > b;

    [
        take_best(&mut counts, more_common),
        take_best(&mut counts, more_common),
        take_best(&mut counts, more_common),
    ]
}

pub fn identify_3_least_common_id(input: &str) -> [u64; 3] {
    let mut counts = count_ids(input);
    let less_common = |a: usize, b: usize| a < b;

    [
        take_best(&mut counts, less_common),
        take_best(&mut counts, less_common),
        take_best(&mut counts, less_common),
    ]
}

pub fn part1(input: &str) -> impl Display {
    identify_3_most_common_id(input).iter().product::<u64>()
}

pub fn part2(input: &str) -> impl Display {
    identify_3_least_common_id(input).iter().product::<u64>()
}
