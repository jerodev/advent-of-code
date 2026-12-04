use std::collections::HashSet;

fn main() {
    let file = std::fs::read_to_string("input.txt").unwrap();
    let inputs: Vec<&str> = file.lines().collect();

    println!("{}", inputs.iter().map(|l| {
        let len = find_pattern_size(l);
        println!("{} -> {}", l, len);
        len
    }).sum::<usize>());

    println!("{}", find_pattern_size(inputs.concat().as_str()));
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

    let mut len = chars.len();
    loop {
        for pattern in make_patterns(line[..len].to_string(), &chars) {
            if matches_pattern(&line, &print_pattern(&pattern, line.len())) {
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

fn matches_pattern(pattern: &str, input: &str) -> bool {
    if pattern.len() != input.len() {
        return false;
    }

    let input_chars: Vec<char> = input.chars().collect();

    pattern.char_indices().all(|(i, c)| c == '?' || input_chars[i] == c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(find_pattern_size("go??y"), 5);
    }

    #[test]
    fn test_matches_pattern() {
        assert!(matches_pattern("go??y", "golfy"));
    }

    #[test]
    fn test_print_pattern() {
        assert_eq!(print_pattern("ab", 5), "ababa");
        assert_eq!(print_pattern("abcdef", 4), "abcd");
    }
}