use regex::{Regex, RegexBuilder};
use std::fmt::Display;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn parse_barcodes(input: &str) -> Vec<&str> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

fn build_regex(barcode: &str) -> Regex {
    let pattern = format!("^{}$", barcode.replace('?', "."));
    RegexBuilder::new(&pattern)
        .size_limit(512 * 1024 * 1024)
        .build()
        .expect("invalid barcode pattern")
}

fn repeat_to_length(instructions: &str, length: usize) -> String {
    instructions.chars().cycle().take(length).collect()
}

fn known_colors(barcode: &str) -> Vec<char> {
    let mut colors = Vec::new();
    for color in barcode.chars().filter(|c| *c != '?') {
        if !colors.contains(&color) {
            colors.push(color);
        }
    }
    colors
}

fn next_combination(indexes: &mut [usize], colors_count: usize) -> bool {
    for index in indexes.iter_mut().rev() {
        if *index + 1 < colors_count {
            *index += 1;
            return true;
        }
        *index = 0;
    }
    false
}

fn build_template(barcode: &[char], size: usize) -> Option<Vec<Option<char>>> {
    let mut template = vec![None; size];
    for (position, &color) in barcode.iter().enumerate() {
        if color == '?' {
            continue;
        }
        let slot = position % size;
        match template[slot] {
            None => template[slot] = Some(color),
            Some(fixed) if fixed != color => return None,
            Some(_) => {}
        }
    }
    Some(template)
}

pub fn find_shortest_instructions(barcode: &str) -> (String, usize) {
    if let Some(invalid) = barcode.chars().find(|c| *c != '?' && !COLORS.contains(c)) {
        panic!("invalid barcode character: {invalid:?}");
    }

    let mut colors = known_colors(barcode);
    let first_size = colors.len().max(1);
    if colors.is_empty() {
        colors.push(COLORS[0]);
    }

    let chars: Vec<char> = barcode.chars().collect();
    let length = chars.len();
    let regex = build_regex(barcode);

    for size in first_size..=length {
        let Some(template) = build_template(&chars, size) else {
            continue;
        };
        let free_slots: Vec<usize> = (0..size).filter(|&slot| template[slot].is_none()).collect();

        let mut indexes = vec![0; free_slots.len()];
        loop {
            let mut candidate = template.clone();
            for (&slot, &index) in free_slots.iter().zip(&indexes) {
                candidate[slot] = Some(colors[index]);
            }
            let candidate: String = candidate.into_iter().flatten().collect();

            if regex.is_match(&repeat_to_length(&candidate, length)) {
                return (candidate, size);
            }
            if !next_combination(&mut indexes, colors.len()) {
                break;
            }
        }
    }

    panic!("empty barcode");
}

pub fn part1(input: &str) -> impl Display {
    parse_barcodes(input)
        .into_iter()
        .map(|barcode| find_shortest_instructions(barcode).1)
        .sum::<usize>()
}

pub fn part2(input: &str) -> impl Display {
    let barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    find_shortest_instructions(&barcode).1
}
