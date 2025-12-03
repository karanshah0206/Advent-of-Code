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
                let digits = num.ilog10() + 1;
                if digits % 2 == 0 {
                    let pow10 = 10u64.pow(digits / 2);
                    if num / pow10 == num % pow10 {
                        result += num;
                    }
                }
            }
        }
    }

    println!("{}", result);

    Ok(())
}
