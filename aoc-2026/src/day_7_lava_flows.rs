#![cfg(test)]
use crate::utils::get_input_string;
use nalgebra::{DMatrix, DVector};
use regex::Regex;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
enum Command {
    Absolute(String, [isize; 2]),
    Relative(String, [isize; 2], String),
    Center(String, String, String),
}

impl Command {
    pub fn new(input: &str) -> Self {
        let re = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let y = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            return Command::Absolute(id, [x, y]);
        }
        let re = Regex::new(r"([A-Z]+) is ([\-\+]\d+),([\-\+]\d+) from ([A-Z]+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let y = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let other_id = iterator.next().unwrap().unwrap().as_str().to_owned();
            return Command::Relative(id, [x, y], other_id);
        }
        let re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().to_owned();
            let y = iterator.next().unwrap().unwrap().as_str().to_owned();
            return Command::Center(id, x, y);
        }
        unreachable!()
    }
    #[allow(dead_code)]
    fn key(&self) -> &str {
        match self {
            Command::Absolute(key, _) => key,
            Command::Relative(key, _, _) => key,
            Command::Center(key, _, _) => key,
        }
    }
}

fn find_in_input(input: &str, target: &str) -> [isize; 2] {
    let splits = input.split('\n');
    let mut information = Vec::new();
    for split in splits {
        let command = Command::new(split);
        information.push(command);
    }
    let mut relevant = HashSet::new();
    let mut relevant_commands = Vec::new();
    let mut new = find_relevant(
        &mut information,
        &mut relevant,
        &mut relevant_commands,
        target,
    );
    while !new.is_empty() {
        let mut next = HashSet::new();
        for item in new {
            next.extend(find_relevant(
                &mut information,
                &mut relevant,
                &mut relevant_commands,
                &item,
            ));
        }
        new = next;
    }
    let relevant: Vec<String> = relevant.drain().collect();
    let n_equations = relevant_commands.len();
    let n_variables = relevant.len();
    let mut matrix: DMatrix<f64> = DMatrix::zeros(n_equations, n_variables);
    let mut b_x: DVector<f64> = DVector::zeros(n_equations);
    let mut b_y: DVector<f64> = DVector::zeros(n_equations);
    let string_to_index: HashMap<&String, usize> =
        HashMap::from_iter(relevant.iter().enumerate().map(|(i, x)| (x, i)));
    for (eq_index, equation) in relevant_commands.iter().enumerate() {
        match equation {
            Command::Absolute(key, [x, y]) => {
                let key_index = *string_to_index.get(key).unwrap();
                matrix[(eq_index, key_index)] = 1.0;
                b_x[eq_index] = *x as f64;
                b_y[eq_index] = *y as f64;
            }
            Command::Relative(key, [x, y], other) => {
                let key_index = *string_to_index.get(key).unwrap();
                let other_index = *string_to_index.get(other).unwrap();

                matrix[(eq_index, key_index)] = 1.0;
                matrix[(eq_index, other_index)] = -1.0;
                b_x[eq_index] = *x as f64;
                b_y[eq_index] = *y as f64;
            }
            Command::Center(key, a, b) => {
                let key_index = *string_to_index.get(key).unwrap();
                let a_index = *string_to_index.get(a).unwrap();
                let b_index = *string_to_index.get(b).unwrap();

                matrix[(eq_index, key_index)] = 1.0;
                matrix[(eq_index, a_index)] = -0.5;
                matrix[(eq_index, b_index)] = -0.5;
            }
        }
    }
    let pinv = &matrix.pseudo_inverse(0.00001).unwrap();
    let x = pinv * b_x;
    let y = pinv * b_y;
    let solution_index = relevant.iter().position(|x| x == target).unwrap();
    let coord_x = x[solution_index].round() as isize;
    let coord_y = y[solution_index].round() as isize;
    [coord_x, coord_y]
}

fn find_relevant(
    information: &mut Vec<Command>,
    found: &mut HashSet<String>,
    commands: &mut Vec<Command>,
    searching: &str,
) -> HashSet<String> {
    let mut new_locations = HashSet::new();
    if !found.insert(searching.to_owned()) {
        return new_locations;
    }

    let new_commands = information.extract_if(.., |command| match command {
        Command::Absolute(key, _) if key == searching => true,
        Command::Relative(key, _, other) if (key == searching || other == searching) => {
            new_locations.insert(key.to_string());
            new_locations.insert(other.to_string());
            true
        }
        Command::Center(key, a, b) if (key == searching || a == searching || b == searching) => {
            new_locations.insert(key.to_string());
            new_locations.insert(a.to_string());
            new_locations.insert(b.to_string());
            true
        }
        _ => false,
    });
    commands.extend(new_commands);

    new_locations
}

#[test]
fn example() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    let [x, y] = find_in_input(input, "SHOVEL");
    assert_eq!(x, 10185);
    assert_eq!(y, 13797);
}

#[test]
fn task() {
    let input = get_input_string("shovel_location.txt");
    let [x, y] = find_in_input(&input, "SHOVEL");

    assert_eq!(x, 10976);
    assert_eq!(y, 14391);

    let [x, y] = find_in_input(&input, "X");
    assert_eq!(x, 14912);
    assert_eq!(y, 13324);
}
