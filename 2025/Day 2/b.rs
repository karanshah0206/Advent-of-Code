use std::fs::File;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    let mut result: u64 = 0;

    let file = File::open("./input.txt").expect("Input file not found.");

    for line in io::BufReader::new(file).lines() {
        let s = line?;
        if s.is_empty() {
            continue;
        }

        for pairs in s.split(',') {
            let mut it = pairs.split('-');
            let num1: u64 = it.next().unwrap().parse().expect("Invalid input.");
            let num2: u64 = it.next().unwrap().parse().expect("Invalid input.");
            for num in num1..=num2 {
                if num < 10 {
                    continue;
                }

                let num_s = num.to_string();
                let num_t = num_s[1..].to_string() + &num_s[..num_s.len() - 1];
                if num_t.contains(&num_s) {
                    result += num;
                }
            }
        }
    }

    println!("{}", result);

    Ok(())
}
