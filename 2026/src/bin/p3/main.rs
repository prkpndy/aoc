use std::{env, fs};

fn part1(input: &str) -> i64 {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let r = grid.len();
    let c = grid[0].len();

    let mut a = 0;

    for i in 0..r {
        for j in 0..c {
            if grid[i][j] == '#' {
                let mut k = 1;
                loop {
                    if i + k >= r || j + k >= c {
                        break;
                    } else if grid[i + k][j + k] == '#'
                        && grid[i + k][j] == '#'
                        && grid[i][j + k] == '#'
                    {
                        a += 1;
                    }
                    k += 1;
                }
            }
        }
    }

    return a;
}

fn part2(input: &str) -> i64 {
    input.lines().count() as i64 // TODO
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p3/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
