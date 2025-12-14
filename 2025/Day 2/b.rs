use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn calaculate_sum(prefix_length: usize, length: usize, upper_limit: u64) -> u64 {
    let block_shift = 10u64.pow(prefix_length as u32);

    let multiplier: u64 = (0..(length / prefix_length))
        .map(|i| block_shift.pow(i as u32))
        .sum();

    let base = 10u64.pow(prefix_length as u32 - 1);
    let ceil = (base * 10 - 1).min(upper_limit / multiplier);

    if ceil < base {
        0
    } else {
        (base + ceil) * (ceil - base + 1) / 2 * multiplier
    }
}

fn sum_for_length(total_len: usize, limit_val: u64) -> u64 {
    let mut pure_sums = Vec::new();

    let divisors: Vec<_> = (1..=(total_len / 2))
        .filter(|&p| total_len % p == 0)
        .collect();

    let mut result = 0;

    for &p_len in &divisors {
        let raw_sum = calaculate_sum(p_len, total_len, limit_val);

        let mut unique_sum = raw_sum;
        for &(prev_p, prev_sum) in &pure_sums {
            if p_len % prev_p == 0 {
                unique_sum -= prev_sum;
            }
        }

        pure_sums.push((p_len, unique_sum));
        result += unique_sum;
    }

    result
}

fn sum_to_upper_limit(limit: u64) -> u64 {
    if limit < 10 {
        return 0;
    }

    (2..=limit.ilog10() + 1)
        .map(|l| sum_for_length(l as usize, limit))
        .sum()
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let result: u64 = reader
        .lines()
        .map(|line| {
            line.unwrap()
                .split(',')
                .map(|pair| {
                    let (start_str, end_str) = pair.split_once('-').unwrap();
                    sum_to_upper_limit(end_str.parse().expect("Invalid input"))
                        - sum_to_upper_limit(start_str.parse::<u64>().expect("Invalid input") - 1)
                })
                .sum::<u64>()
        })
        .sum();

    println!("{}", result);

    Ok(())
}
