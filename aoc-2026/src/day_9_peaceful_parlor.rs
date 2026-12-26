#![cfg(test)]
use crate::utils::get_input_string;
use ndarray::Array2;
use std::{collections::HashSet, fmt::Debug};
use strum::EnumIter;

struct Snake {
    decisions: Vec<Decision>,
}
impl Snake {
    fn new(board: Array2<Tile>) -> Self {
        let mut history = HashSet::new();
        history.insert([0, 0]);
        board
            .indexed_iter()
            .map(|((r, c), x)| {
                if matches!(x, Tile::Obstruction) {
                    history.insert([r, c]);
                }
            })
            .count();
        Self {
            decisions: vec![Decision {
                board,
                history,
                other_options: Vec::new(),
                location: [0, 0],
                last_move: Direction::Bottom,
            }],
        }
    }

    fn next(&mut self) -> bool {
        let mut old = self.decisions.pop().unwrap();
        let old_tile = &old.board[old.location];
        let next_move = old_tile.next(&old.last_move);
        let new_location = next_move.next_location(old.location);
        let inverted_move = next_move.invert();

        let cur_tile = &old.board[new_location];
        let mut options = if matches!(cur_tile, Tile::Damaged) {
            let r = new_location[0];
            let c = new_location[1];
            let top = if let Some(above_index) = r.checked_sub(1) {
                old.board.get([above_index, c]).cloned()
            } else {
                None
            };
            let bot = old.board.get([r + 1, c]).cloned();
            let left = if let Some(left_index) = c.checked_sub(1) {
                old.board.get([r, left_index]).cloned()
            } else {
                None
            };
            let right = old.board.get([r, c + 1]).cloned();
            Tile::list_options(left, bot, right, top)
        } else {
            vec![cur_tile.clone()]
        };

        let _: Vec<Tile> = options
            .extract_if(.., |x| {
                let mut temp_board = old.board.clone();
                temp_board[new_location] = x.clone();
                finish_mainboard(&mut temp_board).is_err()
            })
            .collect();
        // println!("decision backlog {}", self.decisions.len());
        // println!(
        //     "trying a descision on location {new_location:?} with options {options:?}, removed {test:?}"
        // );
        let (mut cur, option) = if options.is_empty()
            || !(old.history.insert(new_location) || old.board.len() == old.history.len())
        {
            let mut decision = self.decisions.pop().unwrap();
            // let mut result = finish_mainboard(&mut decision.board.clone());

            while decision.other_options.is_empty() {
                decision = self.decisions.pop().unwrap();
                // result = finish_mainboard(&mut decision.board.clone());
            }
            let option = decision.other_options.pop().unwrap();

            let new_decision = Decision {
                board: decision.board.clone(),
                history: decision.history.clone(),
                other_options: Vec::new(),
                location: decision.location,
                last_move: decision.last_move.clone(),
            };
            self.decisions.push(decision);

            (new_decision, option)
        } else if old.board.len() == old.history.len() {
            self.decisions.push(old);
            return true;
        } else if options.len() > 1 {
            let new_decision = Decision {
                board: old.board.clone(),
                history: old.history.clone(),
                other_options: Vec::new(),
                location: new_location,
                last_move: inverted_move.clone(),
            };
            let new_option = options.pop().unwrap();
            old.location = new_location;
            old.other_options = options;
            old.last_move = inverted_move;

            self.decisions.push(old);
            (new_decision, new_option)
        } else {
            old.location = new_location;
            old.last_move = inverted_move;
            (old, options.pop().unwrap())
        };
        cur.board[cur.location] = option;
        self.decisions.push(cur);

        false
    }
}

#[derive(Clone)]
struct Decision {
    pub board: Array2<Tile>,
    pub history: HashSet<[usize; 2]>,
    pub other_options: Vec<Tile>,
    pub location: [usize; 2],
    pub last_move: Direction,
}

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

#[derive(Debug, Clone)]
enum Direction {
    Left,
    Bottom,
    Right,
    Top,
}

