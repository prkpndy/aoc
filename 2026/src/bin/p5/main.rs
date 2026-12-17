use std::{collections::HashSet, env, fs};

fn append(n: u64, a: u64) -> u64 {
    n * 10 + a
}

fn mul(n: u64, a: u64) -> u64 {
    n * a
}

fn div(n: u64, a: u64) -> u64 {
    n / a
}

fn replace(n: u64, a: &str, b: &str) -> u64 {
    n.to_string()
        .replace(a, b)
        .parse()
        .expect("failed to parse as u64")
}

fn oct(n: u64) -> u64 {
    format!("{n:o}")
        .parse()
        .expect("Failed to parse as u64 from oct string")
}

fn bksp(n: u64) -> u64 {
    n / 10
}

fn apply(n: u64, op: &str) -> u64 {
    let op = &op[1..op.len() - 1]; // remove [ and ]

    if op == "oct" {
        oct(n)
    } else if op == "bksp" {
        bksp(n)
    } else if let Some(a) = op.strip_prefix('*') {
        mul(n, a.parse().unwrap())
    } else if let Some(a) = op.strip_prefix('/') {
        div(n, a.parse().unwrap())
    } else if let Some((a, b)) = op.split_once("->") {
        replace(n, a, b)
    } else {
        append(n, op.parse().unwrap())
    }
}

fn dfs1(nums: &mut HashSet<u64>, ops: &[&str], n: u64, d: u64) {
    if d == 0 {
        return;
    }

    for op in ops {
        let num = apply(n, op);
        nums.insert(num);
        dfs1(nums, ops, num, d - 1);
    }
}

fn dfs2(nums: &mut HashSet<u64>, ops: &[&str], n: u64) {
    for op in ops {
        let num = apply(n, op);
        if num.to_string().len() <= 4 {
            if nums.insert(num) {
                dfs2(nums, ops, num);
            }
        }
    }
}

fn part1(input: &str) -> u64 {
    let mut nums: HashSet<u64> = HashSet::new();
    let ops: Vec<&str> = input.split_whitespace().collect();

    dfs1(&mut nums, &ops, 0, 3);

    nums.iter().sum()
}

fn part2(input: &str) -> u64 {
    let mut nums: HashSet<u64> = HashSet::new();
    let ops: Vec<&str> = input.split_whitespace().collect();

    dfs2(&mut nums, &ops, 0);

    nums.iter().sum()
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p5/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
