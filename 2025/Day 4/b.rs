use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn rolls_count(grid: &Vec<Vec<bool>>, row: usize, col: usize) -> u32 {
    if !grid[row][col] || row >= grid.len() || col >= grid[0].len() {
        return 0;
    }

    let mut rolls = 0;

    for dr in [-1, 0, 1] {
        for dc in [-1, 0, 1] {
            if dr != 0 || dc != 0 {
                let nr = row as i32 + dr;
                let nc: i32 = col as i32 + dc;
                if nr >= 0 && nr < grid.len() as i32 && nc >= 0 && nc < grid[0].len() as i32 {
                    if grid[nr as usize][nc as usize] {
                        rolls += 1;
                    }
                }
            }
        }
    }

    return rolls;
}

fn remove_rolls_dfs(grid: &mut Vec<Vec<bool>>, rolls_count: &mut Vec<Vec<u32>>, row: usize, col: usize) -> u32 {
    if grid[row][col] && rolls_count[row][col] <= 4 {
        grid[row][col] = false;

        let mut removed = 1u32;

        for dr in [-1, 0, 1] {
            for dc in [-1, 0, 1] {
                if dr != 0 || dc != 0 {
                    let nr = row as i32 + dr;
                    let nc = col as i32 + dc;
                    if nr >= 0 && nc >= 0 && nr < grid.len() as i32 && nc < grid[row].len() as i32 {
                        if rolls_count[nr as usize][nc as usize] > 0 {
                            rolls_count[nr as usize][nc as usize] -= 1;
                        }
                        removed += remove_rolls_dfs(grid, rolls_count, nr as usize, nc as usize);
                    }
                }
            }
        }

        return removed;
    }

    return 0;
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut grid: Vec<Vec<bool>> = reader
        .lines()
        .map(|line| line.unwrap().chars().map(|c| c == '@').collect())
        .collect();

    let mut rolls_count_grid: Vec<Vec<u32>> = grid
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, cell)| {
                    if *cell {
                        rolls_count(&grid, i, j) + 1
                    } else {
                        0
                    }
                })
                .collect()
        })
        .collect();

    let mut result = 0u32;

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] && rolls_count_grid[i][j] <= 4 {
                result += remove_rolls_dfs(&mut grid, &mut rolls_count_grid, i, j);
            }
        }
    }

    println!("{}", result);

    Ok(())
}
