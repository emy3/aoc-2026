use std::fs;

pub fn read_input(day: u8) -> String {
    let file = format!("inputs/{:02}.txt", day);
    fs::read_to_string(file).expect("input file missing")
}

pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines()
}
