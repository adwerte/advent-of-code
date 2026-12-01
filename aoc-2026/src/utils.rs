#![cfg(test)]
use std::env::var;
use std::fs;
use std::path::Path;

pub fn get_input_string(filename: &str) -> String {
    let cargo_location = match var("CARGO_MANIFEST_DIR") {
        Ok(value) => value,
        Err(_value) => panic!("CARGO_MANIFEST_DIR not found"),
    };
    let mut input_path = Path::new(&cargo_location).join("input");
    input_path.push(filename);

    fs::read_to_string(input_path).unwrap().trim().to_string()
}
