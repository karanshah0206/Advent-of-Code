use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

struct MachineSpec {
    target: u64,
    button_masks: Vec<u64>,
}

impl MachineSpec {
    fn parse(line: &str) -> Self {
        let mut line_iter = line.split_whitespace();

        let target = line_iter
            .next()
            .unwrap()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap()
            .chars()
            .enumerate()
            .fold(
                0u64,
                |acc, (i, c)| {
                    if c == '#' { acc | (1 << i) } else { acc }
                },
            );

        line_iter.next_back();

        let button_masks: Vec<u64> = line_iter
            .map(|button_spec| {
                button_spec
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(')'))
                    .unwrap()
                    .split(',')
                    .fold(0u64, |acc, index| {
                        acc | (1 << index.parse::<u64>().unwrap())
                    })
            })
            .collect();

        Self {
            target,
            button_masks,
        }
    }
}

fn fastest_switch_sequence(machine: MachineSpec) -> Option<usize> {
    let mut queue: VecDeque<(usize, u64)> = VecDeque::new();
    let mut seen: HashSet<u64> = HashSet::new();
    queue.push_back((0, 0));
    seen.insert(0);

    while let Some((depth, state)) = queue.pop_front() {
        if state == machine.target {
            return Some(depth);
        }

        for mask in &machine.button_masks {
            let next_state = state ^ mask;
            if seen.insert(next_state) {
                queue.push_back((depth + 1, next_state));
            }
        }
    }

    None
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let result: usize = reader
        .lines()
        .map(|line| {
            fastest_switch_sequence(MachineSpec::parse(&line.unwrap()))
                .expect("No valid button sequence to start machine")
        })
        .sum();

    println!("{}", result);

    Ok(())
}
