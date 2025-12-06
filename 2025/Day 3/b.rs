use std::fs::File;
use std::io::{self, BufRead, BufReader};

const SIZE: usize = 12;

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let mut result = 0u64;

    for line in reader.lines() {
        let jolts: Vec<u64> = line?
            .chars()
            .map(|c| c.to_digit(10).unwrap() as u64)
            .collect();

        let mut monotonic_stack: Vec<u64> = Vec::with_capacity(SIZE);
        monotonic_stack.reserve(12);
        for i in 0..jolts.len() {
            while !monotonic_stack.is_empty()
                && *monotonic_stack.last().unwrap() < jolts[i]
                && monotonic_stack.len() + jolts.len() - i > SIZE
            {
                monotonic_stack.pop();
            }
            if monotonic_stack.len() < SIZE {
                monotonic_stack.push(jolts[i]);
            }
        }

        for (idx, jolt) in monotonic_stack.iter().enumerate() {
            result += 10u64.pow(11 - idx as u32) * jolt;
        }
    }

    println!("{}", result);

    Ok(())
}
