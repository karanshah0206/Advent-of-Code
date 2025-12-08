use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let mut result = 0u32;
    let row_count = grid.len();
    let col_count = grid[0].len();

    for row_idx in 1..row_count {
        for col_idx in 0..col_count {
            if grid[row_idx - 1][col_idx] == '|' || grid[row_idx - 1][col_idx] == 'S' {
                if grid[row_idx][col_idx] == '^' {
                    result += 1;
                    if col_idx > 0 {
                        grid[row_idx][col_idx - 1] = '|';
                    }
                    if col_idx < col_count - 1 {
                        grid[row_idx][col_idx + 1] = '|';
                    }
                } else {
                    grid[row_idx][col_idx] = '|';
                }
            }
        }
    }

    println!("{}", result);

    Ok(())
}
