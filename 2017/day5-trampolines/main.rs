const FILENAME: &str = "example.txt";

fn main() {
    let instructions = std::fs::read_to_string(FILENAME)
        .unwrap_or("1".to_string())
        .lines()
        .map(|s| s.parse::<isize>().unwrap_or(0))
        .collect::<Vec<isize>>();

    println!("{}", part1(instructions.clone().as_mut()));
    println!("{}", part2(instructions.clone().as_mut()));
}

fn part1(instructions: &mut Vec<isize>) -> u32 {
    let mut i: u32 = 0;
    let mut ptr: isize = 0;
    loop {
        i += 1;
        instructions[ptr as usize] += 1;
        ptr += instructions[ptr as usize] - 1;

        if ptr < 0 || ptr as usize >= instructions.len() {
            break;
        }
    }

    i
}

fn part2(instructions: &mut Vec<isize>) -> u32 {
    let mut i: u32 = 0;
    let mut ptr: isize = 0;
    loop {
        i += 1;

        if instructions[ptr as usize] > 3 {
            instructions[ptr as usize] -= 1;
        } else {
            instructions[ptr as usize] += 1;
        }

        ptr += instructions[ptr as usize] - 1;

        if ptr < 0 || ptr as usize >= instructions.len() {
            break;
        }
    }

    i
}
