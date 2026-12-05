#![cfg(test)]
use std::collections::HashSet;

use crate::utils::get_input_string;

#[derive(Clone)]
struct Line {
    pub row: usize,
    pub length: usize,
}

fn count_squares(input: &str) -> usize {
    let row = input.split('\n').next().unwrap();
    let rows = input.split('\n').enumerate();

    let mut n_squares = 0;
    const FILL_VALUE: Vec<Line> = Vec::new();
    let mut aboves = vec![FILL_VALUE; row.len()];
    for (r, row_str) in rows {
        for (index, char) in row_str.chars().enumerate() {
            if char == '.' {
                continue;
            }
            let above = aboves.get_mut(index).unwrap();
            for (end_index, char) in row_str.chars().enumerate().skip(index + 1) {
                if char == '.' {
                    continue;
                }
                let size = end_index - index;
                for line in above.iter() {
                    if let Some(y_size) = r.checked_sub(line.row)
                        && line.length == size
                        && y_size == size
                    {
                        n_squares += 1
                    }
                }
                above.push(Line {
                    row: r,
                    length: size,
                });
            }
        }
    }

    n_squares
}

#[derive(PartialEq, Debug, Clone, Eq, Hash)]
struct Vec2 {
    pub x: isize,
    pub y: isize,
}

fn count_rotated_squares(input: &str) -> usize {
    let rows = input.split('\n').enumerate();

    let mut points = Vec::new();
    for (row_index, row) in rows {
        for (col_index, item) in row.chars().enumerate() {
            if item == '.' {
                continue;
            }
            let current_point = Vec2 {
                x: col_index as isize,
                y: row_index as isize,
            };

            points.push(current_point);
        }
    }

    let mut squares: HashSet<[Vec2; 4]> = HashSet::new();
    for point in &points {
        let candidate_points = points
            .iter()
            .filter(|this| this.x <= point.x && this.y <= point.y && &point != this);
        for candidate in candidate_points {
            // println!("{:?} -> {:?}", point, candidate);
            let x_diff = candidate.x - point.x;
            let y_diff = candidate.y - point.y;
            let target_1_x = candidate.x - y_diff;
            let target_1_y = candidate.y + x_diff;
            let Some(target_1) = points
                .iter()
                .find(|this| this.x == target_1_x && this.y == target_1_y)
            else {
                continue;
            };
            // println!("target_1: ({},{})=={:?}", target_1_x, target_1_y, target_1);

            let target_2_x = target_1_x - x_diff;
            let target_2_y = target_1_y - y_diff;
            let Some(target_2) = points
                .iter()
                .find(|this| this.x == target_2_x && this.y == target_2_y)
            else {
                continue;
            };

            let mut values = [
                point.clone(),
                candidate.clone(),
                target_1.clone(),
                target_2.clone(),
            ];
            // println!("{:?}", values);
            values.sort_by(|a, b| {
                let compare = a.y.cmp(&b.y);
                match compare {
                    std::cmp::Ordering::Equal => a.x.cmp(&b.x),
                    value => value,
                }
            });
            squares.insert(values);
        }
    }
    // println!("{:?}", squares);

    squares.len()
}

#[test]
fn test_example_1_1() {
    let input = "#...#
.....
.....
.....
#...#";
    let output = count_squares(input);

    assert_eq!(output, 1);

    let output = count_rotated_squares(input);

    assert_eq!(output, 1)
}

#[test]
fn test_example_1_2() {
    let input = ".#..#
.....
.....
.#..#
.....";
    let output = count_squares(input);
    assert_eq!(output, 1)
}

#[test]
fn test_example_1_3() {
    let input = ".....
.....
.##..
.##..
.....";
    let output = count_squares(input);
    assert_eq!(output, 1)
}

#[test]
fn test_example_2_1() {
    let input = "#..#
.##.
.##.
#..#";
    let output = count_squares(input);
    assert_eq!(output, 2)
}

#[test]
fn test_example_2_2() {
    let input = "#...#
.....
..#.#
.....
#.#.#";
    let output = count_squares(input);
    assert_eq!(output, 2)
}

#[test]
fn test_example_2_3() {
    let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    let output = count_squares(input);
    assert_eq!(output, 2)
}

#[test]
fn test_example_2_4() {
    let input = ".##..
.##.#
.....
#.##.
..##.";
    let output = count_squares(input);
    assert_eq!(output, 2)
}

#[test]
fn test_example_5_1() {
    let input = "#.#.#
.....
#.#.#
.....
#.#.#";
    let output = count_squares(input);
    assert_eq!(output, 5)
}

#[test]
fn test_example_30_1() {
    let input = "#####
#####
#####
#####
#####";
    let output = count_squares(input);
    assert_eq!(output, 30)
}

#[test]
fn task() {
    let input = get_input_string("forest.txt");
    let output = count_squares(&input);
    assert_eq!(output, 400);

    // let output = count_rotated_squares(&input);
    // assert_eq!(output, 2228)
}

#[test]
fn part_2_1_2() {
    let input = ".#...
....#
.....
#....
...#.";
    let output = count_rotated_squares(input);
    assert_eq!(output, 1)
}

#[test]
fn part_2_6_2() {
    let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    let output = count_rotated_squares(input);
    assert_eq!(output, 6)
}

#[test]
fn part_2_5_1() {
    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    let output = count_rotated_squares(input);
    assert_eq!(output, 5)
}

#[test]
fn part_2_196() {
    let input = "#######
#######
#######
#######
#######
#######
#######";
    let output = count_rotated_squares(input);
    assert_eq!(output, 196)
}
