use std::ops::Sub;

const FILENAME: &str = "input.txt";

fn main() {
    let mut banks: Vec<u32> = std::fs::read_to_string(FILENAME)
        .unwrap_or("0".to_string())
        .split_whitespace()
        .map(|c| c.parse::<u32>().unwrap_or(0))
        .collect();

    let mut part_one: u32 = 0;

    let mut history: Vec<Vec<u32>> = Vec::new();
    loop {
        if history.contains(banks.as_ref()) {
            break;
        }

        history.push(banks.clone());

        banks = distribute(banks);
        part_one += 1;
    }

    println!("{}", part_one);
    println!(
        "{}",
        history
            .len()
            .sub(history.iter().position(|h| h.eq(&banks)).unwrap())
    );
}

fn distribute(mut banks: Vec<u32>) -> Vec<u32> {
    let mut most: u32 = banks[0];
    let mut big_idx: usize = 0;
    for i in 1..banks.len() {
        if banks[i] > most {
            most = banks[i];
            big_idx = i;
        }
    }

    let mut idx = big_idx;
    let pool = banks[big_idx];
    banks[big_idx] = 0;
    for _ in 0..pool {
        idx += 1;
        if idx == big_idx {
            idx += 1;
        }
        if idx == banks.len() {
            idx = 0;
        }

        banks[idx] += 1;
    }

    banks
}
