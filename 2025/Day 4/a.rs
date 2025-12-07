use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn neighbors_count(grid: &Vec<Vec<bool>>, row: usize, col: usize) -> u32 {
    let mut neighbors = 0;

    for dr in [-1, 0, 1] {
        for dc in [-1, 0, 1] {
            if dr == 0 && dc == 0 {
                continue;
            }

            let nr = row as i32 + dr;
            let nc: i32 = col as i32 + dc;
            if nr >= 0 && nr < grid.len() as i32 && nc >= 0 && nc < grid[0].len() as i32 {
                if grid[nr as usize][nc as usize] {
                    neighbors += 1;
                }
            }
        }
    }

    return neighbors;
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut result = 0u32;

    let grid: Vec<Vec<bool>> = reader
        .lines()
        .map(|line| line.unwrap().chars().map(|c| c == '@').collect())
        .collect();

    for (i, row) in grid.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if *col {
                if neighbors_count(&grid, i, j) < 4 {
                    result += 1;
                }
            }
        }
    }

    println!("{}", result);

    Ok(())
}
