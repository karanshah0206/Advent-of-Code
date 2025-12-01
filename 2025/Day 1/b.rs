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
        let mut movement: i32 = s[1..].parse::<i32>().expect("Invalid number");
        result += movement / TOTAL_POSITIONS;
        movement %= TOTAL_POSITIONS;

        current_position = match direction {
            'R' => {
                if current_position + movement >= TOTAL_POSITIONS {
                    result += 1;
                }

                (current_position + movement) % TOTAL_POSITIONS
            },
            'L' => {
                let mut pos = current_position - movement;

                if current_position != 0 && pos <= 0 {
                    result += 1;
                }

                if pos < 0 {
                    pos += TOTAL_POSITIONS;
                }
                pos
            }
            _ => panic!("Invalid direction"),
        };
    }

    println!("{}", result);
    Ok(())
}
