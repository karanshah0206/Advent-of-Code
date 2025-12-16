use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let points: Vec<(i64, i64)> = reader
        .lines()
        .filter_map(|line| {
            line.unwrap()
                .split_once(',')
                .map(|coord| (coord.0.parse().unwrap(), coord.1.parse().unwrap()))
        })
        .collect();

    let mut result = 0i64;
    for i in 0..(points.len() - 1) {
        for j in (i + 1)..points.len() {
            result = result.max(
                ((points[i].0 - points[j].0).abs() + 1) * ((points[i].1 - points[j].1).abs() + 1),
            );
        }
    }

    println!("{}", result);

    Ok(())
}
