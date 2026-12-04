use std::collections::HashSet;
use std::time::Instant;

fn main() {
    let start = Instant::now();

    let file = std::fs::read_to_string("input.txt").unwrap();
    let inputs: Vec<&str> = file.lines().collect();

    println!("{}", inputs.iter().map(|l| {
        let len = find_pattern_size(l);
        println!("{} -> {}", l, len);
        len
    }).sum::<usize>());

    println!("{}", find_pattern_size(inputs.concat().as_str()));

    println!("took {:?}", start.elapsed());
}

fn find_pattern_size(line: &str) -> usize {
    let char_count: usize = line.chars()
        .filter(|c| *c != '?')
        .collect::<HashSet<char>>()
        .len();

    if char_count < 2 {
        return 1;
    }

    let mut len = char_count;
    loop {
        let repeat_times = line.len().div_ceil(len);
        let width = repeat_times * len;
        let padded_line = format!("{:?<width$}", line);

        let success = (0..repeat_times)
            .all(|i| (i+1..repeat_times)
                .all(|j| matches_pattern(&padded_line[i*len..(i+1)*len], &padded_line[j*len..(j+1)*len]))
            );
        if success {
            return len;
        }

        len += 1;
    }
}

fn matches_pattern(pattern: &str, input: &str) -> bool {
    if pattern.len() != input.len() {
        return false;
    }

    pattern.chars().zip(input.chars()).all(|(a, b)| a == '?' || b == '?' || a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(find_pattern_size("go??y"), 5);
        assert_eq!(find_pattern_size("??b??k"), 2);
        assert_eq!(find_pattern_size("???b?g"), 3);
        assert_eq!(find_pattern_size("o???v??"), 3);
    }

    #[test]
    fn test_matches_pattern() {
        assert!(matches_pattern("go??y", "golfy"));
    }
}