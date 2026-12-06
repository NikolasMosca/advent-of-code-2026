use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Display;

type Lights = HashMap<u64, HashSet<u64>>;

fn parse_lights(input: &str) -> Lights {
    let mut lights: Lights = HashMap::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (id, neighbours) = line.split_once('-').expect("line without a dash");
        let id: u64 = id.trim().parse().expect("light id is not a number");
        for neighbour in neighbours.split(',') {
            let neighbour: u64 = neighbour.trim().parse().expect("light id is not a number");
            lights.entry(id).or_default().insert(neighbour);
            lights.entry(neighbour).or_default().insert(id);
        }
    }
    lights
}

fn find_corners(lights: &Lights) -> Vec<u64> {
    let mut corners: Vec<u64> = lights
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    corners.sort();
    corners
}

/// Shortest path from `start` to `goal`, both included.
fn shortest_path(lights: &Lights, start: u64, goal: u64) -> Vec<u64> {
    let mut came_from: HashMap<u64, u64> = HashMap::new();
    let mut visited: HashSet<u64> = HashSet::from([start]);
    let mut queue: VecDeque<u64> = VecDeque::from([start]);

    while let Some(current) = queue.pop_front() {
        if current == goal {
            break;
        }
        for &next in &lights[&current] {
            if visited.insert(next) {
                came_from.insert(next, current);
                queue.push_back(next);
            }
        }
    }

    let mut path = vec![goal];
    while let Some(&previous) = came_from.get(path.last().unwrap()) {
        path.push(previous);
    }
    path.reverse();
    path
}

fn middle_of(path: &[u64]) -> u64 {
    path[path.len() / 2]
}

pub fn part1(input: &str) -> impl Display {
    let lights = parse_lights(input);
    let corners = find_corners(&lights);
    assert_eq!(corners.len(), 4, "a square grid has exactly 4 corners");

    // The two corners closest to the first one share a side with it; the farthest is opposite.
    let first = corners[0];
    let mut others: Vec<(usize, u64)> = corners[1..]
        .iter()
        .map(|&corner| (shortest_path(&lights, first, corner).len(), corner))
        .collect();
    others.sort();
    let (side_mate, other_side_a, other_side_b) = (others[0].1, others[1].1, others[2].1);

    // Middle light of two opposite sides, then the middle of the path joining them.
    let side_one = shortest_path(&lights, first, side_mate);
    let side_two = shortest_path(&lights, other_side_a, other_side_b);
    let across = shortest_path(&lights, middle_of(&side_one), middle_of(&side_two));
    middle_of(&across)
}

/// Number of wires between `start` and every light reachable from it.
fn distances_from(lights: &Lights, start: u64) -> HashMap<u64, i64> {
    let mut distances: HashMap<u64, i64> = HashMap::from([(start, 0)]);
    let mut queue: VecDeque<u64> = VecDeque::from([start]);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[&current] + 1;
        for &next in &lights[&current] {
            if let Entry::Vacant(slot) = distances.entry(next) {
                slot.insert(next_distance);
                queue.push_back(next);
            }
        }
    }
    distances
}

fn manhattan(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// Positions on the plane whose distance from each reference point matches the given distance.
fn positions_matching(references: &[((i64, i64), i64)]) -> Vec<(i64, i64)> {
    let (first, first_distance) = references[0];
    let mut positions: Vec<(i64, i64)> = Vec::new();
    for dx in -first_distance..=first_distance {
        let dy = first_distance - dx.abs();
        for y_offset in [dy, -dy] {
            let candidate = (first.0 + dx, first.1 + y_offset);
            let matches_all = references
                .iter()
                .all(|&(point, distance)| manhattan(candidate, point) == distance);
            if matches_all && !positions.contains(&candidate) {
                positions.push(candidate);
            }
        }
    }
    positions
}

/// Coordinates of `target`, given the coordinates of three anchor lights.
/// Wire distances on the grid act like a sonar: the distances to the three anchors locate the
/// lights on the border (corners and sides) that have a single matching position, and those
/// border lights then act as extra anchors to pin down the target.
pub fn locate(input: &str, anchors: [(u64, (i64, i64)); 3], target: u64) -> String {
    let lights = parse_lights(input);
    let from_anchors: Vec<HashMap<u64, i64>> = anchors
        .iter()
        .map(|&(id, _)| distances_from(&lights, id))
        .collect();
    let from_target = distances_from(&lights, target);

    let sonar = |light: u64| -> Vec<((i64, i64), i64)> {
        anchors
            .iter()
            .zip(&from_anchors)
            .map(|(&(_, position), distances)| (position, distances[&light]))
            .collect()
    };

    let mut references = sonar(target);
    for (&border_light, neighbours) in &lights {
        if neighbours.len() > 3 {
            continue;
        }
        let located = positions_matching(&sonar(border_light));
        if let [position] = located[..] {
            references.push((position, from_target[&border_light]));
        }
    }

    let positions = positions_matching(&references);
    assert_eq!(positions.len(), 1, "the references do not locate light {target} uniquely");
    format!("{},{}", positions[0].0, positions[0].1)
}

pub fn part2(input: &str) -> impl Display {
    locate(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}
