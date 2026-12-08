#![cfg(test)]
use crate::utils::get_input_string;
use regex::Regex;
use std::collections::HashMap;

#[derive(Debug)]
enum Command {
    Absolute([isize; 2]),
    Relative([isize; 2], String),
    Center(String, String),
}

impl Command {
    pub fn new(input: &str) -> (String, Self) {
        let re = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let y = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            return (id, Command::Absolute([x, y]));
        }
        let re = Regex::new(r"([A-Z]+) is ([\-\+]\d+),([\-\+]\d+) from ([A-Z]+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let y = iterator.next().unwrap().unwrap().as_str().parse().unwrap();
            let other_id = iterator.next().unwrap().unwrap().as_str().to_owned();
            return (id, Command::Relative([x, y], other_id));
        }
        let re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
        if let Some(groups) = re.captures(input) {
            let mut iterator = groups.iter();
            let _full = iterator.next();
            let id = iterator.next().unwrap().unwrap().as_str().to_owned();
            let x = iterator.next().unwrap().unwrap().as_str().to_owned();
            let y = iterator.next().unwrap().unwrap().as_str().to_owned();
            return (id, Command::Center(x, y));
        }
        unreachable!()
    }
}

fn find_location(
    id: String,
    map: &HashMap<String, Command>,
    locations: &mut HashMap<String, [isize; 2]>,
) -> [isize; 2] {
    if let Some(location) = locations.get(&id) {
        return *location;
    }
    let Some(command) = map.get(&id) else {
        println!("Could not find {:?}.", id);
        panic!()
    };
    let location = match command {
        Command::Absolute(location) => *location,
        Command::Relative(relative, origin) => {
            let origin = find_location(origin.to_owned(), map, locations);
            origin
                .iter()
                .zip(relative)
                .map(|(a, b)| a + b)
                .collect::<Vec<isize>>()
                .try_into()
                .unwrap()
        }
        Command::Center(a, b) => {
            let location_a = find_location(a.to_owned(), map, locations);
            let location_b = find_location(b.to_owned(), map, locations);
            location_a
                .iter()
                .zip(location_b)
                .map(|(a, b)| (a + b) / 2)
                .collect::<Vec<isize>>()
                .try_into()
                .unwrap()
        }
    };
    locations.insert(id, location);

    location
}

fn find_in_input(input: &str, target: &str) -> [isize; 2] {
    let splits = input.split('\n');
    let mut information = HashMap::new();
    for split in splits {
        let (id, command) = Command::new(split);
        information.insert(id, command);
    }
    find_location(target.to_owned(), &information, &mut HashMap::new())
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
    assert_eq!(x, 0);
    assert_eq!(y, 0);
}
