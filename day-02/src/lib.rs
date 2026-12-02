use std::collections::HashMap;
use std::fmt::Display;

const TRACK: &[u8] = b"roygbv";

fn find_next_color(track: &[u8], index: usize, target: u8) -> (usize, usize) {
    for distance in 1..=track.len() {
        let next = (index + distance) % track.len();
        if track[next] == target {
            return (next, distance);
        }
    }
    panic!("invalid waypoint color: {:?}", target as char);
}

pub fn count_colors(input: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for color in input.trim().chars() {
        *counts.entry(color).or_insert(0) += 1;
    }
    counts
}

pub fn find_best_color(index: usize, counts: &HashMap<char, usize>) -> Option<char> {
    counts
        .iter()
        .filter(|(_, left)| **left > 0)
        .max_by_key(|(color, _)| find_next_color(TRACK, index, **color as u8).1)
        .map(|(color, _)| *color)
}

pub fn part1(input: &str) -> impl Display {
    let mut index = 0;
    let mut distance: u64 = 0;

    for target in input.trim().bytes() {
        let (next, step) = find_next_color(TRACK, index, target);
        index = next;
        distance += step as u64;
    }

    distance
}

pub fn part2(input: &str) -> impl Display {
    let mut counts = count_colors(input);
    let mut index = 0;
    let mut distance: u64 = 0;

    while let Some(color) = find_best_color(index, &counts) {
        let (next, step) = find_next_color(TRACK, index, color as u8);
        index = next;
        distance += step as u64;
        *counts.get_mut(&color).unwrap() -= 1;
    }

    distance
}
