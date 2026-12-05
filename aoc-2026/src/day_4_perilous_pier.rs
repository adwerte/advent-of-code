#![cfg(test)]
use crate::utils::get_input_string;
use std::collections::HashSet;

struct BarcodePrinter {
    pub target: Vec<Option<char>>,
}

impl BarcodePrinter {
    pub fn new(input: &str) -> Self {
        let mut target = Vec::new();
        for item in input.chars() {
            if item == '?' {
                target.push(None);
            } else {
                target.push(Some(item))
            }
        }

        Self { target }
    }
    pub fn test_instructions(&self, instructions: impl Iterator<Item = char> + Clone) -> Vec<bool> {
        let mut barcode = vec!['?'; self.target.len()];
        for (index, instruction) in instructions.cycle().enumerate() {
            let Some(printed) = barcode.get_mut(index) else {
                break;
            };
            *printed = instruction;
        }
        self.target
            .iter()
            .enumerate()
            .map(|(index, this)| match this {
                Some(colour) => barcode[index] == *colour,
                None => true,
            })
            .collect()
    }

    pub fn test_incomplete(
        &self,
        instructions: impl Iterator<Item = Option<char>> + Clone,
    ) -> bool {
        let mut all_match = true;
        for (target, code) in self.target.iter().zip(instructions.cycle()) {
            // println!("{:?} == {:?}", target, code);
            all_match &= match (target, code) {
                (Some(left), Some(right)) => *left == right,
                (None, Some(_)) => true,
                (Some(_), None) => true,
                (None, None) => true,
            }
        }
        all_match
    }

    /// half_checker!
    pub fn folding_method(&self, mut target: Vec<Option<char>>) -> usize {
        if target.iter().filter(|x| x.is_some()).count() <= 1 {
            return 1;
        }
        let half_index = target.len().div_ceil(2);
        let mut upper_half = target.split_off(half_index);
        if upper_half.len() != target.len() {
            upper_half.push(None);
        }
        let mut guess = self.compare_two(target.iter(), upper_half.iter());
        let mut old_guess = Vec::new();
        while let Some(mut new_guess) = guess.clone() {
            println!("testing {:?}", new_guess);
            if !self.test_incomplete(new_guess.clone().into_iter()) {
                println!("it broke...");
                break;
            }
            let half_index = new_guess.len().div_ceil(2);
            upper_half = new_guess.split_off(half_index);
            if upper_half.len() != new_guess.len() {
                upper_half.push(None);
            }
            old_guess = guess.unwrap();
            println!("old_guess {:?}", old_guess);
            guess = self.compare_two(new_guess.iter(), upper_half.iter());
        }
        old_guess.len()
    }

    fn compare_two<'a>(
        &self,
        left_vec: impl Iterator<Item = &'a Option<char>> + Clone,
        mut right_vec: impl Iterator<Item = &'a Option<char>> + Clone,
    ) -> Option<Vec<Option<char>>> {
        let mut guess = Vec::new();
        let mut recheck = false;
        for (left_option, right_option) in left_vec.clone().zip(right_vec.clone()) {
            let output = match (left_option, right_option) {
                (None, None) => &None,
                (Some(left), Some(right)) => {
                    if left == right {
                        left_option
                    } else {
                        recheck = true;
                        &None
                    }
                }
                (Some(_), None) => left_option,
                (None, Some(_)) => right_option,
            };
            guess.push(*output)
        }
        if recheck {
            let transfer = right_vec.next().unwrap();
            let mut new_right = Vec::from_iter(right_vec);
            new_right.push(&None);
            new_right.push(&None);

            let mut new_left = Vec::from_iter(left_vec.clone());
            new_left.push(transfer);
            println!("RECHECKING ==============");
            println!("{:?}", new_left);
            println!("{:?}", new_right);
            if new_right.iter().all(|x| x.is_none()) {
                None
            } else {
                self.compare_two(new_left.into_iter(), new_right.into_iter())
            }
        } else {
            Some(guess)
        }
    }

    pub fn try_all_and_find_min(&self) -> usize {
        let pool: HashSet<char> = self.target.iter().filter_map(|x| *x).collect();
        if pool.is_empty() || pool.len() == 1 {
            return 1;
        }
        let mut solutions: HashSet<String> = HashSet::new();
        self.try_next(Vec::new(), &pool, &mut solutions);
        solutions
            .iter()
            .min_by(|a, b| a.len().cmp(&b.len()))
            .unwrap()
            .len()
    }

    fn try_next(
        &self,
        mut previous: Vec<char>,
        pool: &HashSet<char>,
        solutions: &mut HashSet<String>,
    ) {
        for item in pool {
            previous.push(*item);
            let check = self.test_instructions(previous.iter().cloned());
            let index_option = check.iter().position(|x| !x);
            println!("{:?} -> {:?} = {:?}", previous, self.target, index_option);
            if index_option.is_none() {
                solutions.insert(previous.iter().cloned().collect());
            } else if let Some(index) = index_option
                && index >= previous.len()
            {
                self.try_next(previous.clone(), pool, solutions);
            }

            previous.pop();
        }
    }
}

#[test]
fn test_rgbrgbrgbr() {
    let input = "rgbrgbrgbr";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("rgb".chars()).iter().all(|x| *x));

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 3)
}

#[test]
fn test_xrv() {
    let input = "?rv";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("vr".chars()).iter().all(|x| *x));

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 2)
}

#[test]
fn test_oxxvxxxy() {
    let input = "o??v???y";
    let printer = BarcodePrinter::new(input);
    assert!(
        printer
            .test_instructions("ovyvo".chars())
            .iter()
            .all(|x| *x)
    );

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 5)
}

#[test]
fn test_xxbgxvxx() {
    let input = "??bg?v??";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("bvbg".chars()).iter().all(|x| *x));

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 4)
}

#[test]
fn test_xxbxxxxx() {
    let input = "??b?????";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("b".chars()).iter().all(|x| *x));

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 1)
}

#[test]
fn test_xxx() {
    let input = "???";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("r".chars()).iter().all(|x| *x));

    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 1)
}

#[test]
fn task() {
    let input = get_input_string("barcodes.txt");
    let split = input.split('\n');
    let mut n_instructions = 0;
    for barcode in split {
        let printer = BarcodePrinter::new(barcode);
        n_instructions += printer.try_all_and_find_min();
    }
    assert_eq!(n_instructions, 7954);

    let new_thing = input.replace("\n", "");
    let printer = BarcodePrinter::new(&new_thing);
    let min_instructions = printer.folding_method(printer.target.clone());
    assert_eq!(min_instructions, 1755)
}

#[test]
fn test_long() {
    let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    let printer = BarcodePrinter::new(input);
    let instructions = printer.folding_method(printer.target.clone());
    assert_eq!(instructions, 16)
}
