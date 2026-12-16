use std::{env, fs};

const N: usize = 6;

fn value(k: char) -> u64 {
    match k {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 6,
    }
}

fn part1(input: &str) -> u64 {
    let mut s = 0;
    let mut cur = 0;

    for c in input.chars() {
        let v = value(c);
        if v >= N as u64 {
            break;
        }
        if v > cur {
            s += v - cur;
        } else {
            s += 5 - cur + 1 + v;
        }
        cur = v;
    }

    return s;
}

fn part2(input: &str) -> u64 {
    // TODO
    let mut nums = vec![1; N];
    for c in input.chars() {
        let v = value(c);
        if v >= N as u64 {
            break;
        }
        nums[v as usize] += 1;
    }

    let mut s: u64 = 0;
    for (i, n) in nums.iter().enumerate() {
        s += ((N - i) * n) as u64;
    }

    return s;
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p2/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
