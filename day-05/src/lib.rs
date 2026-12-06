mod commands;

use commands::{Command, convert_strings_to_commands, execute, execute_limited, parse_buttons};
use std::collections::HashSet;
use std::fmt::Display;

fn build_sequences(commands_count: usize, max_presses: usize) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    let mut last_level: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..max_presses {
        let mut next_level = Vec::new();
        for sequence in &last_level {
            for command in 0..commands_count {
                let mut extended = sequence.clone();
                extended.push(command);
                next_level.push(extended);
            }
        }
        all.extend(next_level.iter().cloned());
        last_level = next_level;
    }
    all
}

fn collect_after_presses(
    output: &str,
    presses_left: usize,
    commands: &[Command],
    found: &mut HashSet<u128>,
    explored: &mut HashSet<(String, usize)>,
) {
    if presses_left == 0 {
        found.insert(output.parse().expect("display is not a number"));
        return;
    }
    if !explored.insert((output.to_string(), presses_left)) {
        return;
    }
    for command in commands {
        let next = execute_limited(output, command);
        if next == output {
            continue;
        }
        collect_after_presses(&next, presses_left - 1, commands, found, explored);
    }
}

pub fn part1(input: &str) -> impl Display {
    let buttons = parse_buttons(input);
    let commands = convert_strings_to_commands(&buttons);
    let mut reachable: Vec<u128> = Vec::new();

    for sequence in build_sequences(commands.len(), 3) {
        let mut output = "0".to_string();
        for &index in &sequence {
            output = execute(&output, &commands[index]);
        }
        let value: u128 = output.parse().expect("display is not a number");
        if !reachable.contains(&value) {
            reachable.push(value);
        }
    }

    reachable.iter().sum::<u128>()
}

pub fn part2(input: &str) -> impl Display {
    let buttons = parse_buttons(input);
    let commands = convert_strings_to_commands(&buttons);
    let mut reachable: HashSet<u128> = HashSet::from([0]);

    for presses in 1.. {
        let mut after_presses = HashSet::new();
        let mut explored = HashSet::new();
        collect_after_presses("0", presses, &commands, &mut after_presses, &mut explored);

        let known = reachable.len();
        reachable.extend(after_presses);
        if reachable.len() == known {
            break;
        }
    }

    reachable.iter().sum::<u128>()
}
