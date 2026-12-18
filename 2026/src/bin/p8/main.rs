use std::{env, fs};

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Input {
    let values: Vec<&str> = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect();

    Input {
        seed: values[0].to_string(),
        start: values[1].parse().unwrap(),
        length: values[2].parse().unwrap(),
    }
}

fn part1(input: &str) -> String {
    let input = parse_input(input);
    let req_len = input.start + input.length - 1;
    let mut pw = input.seed;
    let mut n = 0;

    while pw.len() < req_len {
        let slice = &pw[n..2 * n + 1];
        let rev: String = slice.chars().rev().collect();
        pw.push_str(&rev);
        n += 1;
    }

    return pw[(input.start - 1)..(input.start - 1 + input.length)].to_string();
}

fn part2(input: &str) -> i64 {
    input.lines().count() as i64 // TODO
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p8/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
