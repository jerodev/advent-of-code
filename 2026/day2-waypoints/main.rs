use std::collections::HashMap;

fn main() {
    let program = std::fs::read_to_string("input.txt").unwrap();

    // Part one: run the program
    let part_one = run_program(&distance_map(), &program);
    println!("{}", part_one);

    // Part two: sort program for longest distance
    let part_two = run_program(&distance_map(), &program_sort_longest_distance(&program));
    println!("{}", part_two);
}

fn program_sort_longest_distance(program: &str) -> String {
    let mut chars: Vec<char> = program.chars().collect();
    chars.sort_by_key(|a| match a {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        _ => 5,
    });

    chars.into_iter().collect()
}

fn distance_map() -> HashMap<char, usize> {
    HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])
}

fn run_program(distances: &HashMap<char, usize>, program: &str) -> usize {
    let mut current_char = 'r';

    program.chars()
        .fold(0, |acc, c| {
            let n = distances.len();
            let distance = (distances[&c] + n - distances[&current_char] - 1) % n + 1;

            println!("{}->{} = {}", current_char, c, distance);
            current_char = c;

            acc + distance
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_program() {
        assert_eq!(run_program(&distance_map(), "obbvb"), 16);
    }
}
