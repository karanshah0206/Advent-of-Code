use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let result: u32 = reader
        .lines()
        .map(|line| {
            let jolts: Vec<u32> = line
                .unwrap()
                .chars()
                .map(|c| c.to_digit(10).unwrap())
                .collect();

            let mut tens = 0;
            let mut set_tens = false;
            let mut ones = 0;

            for (idx, jolt) in jolts.iter().enumerate() {
                if idx != jolts.len() - 1 {
                    if tens < *jolt {
                        tens = *jolt;
                        ones = 0;
                        set_tens = true;
                    }
                }

                if !set_tens {
                    if ones < *jolt {
                        ones = *jolt;
                    }
                } else {
                    set_tens = false;
                }
            }

            println!("{}", tens * 10 + ones);
            tens * 10 + ones
        })
        .sum();

    println!("{}", result);

    Ok(())
}
