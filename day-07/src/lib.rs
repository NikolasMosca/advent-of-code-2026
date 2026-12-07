use regex::Regex;
use std::collections::HashMap;
use std::fmt::Display;

type Position = (i64, i64);

#[derive(Clone)]
enum Location {
    At(Position),
    From { origin: String, offset: Position },
    Between(String, String),
}

fn parse_locations(input: &str) -> HashMap<String, Location> {
    let at = Regex::new(r"^([A-Z]+) is at (-?\d+),(-?\d+)$").unwrap();
    let from = Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap();
    let between = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();

    let mut locations = HashMap::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(captures) = at.captures(line) {
            let position = (captures[2].parse().unwrap(), captures[3].parse().unwrap());
            locations.insert(captures[1].to_string(), Location::At(position));
        } else if let Some(captures) = from.captures(line) {
            let offset = (captures[2].parse().unwrap(), captures[3].parse().unwrap());
            let origin = captures[4].to_string();
            locations.insert(captures[1].to_string(), Location::From { origin, offset });
        } else if let Some(captures) = between.captures(line) {
            let location = Location::Between(captures[2].to_string(), captures[3].to_string());
            locations.insert(captures[1].to_string(), location);
        } else {
            panic!("unknown instruction: {line}");
        }
    }
    locations
}

/// Resolves `name` and its dependencies, and stores the result back as `Location::At`.
fn resolve(name: &str, locations: &mut HashMap<String, Location>) -> Position {
    let location = locations
        .get(name)
        .unwrap_or_else(|| panic!("unknown location: {name}"))
        .clone();

    let position = match location {
        Location::At(position) => return position,
        Location::From { origin, offset } => {
            let (x, y) = resolve(&origin, locations);
            (x + offset.0, y + offset.1)
        }
        Location::Between(first, second) => {
            let (first_x, first_y) = resolve(&first, locations);
            let (second_x, second_y) = resolve(&second, locations);
            assert!(
                (first_x + second_x) % 2 == 0 && (first_y + second_y) % 2 == 0,
                "midpoint of {first} and {second} is not on integer coordinates"
            );
            ((first_x + second_x) / 2, (first_y + second_y) / 2)
        }
    };

    locations.insert(name.to_string(), Location::At(position));
    position
}

pub fn part1(input: &str) -> impl Display {
    let mut locations = parse_locations(input);
    let (x, y) = resolve("SHOVEL", &mut locations);
    format!("{x},{y}")
}

pub fn part2(input: &str) -> impl Display {
    let _ = input;
    todo!("part 2")
}
