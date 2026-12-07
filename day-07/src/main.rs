use day_07::part1;

fn main() {
    let input = std::fs::read_to_string("day-07/input/input.txt")
        .expect("missing day-07/input/input.txt");
    println!("Part 1: {}", part1(&input));
    // println!("Part 2: {}", part2(&input));
}
