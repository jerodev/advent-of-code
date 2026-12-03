const TREE: u8 = b'#';

fn main() {
    let file = std::fs::read_to_string("input.txt").unwrap();
    let grid = file.lines()
        .map(|line| line.as_bytes())
        .collect::<Vec<&[u8]>>();

    let (square_count, rotated_count) = count_squares(&grid);
    println!("Squares: {}", square_count);
    println!("Rotated: {}", rotated_count);
    println!("Total: {}", square_count + rotated_count);
}

fn count_squares(grid: &[&[u8]]) -> (u32, u32) {
    let mut square_count = 0_u32;
    let mut rotated_square_count = 0_u32;

    for y in 0..grid.len()-1 {
        for x in 0..grid[y].len()-1 {
            if grid[y][x] == TREE {
                square_count += count_squares_from(grid, y, x);
                rotated_square_count += count_rotated_squares_from(grid, y, x);
            }
        }
    }

    (square_count, rotated_square_count)
}

fn count_squares_from(grid: &[&[u8]], y: usize, x: usize) -> u32 {
    let mut square_count = 0_u32;

    for d in 1..grid.len()-y {
        if x+d >= grid[y].len() {
            break;
        }

        if grid[y+d][x+d] == TREE && grid[y][x+d] == TREE && grid[y+d][x] == TREE {
            square_count += 1;
        }
    }

    square_count
}

fn count_rotated_squares_from(grid: &[&[u8]], y: usize, x: usize) -> u32 {
    let mut square_count: u32 = 0;

    for dy in 1..grid.len()-y {
        for dx in 1..grid[y].len()-x {
            if y+dy+dx >= grid.len() {
                break;
            }
            if dy > x {
                continue;
            }

            if grid[y+dy][x+dx] == TREE && grid[y+dx][x-dy] == TREE && grid[y+dy+dx][x+dx-dy] == TREE {
                square_count += 1;
            }
        }
    }

    square_count
}