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

pub fn identify_3_most_common_id(input: &str) -> [u64; 3] {
    let mut by_count = count_ids(input);
    by_count.sort_by(|a, b| b.1.cmp(&a.1));

    [by_count[0].0, by_count[1].0, by_count[2].0]
}

pub fn identify_3_least_common_id(input: &str) -> [u64; 3] {
    let mut by_count = count_ids(input);
    by_count.sort_by(|a, b| a.1.cmp(&b.1));

    [by_count[0].0, by_count[1].0, by_count[2].0]
}

pub fn part1(input: &str) -> impl Display {
    identify_3_most_common_id(input).iter().product::<u64>()
}

pub fn part2(input: &str) -> impl Display {
    identify_3_least_common_id(input).iter().product::<u64>()
}
