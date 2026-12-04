use std::collections::HashSet;
use regex::Regex;

fn main() {
    let file = std::fs::read_to_string("input.txt").unwrap();
    let inputs: Vec<&str> = file.lines().collect();

    println!("{}", inputs.iter().map(|l| {
        let len = find_pattern_size(l);
        println!("{} -> {}", l, len);
        len
    }).sum::<usize>());
}

fn find_pattern_size(line: &str) -> usize {
    let chars: Vec<char> = line.chars()
        .filter(|c| *c != '?')
        .collect::<HashSet<char>>()
        .into_iter()
        .collect();

    if chars.len() == 0 {
        return 1;
    }
    if chars.len() == 1 && line.contains('?') {
        return 1;
    }

    let regex = Regex::new(format!("^{}$", line.replace("?", ".")).as_str()).unwrap();

    let mut len = chars.len();
    loop {
        for pattern in make_patterns(line[..len].to_string(), &chars) {
            if regex.is_match(print_pattern(&pattern, line.len()).as_str()) {
                return pattern.len();
            }
        }

        len += 1;
        if len == line.len() {
            return len;
        }
    }
}

fn make_patterns(pattern: String, chars: &[char]) -> Vec<String> {
    let index = match pattern.find('?') {
        Some(i) => i,
        None => return vec![pattern],
    };

    let mut patterns: Vec<String> = Vec::new();
    let more_questions = pattern[index+1..].contains('?');

    for c in chars {
        let mut p = pattern[..index].to_string();
        p.push(*c);
        p.push_str(&pattern[index+1..]);

        if more_questions {
            for x in make_patterns(p, chars) {
                patterns.push(x);
            }
        } else {
            patterns.push(p);
        }
    }

    patterns
}

fn print_pattern(pattern: &str, length: usize) -> String {
    pattern.chars().cycle().take(length).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(find_pattern_size("go??y"), 5);
    }

    #[test]
    fn test_print_pattern() {
        assert_eq!(print_pattern("ab", 5), "ababa");
        assert_eq!(print_pattern("abcdef", 4), "abcd");
    }
}