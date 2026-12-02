#![cfg(test)]
use crate::utils::get_input_string;
use std::collections::HashMap;

fn determine_distance(instruction: &str) -> usize {
    let positions = "roygbv";
    let mut lookup_table = HashMap::new();
    for (start_index, start) in positions.chars().enumerate() {
        for (end_index, end) in positions.chars().enumerate() {
            let distance = match end_index.checked_sub(start_index) {
                Some(_distance) if end_index == start_index => positions.len(),
                Some(distance) => distance,
                None => positions.len() - start_index + end_index,
            };
            lookup_table.insert((start, end), distance);
            // println!("{} + {} -> {}", start, end, distance)
        }
    }

    let mut current_position = 'r';
    let mut total_distance = 0;
    for next_position in instruction.chars() {
        total_distance += lookup_table
            .get(&(current_position, next_position))
            .unwrap();
        current_position = next_position;
    }

    total_distance
}

fn determine_optimized_distance(instructions: &str) -> usize {
    let mut sorted_instructions: Vec<char> = instructions.chars().collect();
    let mut sorting_map = HashMap::new();
    let positions = "roygbv";
    for (index, char) in positions.chars().enumerate() {
        sorting_map.insert(char, index);
    }
    sorting_map.insert('r', 10000);
    // we need r to appear first, and afterwards sorted with the largest index first.

    sorted_instructions.sort_by(|a, b| {
        let a_weight = sorting_map.get(a).unwrap();
        let b_weight = sorting_map.get(b).unwrap();
        b_weight.cmp(a_weight)
    });
    let input = sorted_instructions.into_iter().collect::<String>();
    // println!("{}", input);
    determine_distance(&input)
}

#[test]
fn test_obbvb() {
    let instruction = "obbvb";
    let distance = determine_distance(instruction);
    assert_eq!(distance, 16)
}

#[test]
fn test_roygbv() {
    let instruction = "roygbv";
    let distance = determine_distance(instruction);
    assert_eq!(distance, 11)
}

#[test]
fn test_vbgyor() {
    let instruction = "vbgyor";
    let distance = determine_distance(instruction);
    assert_eq!(distance, 30)
}

#[test]
fn test_vvvvvv() {
    let instruction = "vvvvvv";
    let distance = determine_distance(instruction);
    assert_eq!(distance, 35)
}

#[test]
fn task() {
    let instructions = get_input_string("robot_instructions.txt");
    let distance = determine_distance(&instructions);
    assert_eq!(distance, 3411);
    let distance = determine_optimized_distance(&instructions);
    assert_eq!(distance, 5623);
}

#[test]
fn test_optimized_rybryb() {
    let instructions = "rybryb";
    let distance = determine_optimized_distance(instructions);
    assert_eq!(distance, 32)
}

#[test]
fn test_optimized_vrvbvg() {
    let instructions = "vrvbvg";
    let distance = determine_optimized_distance(instructions);
    assert_eq!(distance, 33)
}

#[test]
fn test_optimized_groovyyoyo() {
    let instructions = "groovyyoyo";
    let distance = determine_optimized_distance(instructions);
    assert_eq!(distance, 55)
}

#[test]
fn test_optimized_roygbvroygbvroygbv() {
    let instructions = "roygbvroygbvroygbv";
    let distance = determine_optimized_distance(instructions);
    assert_eq!(distance, 103)
}
