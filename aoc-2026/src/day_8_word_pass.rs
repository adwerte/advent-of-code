#![cfg(test)]
use crate::utils::get_input_string;

struct PasswordGenerator {
    password: String,
}

impl PasswordGenerator {
    fn new(seed: &str) -> Self {
        Self {
            password: seed.to_owned(),
        }
    }
    fn brute_force_password(&mut self, start: usize, length: usize) -> &str {
        let mut iteration = 0;
        while self.password.len() < start + length {
            let extracted_length = iteration + 1;
            let extracted_letters =
                self.password[iteration..iteration + extracted_length].to_string();
            for letter in extracted_letters.chars().rev() {
                self.password.push(letter);
            }

            iteration += 1;
        }

        &self.password[start - 1..start + length - 1]
    }
}

#[test]
fn example() {
    let mut generator = PasswordGenerator::new("abcde");
    let output = generator.brute_force_password(60, 8);
    assert_eq!(output, "dceacbed")
}

#[test]
fn task() {
    let input = get_input_string("word_pass.txt");

    let mut lines = input.split('\n');
    let seed = lines.next().unwrap().split(' ').next_back().unwrap();
    let start = lines
        .next()
        .unwrap()
        .split(' ')
        .next_back()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(' ')
        .next_back()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut generator = PasswordGenerator::new(seed);
    let output = generator.brute_force_password(start, length);
    assert_eq!(output, "gvdnvpjdntspjdgd")
}
