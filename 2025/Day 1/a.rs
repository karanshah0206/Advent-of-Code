use std::fs::File;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    const TOTAL_POSITIONS: i32 = 100;

    let mut current_position = 50;
    let mut result = 0;

    let file = File::open("./input.txt").expect("Input file not found.");

    for line in io::BufReader::new(file).lines() {
        let s = line?;
        if s.is_empty() {
            continue;
        }

        let direction = s.chars().next().unwrap();
        let movement: i32 = s[1..].parse::<i32>().expect("Invalid number") % TOTAL_POSITIONS;

        current_position = match direction {
            'R' => (current_position + movement) % TOTAL_POSITIONS,
            'L' => {
                let mut pos = current_position - movement;
                if pos < 0 {
                    pos += TOTAL_POSITIONS;
                }
                pos
            }
            _ => panic!("Invalid direction"),
        };

        if current_position == 0 {
            result += 1;
        }
    }

    println!("{}", result);
    Ok(())
}
