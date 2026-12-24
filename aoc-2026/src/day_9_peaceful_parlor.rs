#![cfg(test)]
use crate::utils::get_input_string;
use ndarray::Array2;
use std::fmt::Debug;
use strum::{EnumIter, IntoEnumIterator};

#[derive(PartialEq, Clone, EnumIter)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BendF,
    Bend7,
    BendL,
    BendJ,
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let alias = match self {
            Self::Damaged => '.',
            Self::Obstruction => '#',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::BendF => 'F',
            Self::Bend7 => '7',
            Self::BendL => 'L',
            Self::BendJ => 'J',
        };
        write!(f, "{}", alias)
    }
}

enum Direction {
    Left,
    Bottom,
    Right,
    Top,
}

enum TileStatus {
    Must,
    Allowed,
    Disallowed,
}

impl Tile {
    fn new(alias: char) -> Self {
        match alias {
            '.' => Self::Damaged,
            '#' => Self::Obstruction,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::BendF,
            '7' => Self::Bend7,
            'L' => Self::BendL,
            'J' => Self::BendJ,
            thing => panic!("Unrecognized character {thing}"),
        }
    }
    fn update(
        &mut self,
        left: Option<Self>,
        bot: Option<Self>,
        right: Option<Self>,
        top: Option<Self>,
    ) -> bool {
        if !matches!(self, Self::Damaged) {
            return false;
        }
        let left = left.map_or(Some(false), |x| x.connects(&Direction::Right));
        let bot = bot.map_or(Some(false), |x| x.connects(&Direction::Top));
        let right = right.map_or(Some(false), |x| x.connects(&Direction::Left));
        let top = top.map_or(Some(false), |x| x.connects(&Direction::Bottom));
        let new = match (left, bot, right, top) {
            (Some(false), Some(false), Some(false), Some(false)) => {
                panic!("created a complete obstruction")
            }
            (Some(false), Some(true) | None, Some(false), Some(true) | None) => Tile::Vertical,
            (Some(false) | None, Some(true), Some(false) | None, Some(true)) => Tile::Vertical,
            (Some(true) | None, Some(false), Some(true) | None, Some(false)) => Tile::Horizontal,
            (Some(true), Some(false) | None, Some(true), Some(false) | None) => Tile::Horizontal,
            (Some(false), Some(true) | None, Some(true) | None, Some(false)) => Tile::BendF,
            (Some(false) | None, Some(true), Some(true), Some(false) | None) => Tile::BendF,
            (Some(true) | None, Some(true) | None, Some(false), Some(false)) => Tile::Bend7,
            (Some(true), Some(true), Some(false) | None, Some(false) | None) => Tile::Bend7,
            (Some(false), Some(false), Some(true) | None, Some(true) | None) => Tile::BendL,
            (Some(false) | None, Some(false) | None, Some(true), Some(true)) => Tile::BendL,
            (Some(true) | None, Some(false), Some(false), Some(true) | None) => Tile::BendJ,
            (Some(true), Some(false) | None, Some(false) | None, Some(true)) => Tile::BendJ,
            (_, _, _, _) => return false,
        };
        if new == *self {
            false
        } else {
            *self = new;
            true
        }
    }
    fn list_options(
        left: Option<Self>,
        bot: Option<Self>,
        right: Option<Self>,
        top: Option<Self>,
    ) -> Vec<Self> {
        todo!()
    }

