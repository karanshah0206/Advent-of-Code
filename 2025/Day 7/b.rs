use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut grid: Vec<Vec<i64>> = reader
        .lines()
        .map(|line| {
            line.unwrap()
                .chars()
                .map(|c| match c {
                    'S' => 1,
                    '^' => -1,
                    _ => 0,
                })
                .collect()
        })
        .collect();

    let row_count = grid.len();
    let col_count = grid[0].len();

    for row_idx in 1..row_count {
        for col_idx in 0..col_count {
            let prev_pos = grid[row_idx - 1][col_idx];

            if prev_pos > 0 {
                let current_pos = grid[row_idx][col_idx];

                if current_pos == -1 {
                    if col_idx > 0 {
                        grid[row_idx][col_idx - 1] += prev_pos;
                    }
                    if col_idx < col_count - 1 {
                        grid[row_idx][col_idx + 1] += prev_pos;
                    }
                } else {
                    grid[row_idx][col_idx] += prev_pos;
                }
            }
        }
    }

    let result: i64 = grid.last().unwrap().iter().sum();

    println!("{}", result);

    Ok(())
}
