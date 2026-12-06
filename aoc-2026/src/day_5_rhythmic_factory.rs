#![cfg(test)]
use crate::utils::get_input_string;
use std::collections::HashSet;

use regex::Regex;

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
enum Command {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Command {
    pub fn new(input: &str) -> Self {
        let re = Regex::new(r"\[oct\]").unwrap();
        if re.is_match(input) {
            return Self::Octal;
        };
        let re = Regex::new(r"\[bksp\]").unwrap();
        if re.is_match(input) {
            return Self::Backspace;
        };
        let re = Regex::new(r"\[(\d)\->(\d)\]").unwrap();
        if re.is_match(input) {
            let mut input_iter = input.chars();
            let first = input_iter.nth(1).unwrap().to_string().parse().unwrap();
            let second = input_iter.nth(2).unwrap().to_string().parse().unwrap();

            return Self::Replace(first, second);
        };

        let re = Regex::new(r"\[/(\d)\]").unwrap();
        if re.is_match(input) {
            let first = input
                .chars()
                .nth(2)
                .unwrap()
                .to_string()
                .parse::<usize>()
                .unwrap();

            return Self::Divide(first);
        };

        let re = Regex::new(r"\[\*(\d)\]").unwrap();
        if re.is_match(input) {
            let first = input
                .chars()
                .nth(2)
                .unwrap()
                .to_string()
                .parse::<usize>()
                .unwrap();

            return Self::Multiply(first);
        };

        let re = Regex::new(r"\[(\d)\]").unwrap();
        if let Some(groups) = re.captures(input) {
            let first = groups.get(0).unwrap();
            let first = first
                .as_str()
                .chars()
                .nth(1)
                .unwrap()
                .to_string()
                .parse::<usize>()
                .unwrap();

            return Self::Append(first);
        };

        unreachable!()
    }
}

#[derive(Clone)]
struct Microwave {
    number: usize,
}

impl Microwave {
    pub fn new() -> Self {
        Self { number: 0 }
    }

    pub fn apply(&mut self, command: &Command) -> bool {
        let old_number = self.number;
        match command {
            Command::Append(new_number) => {
                let mut old_number = if self.number == 0 {
                    String::new()
                } else {
                    self.number.to_string()
                };

                old_number.push_str(&new_number.to_string());
                self.number = old_number.parse().unwrap();
            }
            Command::Multiply(new_number) => self.number *= new_number,
            Command::Divide(new_number) => self.number /= new_number,
            Command::Replace(a, b) => {
                let old_number = self.number.to_string();
                let a = a.to_string();
                let b = b.to_string();
                let new_number = old_number.replace(&a, &b);
                self.number = new_number.parse().unwrap();
            }
            Command::Octal => {
                let mut new_number = String::new();
                while self.number > 0 {
                    let reminder = self.number.rem_euclid(8);
                    new_number.push_str(&reminder.to_string());
                    self.number /= 8;
                }
                if new_number.is_empty() {
                    self.number = 0;
                } else {
                    new_number = new_number.chars().rev().collect();
                    self.number = new_number.parse().unwrap();
                }
            }
            Command::Backspace => {
                let mut new_number = self.number.to_string();
                new_number.pop();
                if new_number.is_empty() {
                    self.number = 0;
                } else {
                    self.number = new_number.parse().unwrap();
                }
            }
        }
        if self.number > 9999 {
            self.number = old_number;
            false
        } else {
            true
        }
    }
}

fn try_next(mut previous: Vec<Command>, pool: &HashSet<Command>, output: &mut HashSet<usize>) {
    for item in pool {
        previous.push(*item);
        let mut microwave = Microwave::new();
        for command in &previous {
            microwave.apply(command);
        }
        output.insert(microwave.number);
        if previous.len() < 3 {
            try_next(previous.clone(), pool, output);
        }
        previous.pop();
    }
}

fn try_next_max(previous: Microwave, pool: &HashSet<Command>, output: &mut HashSet<usize>) {
    for command in pool {
        let mut next = previous.clone();
        if next.apply(command) && output.insert(next.number) {
            try_next_max(next, pool, output);
        }
    }
}

fn parse_buttons(input: &str) -> HashSet<Command> {
    let split = input.split(' ');
    split.map(Command::new).collect()
}

#[test]
fn test_for_1() {
    let buttons = ["[9]", "[oct]", "[bksp]"].iter().map(|x| Command::new(x));
    let mut microwave = Microwave::new();
    for button in buttons {
        microwave.apply(&button);
    }
    assert_eq!(1, microwave.number)
}

#[test]
fn example() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let pool = parse_buttons(input);
    let mut output = HashSet::new();
    try_next(Vec::new(), &pool, &mut output);
    let mut output: Vec<usize> = output.into_iter().collect();
    output.sort();
    println!("{:?}", output);
    let sum: usize = output.iter().sum();
    assert_eq!(4268, sum);

    let mut output = HashSet::new();
    try_next_max(Microwave::new(), &pool, &mut output);
    let sum: usize = output.iter().sum();
    assert_eq!(35332647, sum)
}

#[test]
fn task() {
    let input = get_input_string("fancy_microwave.txt");
    let pool = parse_buttons(&input);
    let mut output = HashSet::new();
    try_next(Vec::new(), &pool, &mut output);
    let sum: usize = output.iter().sum();
    assert_eq!(22644, sum);

    let mut output = HashSet::new();
    try_next_max(Microwave::new(), &pool, &mut output);
    let sum: usize = output.iter().sum();
    assert_eq!(39659180, sum);
}
