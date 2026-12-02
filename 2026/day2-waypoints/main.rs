use std::collections::HashMap;

const PATTERN: &str = "roygbv";

fn main() {
    let distances = create_distances();
    let program = std::fs::read_to_string("input.txt").unwrap();

    // Part one: run the program
    let part_one = run_program(&distances, &program);
    println!("{}", part_one);

    // Part two: sort program for longest distance
    let part_two = run_program(&distances, &program_sort_longest_distance(&program));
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

fn run_program(distances: &HashMap<(char, char), usize>, program: &str) -> usize {
    let mut current_char = 'r';

    program.chars()
        .fold(0, |acc, c| {
            let x = acc + distances[&(current_char, c)];
            println!("{}->{} = {}", current_char, c, distances[&(current_char, c)]);
            current_char = c;
            x
        })
}

fn create_distances() -> HashMap<(char, char), usize> {
    let mut distances: HashMap<(char, char), usize> = HashMap::new();

    for (i, c) in PATTERN.char_indices() {
        for (j, d) in PATTERN.char_indices() {
            if j < i {
                continue;
            }

            let distance = if j > i { j - i } else { PATTERN.len() };
            distances.insert((c, d), distance);
            if d != c {
                distances.insert((d, c), PATTERN.len() - distance);
            }
        }
    }

    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_program() {
        let distances = create_distances();

        assert_eq!(run_program(&distances, "obbvb"), 16);
    }
}