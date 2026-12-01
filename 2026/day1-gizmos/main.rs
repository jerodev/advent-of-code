use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut numbers: HashMap<&str, u16> = HashMap::new();

    input.lines()
        .for_each(| line | *numbers.entry(line).or_insert(0_u16) += 1);

    let mut number_list: Vec<(&str, u16)> = numbers.into_iter().collect();
    number_list.sort_by(|a, b| b.1.cmp(&a.1));

    multiply_three(&number_list);
    number_list.reverse();
    multiply_three(&number_list);
}

fn multiply_three(numbers: &Vec<(&str, u16)>) {
    let a: u32 = numbers[0].0.parse().unwrap();
    let b: u32 = numbers[1].0.parse().unwrap();
    let c: u32 = numbers[2].0.parse().unwrap();

    println!("{}x{}x{} = {}", a, b, c, a*b*c);
}
