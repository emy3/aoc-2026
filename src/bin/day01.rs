use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("../../inputs/01.txt").expect("Failed to read the input file!");

    let combo = part1(&input);
    let password = part2(&input);

    println!("Part 1 (Combo - times landing on 0): {}", combo);
    println!("Part 2 (Times crossing 0): {}", password);

    Ok(())
}

/// Part 1: Count how many times the dial lands on 0 after each rotation
///
/// The dial has positions 0-99. Rotations:
/// Left toward lower number = subtract
/// Right toward higher number = add
///
/// Starting at position 50, we apply each rotation and count when we end on 0.
fn part1(input: &str) -> i32 {
    let mut position: i32 = 50;
    let mut zero_count = 0;

    for line in input.lines() {
        let dir = line.chars().next().unwrap();
        let amount: i32 = line[1..].parse().unwrap();

        match dir {
            'L' => {
                // Left = subtract with wraparound (e.g., 5 - 10 = 95)
                position = (position - amount).rem_euclid(100);
            }
            'R' => {
                // Right = add with wraparound (e.g., 95 + 10 = 5)
                position = (position + amount).rem_euclid(100);
            }
            _ => eprintln!("Error in match dir {}", dir),
        }

        // Count if we land exactly on 0 after this rotation
        if position == 0 {
            zero_count += 1;
        }
    }

    zero_count
}

/// Part 2: Count how many times the dial passes through 0 during rotations
///
/// Count everytime the dial points at 0, including:
/// When it passes through 0 during a rotation
/// When it lands on 0 at the end of a rotation
///
/// Reverse the dial for L turns
fn part2(input: &str) -> i32 {
    let mut position: i32 = 50;
    let mut zero_count = 0;

    for line in input.lines() {
        let dir = line.chars().next().unwrap();
        let amount: i32 = line[1..].parse().unwrap();

        match dir {
            'L' => {
                let reversed = (100 - position) % 100;

                zero_count += (reversed + amount) / 100;
                position = (position - amount).rem_euclid(100);
            }
            'R' => {
                zero_count += (position + amount) / 100;
                position = (position + amount) % 100;
            }
            _ => eprintln!("Error in match dir {}", dir),
        }
    }

    zero_count
}

#[cfg(test)]
mod tests {
    //use super::*;

    #[test]
    fn test_apply_simple_rotation() {
        todo!("Create test case")
    }
}
