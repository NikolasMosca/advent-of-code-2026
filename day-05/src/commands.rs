use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Command {
    Add(String),
    Multiply(u128),
    Divide(u128),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

pub(crate) fn parse_buttons(input: &str) -> Vec<&str> {
    let button = Regex::new(r"\[[^\]]*\]").unwrap();
    button
        .find_iter(input)
        .map(|found| found.as_str())
        .collect()
}

pub(crate) fn convert_strings_to_commands(buttons: &[&str]) -> Vec<Command> {
    let add = Regex::new(r"^\[(\d+)\]$").unwrap();
    let multiply = Regex::new(r"^\[\*(\d+)\]$").unwrap();
    let divide = Regex::new(r"^\[/(\d+)\]$").unwrap();
    let replace = Regex::new(r"^\[(\d+)->(\d+)\]$").unwrap();
    let octal = Regex::new(r"^\[oct\]$").unwrap();
    let backspace = Regex::new(r"^\[bksp\]$").unwrap();

    buttons
        .iter()
        .map(|button| {
            if let Some(found) = add.captures(button) {
                Command::Add(found[1].to_string())
            } else if let Some(found) = multiply.captures(button) {
                Command::Multiply(found[1].parse().expect("number too large"))
            } else if let Some(found) = divide.captures(button) {
                Command::Divide(found[1].parse().expect("number too large"))
            } else if let Some(found) = replace.captures(button) {
                Command::Replace {
                    from: found[1].to_string(),
                    to: found[2].to_string(),
                }
            } else if octal.is_match(button) {
                Command::Octal
            } else if backspace.is_match(button) {
                Command::Backspace
            } else {
                panic!("unknown button: {button:?}");
            }
        })
        .collect()
}

pub(crate) fn execute(output: &str, command: &Command) -> String {
    match command {
        Command::Add(digits) => {
            if output == "0" {
                digits.clone()
            } else {
                format!("{output}{digits}")
            }
        }
        Command::Multiply(factor) => {
            let value: u128 = output.parse().expect("display is not a number");
            (value * factor).to_string()
        }
        Command::Divide(divisor) => {
            let value: u128 = output.parse().expect("display is not a number");
            value
                .checked_div(*divisor)
                .expect("division by zero")
                .to_string()
        }
        Command::Replace { from, to } => output.replace(from.as_str(), to),
        Command::Octal => {
            let value: u128 = output.parse().expect("display is not a number");
            format!("{value:o}")
        }
        Command::Backspace => {
            let mut digits = output.to_string();
            digits.pop();
            if digits.is_empty() {
                "0".to_string()
            } else {
                digits
            }
        }
    }
}

const MAX_DIGITS: usize = 4;

pub(crate) fn execute_limited(output: &str, command: &Command) -> String {
    let result = execute(output, command);
    if result.len() > MAX_DIGITS {
        output.to_string()
    } else {
        result
    }
}
