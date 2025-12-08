use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut result = 0u64;
    let mut input_ranges: Vec<(u64, u64)> = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();

        if line.is_empty() {
            input_ranges.sort_by_key(|range| range.0);
            let mut current_range = input_ranges[0];
            for &(start, end) in &input_ranges[1..] {
                if start > current_range.1 {
                    result += current_range.1 - current_range.0 + 1;
                    current_range = (start, end);
                } else if end >= current_range.1 {
                    current_range.1 = end;
                }
            }
            result += current_range.1 - current_range.0 + 1;

            break;
        } else {
            let range: Vec<u64> = line.split("-").map(|c| c.parse().unwrap()).collect();
            input_ranges.push((range[0], range[1]));
        }
    }

    println!("{}", result);

    Ok(())
}
