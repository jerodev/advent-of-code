use std::collections::HashSet;

const FILENAME: &str = "input.txt";

fn main() {
    let p1 = std::fs::read_to_string(FILENAME)
        .unwrap_or("a a".to_string())
        .lines()
        .filter(|&l| {
            let map: Vec<&str> = l.split(" ").collect();

            return map.len() == map.into_iter().collect::<HashSet<_>>().into_iter().count();
        })
        .count();
    println!("{}", p1);

    let p2 = std::fs::read_to_string(FILENAME)
        .unwrap_or("a a".to_string())
        .lines()
        .filter(|&l| {
            let map: Vec<Vec<char>> = l
                .split(" ")
                .map(|s| {
                    let mut chars: Vec<char> = s.chars().collect();
                    chars.sort();
                    chars
                })
                .collect();

            return map.len() == map.into_iter().collect::<HashSet<_>>().into_iter().count();
        })
        .count();
    println!("{}", p2);
}
