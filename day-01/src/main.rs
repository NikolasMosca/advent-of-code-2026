use day_01::{part1, part2};

fn main() {
    let input = std::fs::read_to_string("day-01/input/input.txt")
        .expect("missing day-01/input/input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
