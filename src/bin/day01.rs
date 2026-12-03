use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("inputs/01.txt")?;

    println!("{input}");
    Ok(())
}
