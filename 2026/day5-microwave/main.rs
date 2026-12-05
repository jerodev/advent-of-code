use std::collections::HashSet;
use crate::Instruction::*;

#[derive(Debug, PartialEq)]
enum Instruction {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(String, String),
    Octal,
    Backspace,
}

fn main() {
    let instructions = parse_instructions(&std::fs::read_to_string("input.txt").unwrap());

    println!("{:?}", instructions);

    // Part 1
    let mut results = HashSet::new();
    find_possibilities(&instructions, 0, 3, &mut results);
    println!("{:?}", results.iter().sum::<i32>());

    // Part 2
    results = HashSet::new();
    find_possibilities(&instructions, 0, 9_999_999, &mut results);
    println!("{:?}", results.iter().sum::<i32>());
}

/// Calculates all possible numbers with [max_instructions] instructions and returns the count.
fn find_possibilities(instructions: &Vec<Instruction>, start_value: i32, max_instructions: usize, results: &mut HashSet<i32>) {
    for i in instructions {
        let next_value = calculate(start_value, i);

        if next_value > 9999 || results.contains(&next_value) {
            continue;
        }

        // Did we find a new number?
        if next_value != start_value {
            results.insert(next_value);

            if max_instructions > 1 {
                find_possibilities(instructions, next_value, max_instructions - 1, results);
            }
        }
    }
}

fn calculate(start_value: i32, instruction: &Instruction) -> i32 {
    match instruction {
        Append(value) => start_value * 10 + value,
        Multiply(value) if start_value > 0 => start_value * value,
        Divide(value) if start_value > 0 => start_value / value,
        Replace(find, replace) => start_value.to_string().replace(find, replace).parse::<i32>().unwrap(),
        Octal => format!("{start_value:o}").parse::<i32>().unwrap(),
        Backspace if start_value > 9 => start_value / 10,
        _ => start_value
    }
}

fn parse_instructions(line: &str) -> Vec<Instruction> {
    line.split(" ").map(|s| {
        if s == "[bksp]" {
            return Backspace;
        }
        if s == "[oct]" {
            return Octal;
        }
        if s.len() == 3 {
            return Append(s[1..2].parse().unwrap());
        }
        if s.starts_with("[*") {
            return Multiply(s[2..3].parse().unwrap());
        }
        if s.starts_with("[/") {
            return Divide(s[2..3].parse().unwrap());
        }

        return Replace(s[1..2].to_string(), s[4..5].to_string());
    }).collect::<Vec<Instruction>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate() {
        assert_eq!(calculate(8, &Append(3)), 83);
        assert_eq!(calculate(8, &Multiply(3)), 24);
        assert_eq!(calculate(8, &Divide(3)), 2);
        assert_eq!(calculate(3838, &Replace("8".to_string(), "4".to_string())), 3434);
        assert_eq!(calculate(8, &Octal), 10);
        assert_eq!(calculate(3838, &Backspace), 383);
    }
}