impl Direction {
    fn next_location(&self, mut location: [usize; 2]) -> [usize; 2] {
        match &self {
            Self::Left => location[1] -= 1,
            Self::Bottom => location[0] += 1,
            Self::Right => location[1] += 1,
            Self::Top => location[0] -= 1,
        }
        location
    }
    fn invert(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Bottom => Self::Top,
            Self::Right => Self::Left,
            Self::Top => Self::Bottom,
        }
    }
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
    /// Transforms the incomming direction on a tile to a new location.
    fn next(&self, incomming: &Direction) -> Direction {
        match (self, incomming) {
            (Self::Horizontal, Direction::Left) => Direction::Right,
            (Self::Horizontal, Direction::Right) => Direction::Left,
            (Self::Vertical, Direction::Top) => Direction::Bottom,
            (Self::Vertical, Direction::Bottom) => Direction::Top,
            (Self::BendF, Direction::Right) => Direction::Bottom,
            (Self::BendF, Direction::Bottom) => Direction::Right,
            (Self::Bend7, Direction::Left) => Direction::Bottom,
            (Self::Bend7, Direction::Bottom) => Direction::Left,
            (Self::BendL, Direction::Top) => Direction::Right,
            (Self::BendL, Direction::Right) => Direction::Top,
            (Self::BendJ, Direction::Left) => Direction::Top,
            (Self::BendJ, Direction::Top) => Direction::Left,
            (tile, direction) => panic!("Tile {:?} with invalid entry {:?}", tile, direction),
        }
    }
    fn update(
        &mut self,
        left: Option<Self>,
        bot: Option<Self>,
        right: Option<Self>,
        top: Option<Self>,
    ) -> Result<bool, ()> {
        if !matches!(self, Self::Damaged) {
            return Ok(false);
        }
        let mut options = Self::list_options(left, bot, right, top);
        if options.len() == 1 {
            let new = options.remove(0);
            *self = new;
            Ok(true)
        } else if options.is_empty() {
            Err(())
        } else {
            Ok(false)
        }
    }
    fn list_options(
        left: Option<Self>,
        bot: Option<Self>,
        right: Option<Self>,
        top: Option<Self>,
    ) -> Vec<Self> {
        use Tile::*;
        let left = left.map_or(Some(false), |x| x.connects(&Direction::Right));
        let bot = bot.map_or(Some(false), |x| x.connects(&Direction::Top));
        let right = right.map_or(Some(false), |x| x.connects(&Direction::Left));
        let top = top.map_or(Some(false), |x| x.connects(&Direction::Bottom));
        let mut options = Vec::new();
        for tile in [BendJ, Bend7, Vertical, BendL, BendF, Horizontal] {
            match tile.allowed(left, bot, right, top) {
                TileStatus::Must => return vec![tile],
                TileStatus::Allowed => options.push(tile),
                TileStatus::Disallowed => continue,
            }
        }

        options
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
                ] => TileStatus::Allowed,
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

fn finish_mainboard(mainboard: &mut Array2<Tile>) -> Result<(), ()> {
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
                    .unwrap()?;
            }
        }
    }
    Ok(())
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

    let mut snake = Snake::new(mainboard);
    let mut count = 0;
    while !snake.next() {
        let decision = snake.decisions.last().unwrap();
        let location = &decision.location;
        let board = &decision.board;
        count += 1;
        println!("at location {location:?}\n{board:?}");
    }
    println!("Found solution after {count} itereations");
    let decision = snake.decisions.last().unwrap();
    let board = &decision.board;
    let score = score_mainboard(board);
    assert_eq!(score, 662985);
    panic!("intentional failure")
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
    let mut snake = Snake::new(mainboard);
    let mut count = 0;
    while !snake.next() {
        count += 1
    }
    println!("Found solution after {count} itereations");
    let decision = snake.decisions.last().unwrap();
    let board = &decision.board;
    let score = score_mainboard(board);
    assert_eq!(score, 2663193);
    panic!("intentional failure")
}

#[test]
fn task() {
    let input = get_input_string("peaceful_parlor.txt");
    let mut mainboard = read_mainboard(&input);
    finish_mainboard(&mut mainboard);
    let score = score_mainboard(&mainboard);
    assert_eq!(score, 8055225925);
    // let mut snake = Snake::new(mainboard);
    // while !snake.next() {}
    // let decision = snake.decisions.last().unwrap();
    // let board = &decision.board;
    // let score = score_mainboard(board);
    // assert_eq!(score, 0)
}
