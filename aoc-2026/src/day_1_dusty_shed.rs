#![cfg(test)]
use crate::utils::get_input_string;
use std::collections::HashMap;

fn count_ids(input: &str) -> Vec<(usize, usize)> {
    let ids = input.split('\n');
    let mut id_to_amount = HashMap::new();

    for id in ids.map(|x| x.parse::<usize>().unwrap()) {
        let count_option = id_to_amount.get_mut(&id);
        match count_option {
            None => {
                id_to_amount.insert(id, 1usize);
            }
            Some(count) => *count += 1,
        };
    }

    let mut sorted_list: Vec<(usize, usize)> = id_to_amount.into_iter().collect();
    sorted_list.sort_by(|(_, a), (_, b)| b.cmp(a)); // We'll put the largest items first
    sorted_list
}

fn max_3_ids(input: &str) -> usize {
    let sorted_list = count_ids(input);
    sorted_list.iter().map(|(id, _)| id).take(3).product()
}

fn min_3_ids(input: &str) -> usize {
    let sorted_list = count_ids(input);
    sorted_list.iter().rev().map(|(id, _)| id).take(3).product()
}

#[test]
fn test_example() {
    let example = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    let unique_ids = max_3_ids(example);
    assert_eq!(unique_ids, 186276)
}

#[test]
fn test_max_3_ids() {
    let input = get_input_string("category_ids.txt");
    let unique_ids = max_3_ids(&input);
    assert_eq!(unique_ids, 43206436)
}

#[test]
fn test_min_3_ids() {
    let input = get_input_string("category_ids.txt");
    let unique_ids = min_3_ids(&input);
    assert_eq!(unique_ids, 69086280)
}
