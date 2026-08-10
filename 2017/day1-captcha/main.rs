use std::env::args;

fn main() {
    let Some(input) = args().nth(1) else {
        eprintln!("Input required as second arg");
        return;
    };

    let chars: Vec<u8> = input.into_bytes();

    println!("{}", run(&chars, 1));
    println!("{}", run(&chars, chars.len() / 2));
}

fn run(chars: &[u8], diff: usize) -> u32 {
    (0..chars.len())
        .map(|i| {
            if chars[i] == chars[(i + diff) % chars.len()] {
                return u32::from(chars[i] - b'0');
            }

            0
        })
        .sum()
}
