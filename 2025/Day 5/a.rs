use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut result = 0u64;
    let mut is_fetching_ranges = true;
    let mut input_ranges: Vec<(u64, u64)> = Vec::new();
    let mut merged_ranges: Vec<(u64, u64)> = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();

        if line.is_empty() {
            is_fetching_ranges = false;

            input_ranges.sort_by_key(|range| range.0);
            let mut current_range = input_ranges[0];
            for &(start, end) in &input_ranges[1..] {
                if start > current_range.1 {
                    merged_ranges.push(current_range);
                    current_range = (start, end);
                } else if end >= current_range.1 {
                    current_range.1 = end;
                }
            }
            merged_ranges.push(current_range);

            continue;
        }

        if is_fetching_ranges {
            let range: Vec<u64> = line.split("-").map(|c| c.parse().unwrap()).collect();
            input_ranges.push((range[0], range[1]));
        } else {
            let ingredient_id: u64 = line.parse().unwrap();
            let idx = match merged_ranges.binary_search_by_key(&ingredient_id, |range| range.0) {
                Ok(i) => i,
                Err(i) => i.saturating_sub(1),
            };
            if idx < merged_ranges.len() {
                if merged_ranges[idx].0 <= ingredient_id && ingredient_id <= merged_ranges[idx].1 {
                    result += 1;
                }
            }
        }
    }

    println!("{}", result);

    Ok(())
}
