use std::{collections::HashMap, env, fs};

fn part1(input: &str) -> u64 {
    let nums: Vec<u64> = input.lines().map(|line| line.parse().unwrap()).collect();

    let mut counts: HashMap<u64, u64> = HashMap::new();
    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, u64)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    pairs.iter().take(3).map(|&(num, _)| num).product()
}

fn part2(input: &str) -> u64 {
    let nums: Vec<u64> = input.lines().map(|line| line.parse().unwrap()).collect();

    let mut counts: HashMap<u64, u64> = HashMap::new();
    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, u64)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| count);

    pairs.iter().take(3).map(|&(num, _)| num).product()
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p1/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
