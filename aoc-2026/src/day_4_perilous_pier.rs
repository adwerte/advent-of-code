#![cfg(test)]
use crate::utils::get_input_string;
use std::collections::HashSet;

struct BarcodePrinter {
    target: Vec<Option<char>>,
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

    let min_instructions = printer.try_all_and_find_min();
    assert_eq!(min_instructions, 3)
}

#[test]
fn test_xrv() {
    let input = "?rv";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("vr".chars()).iter().all(|x| *x));

    let min_instructions = printer.try_all_and_find_min();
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

    let min_instructions = printer.try_all_and_find_min();
    assert_eq!(min_instructions, 5)
}

#[test]
fn test_xxbgxvxx() {
    let input = "??bg?v??";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("bvbg".chars()).iter().all(|x| *x));

    let min_instructions = printer.try_all_and_find_min();
    assert_eq!(min_instructions, 4)
}

#[test]
fn test_xxbxxxxx() {
    let input = "??b?????";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("b".chars()).iter().all(|x| *x));

    let min_instructions = printer.try_all_and_find_min();
    assert_eq!(min_instructions, 1)
}

#[test]
fn test_xxx() {
    let input = "???";
    let printer = BarcodePrinter::new(input);
    assert!(printer.test_instructions("r".chars()).iter().all(|x| *x));

    let min_instructions = printer.try_all_and_find_min();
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
    assert_eq!(n_instructions, 7954)
}

#[test]
fn test_long() {
    let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    let printer = BarcodePrinter::new(input);
    let instructions = printer.try_all_and_find_min();
    assert_eq!(instructions, 16)
}