    fn allowed(
        &self,
        left: Option<bool>,
        bot: Option<bool>,
        right: Option<bool>,
        top: Option<bool>,
    ) -> TileStatus {
        match self {
            Tile::Obstruction => TileStatus::Disallowed, // We never make new obstructions,
            Tile::Damaged => TileStatus::Disallowed,
            Tile::Vertical => match [left, bot, right, top] {
                [
                    Some(false) | None,
                    Some(true),
                    Some(false) | None,
                    Some(true),
                ] => TileStatus::Must,
                [
                    Some(false) | None,
                    Some(true) | None,
                    Some(false) | None,
                    Some(true) | None,
                ] => TileStatus::Allowed,
                [_, _, _, _] => TileStatus::Disallowed,
            },
            Tile::Horizontal => match [left, bot, right, top] {
                [
                    Some(true),
                    Some(false) | None,
                    Some(true),
                    Some(false) | None,
                ] => TileStatus::Must,
                [
                    Some(true) | None,
                    Some(false) | None,
                    Some(true) | None,
                    Some(false) | None,
                ] => TileStatus::Allowed,
                [_, _, _, _] => TileStatus::Disallowed,
            },
            Tile::BendF => match [left, bot, right, top] {
                [
                    Some(false) | None,
                    Some(true),
                    Some(true),
                    Some(false) | None,
                ] => TileStatus::Must,
                [
                    Some(false) | None,
                    Some(true) | None,
                    Some(true) | None,
                    Some(false) | None,
                ] => TileStatus::Allowed,
                [_, _, _, _] => TileStatus::Disallowed,
            },
            Tile::Bend7 => match [left, bot, right, top] {
                [
                    Some(true),
                    Some(true),
                    Some(false) | None,
                    Some(false) | None,
                ] => TileStatus::Must,
                [
                    Some(true) | None,
                    Some(true) | None,
                    Some(false) | None,
                    Some(false) | None,
                ] => TileStatus::Allowed,
                [_, _, _, _] => TileStatus::Disallowed,
            },
            Tile::BendL => match [left, bot, right, top] {
                [
                    Some(false) | None,
                    Some(false) | None,
                    Some(true),
                    Some(true),
                ] => TileStatus::Must,
                [
                    Some(false) | None,
                    Some(false) | None,
                    Some(true) | None,
                    Some(true) | None,
                ] => TileStatus::Must,
                [_, _, _, _] => TileStatus::Disallowed,
            },
            Tile::BendJ => match [left, bot, right, top] {
                [
                    Some(true),
                    Some(false) | None,
                    Some(false) | None,
                    Some(true),
                ] => TileStatus::Must,
                [
                    Some(true) | None,
                    Some(false) | None,
                    Some(false) | None,
                    Some(true) | None,
                ] => TileStatus::Allowed,
                [_, _, _, _] => TileStatus::Disallowed,
            },
        }
    }
    /// Returns whether self connects to direction
    fn connects(&self, direction: &Direction) -> Option<bool> {
        use Direction::*;
        use Tile::*;
        match (self, direction) {
            (Damaged, _) => None,
            (Obstruction, _) => Some(false),
            (Vertical, Top) => Some(true),
            (Vertical, Bottom) => Some(true),
            (Horizontal, Left) => Some(true),
            (Horizontal, Right) => Some(true),
            (BendF, Bottom) => Some(true),
            (BendF, Right) => Some(true),
            (Bend7, Bottom) => Some(true),
            (Bend7, Left) => Some(true),
            (BendL, Top) => Some(true),
            (BendL, Right) => Some(true),
            (BendJ, Top) => Some(true),
            (BendJ, Left) => Some(true),
            (_, _) => Some(false),
        }
    }

    fn score(&self) -> usize {
        match self {
            Self::Obstruction => 0,
            Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::BendF => 5,
            Self::Bend7 => 7,
            Self::BendL => 11,
            Self::BendJ => 13,
        }
    }
}

fn read_mainboard(input: &str) -> Array2<Tile> {
    let rows = input.split('\n');
    let height = rows.clone().count();
    let row = rows.clone().next().unwrap();
    let width = row.len();

    let mut output = Array2::from_shape_simple_fn((height, width), || Tile::Damaged);

    for (r, row) in rows.enumerate() {
        for (c, alias) in row.chars().enumerate() {
            output[[r, c]] = Tile::new(alias);
        }
    }
    output
}

fn finish_mainboard(mainboard: &mut Array2<Tile>) {
    let mut updates = true;
    while updates {
        updates = false;
        for r in 0..mainboard.dim().0 {
            for c in 0..mainboard.dim().1 {
                let top = if let Some(above_index) = r.checked_sub(1) {
                    mainboard.get([above_index, c]).cloned()
                } else {
                    None
                };
                let bot = mainboard.get([r + 1, c]).cloned();
                let left = if let Some(left_index) = c.checked_sub(1) {
                    mainboard.get([r, left_index]).cloned()
                } else {
                    None
                };
                let right = mainboard.get([r, c + 1]).cloned();
                updates |= mainboard
                    .get_mut([r, c])
                    .map(|x| x.update(left, bot, right, top))
                    .unwrap();
            }
        }
    }
}

fn score_mainboard(mainboard: &Array2<Tile>) -> usize {
    let mut total = 0;
    for ((r, c), item) in mainboard.indexed_iter() {
        let multiplier = r + 1 + c * 1000;
        total += item.score() * multiplier;
    }
    total
}

#[test]
fn example_1() {
    let input = "...#..
......
F...F.
L..7..
......
...#..";
    let mut mainboard = read_mainboard(input);
    println!("{mainboard:?}");
    finish_mainboard(&mut mainboard);
    println!("{mainboard:?}");
    let score = score_mainboard(&mainboard);
    assert_eq!(score, 290521);
}

#[test]
fn example_2() {
    let input = "F-7
|#|
L-J";
    let mainboard = read_mainboard(input);
    let score = score_mainboard(&mainboard);
    assert_eq!(score, 50104);
}

#[test]
fn example_3() {
    let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    let mut mainboard = read_mainboard(input);
    finish_mainboard(&mut mainboard);
    let score = score_mainboard(&mainboard);
    assert_eq!(score, 1853455);
}

#[test]
fn task() {
    let input = get_input_string("peaceful_parlor.txt");
    let mut mainboard = read_mainboard(&input);
    finish_mainboard(&mut mainboard);
    let score = score_mainboard(&mainboard);
    assert_eq!(score, 8055225925);
}
