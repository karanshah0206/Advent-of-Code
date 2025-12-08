use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut result = 0u64;
    let mut number_grid: Vec<Vec<String>> = Vec::new();

    for line in reader.lines() {
        number_grid.push(
            line.unwrap()
                .split(" ")
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().to_string())
                .collect(),
        );
    }

    let row_length = number_grid.len();
    let col_length = number_grid[0].len();

    for col_idx in 0..col_length {
        let mut acc = 0u64;
        if number_grid[row_length - 1][col_idx] == "*" {
            acc = 1;
            for row_idx in 0..(row_length - 1) {
                acc *= number_grid[row_idx][col_idx].parse::<u64>().unwrap();
            }
        } else {
            for row_idx in 0..(row_length - 1) {
                acc += number_grid[row_idx][col_idx].parse::<u64>().unwrap();
            }
        }
        result += acc;
    }

    println!("{}", result);

    Ok(())
}
