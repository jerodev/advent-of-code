use std::{
    env::args,
    fs::read_to_string,
    io::{Error, ErrorKind, Result},
};

fn main() {
    let content = match read_file() {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{}", error);
            return;
        }
    };

    println!("{}", part1(&content));
    println!("{}", part2(&content));
}

fn read_file() -> Result<String> {
    let Some(file) = args().nth(1) else {
        return Err(Error::new(ErrorKind::InvalidInput, "No file provided"));
    };

    read_to_string(file)
}

fn part1(content: &str) -> i32 {
    content
        .lines()
        .map(|l| {
            let mut digits = l
                .split_whitespace()
                .map(|f| f.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            digits.sort();

            (digits.first().unwrap() - digits.last().unwrap()).abs()
        })
        .sum()
}

fn part2(content: &str) -> u32 {
    content
        .lines()
        .map(|l| {
            let digits = l
                .split_whitespace()
                .map(|f| f.parse::<u32>().unwrap())
                .collect::<Vec<u32>>();

            for i in 0..digits.len() {
                for j in i + 1..digits.len() {
                    if digits[i] % digits[j] == 0 {
                        return u32::from(digits[i] / digits[j]);
                    }

                    if digits[j] % digits[i] == 0 {
                        return u32::from(digits[j] / digits[i]);
                    }
                }
            }

            unreachable!();
        })
        .sum()
}
