use std::{
    collections::{HashMap, HashSet},
    env, fs,
};

fn bfs(g: &HashMap<u64, HashSet<u64>>, s: u64) -> HashMap<u64, u64> {
    let mut dist: HashMap<u64, u64> = HashMap::new();
    let mut visited: HashSet<u64> = HashSet::from([s]);
    let mut nodes: HashSet<u64> = HashSet::from([s]);
    let mut d = 0;

    while nodes.len() != 0 {
        let mut next: HashSet<u64> = HashSet::new();
        for a in nodes.iter() {
            dist.insert(*a, d);

            for b in g.get(a).unwrap() {
                if !visited.contains(b) {
                    next.insert(*b);
                    visited.insert(*b);
                }
            }
        }

        nodes = next;
        d += 1;
    }

    return dist;
}

fn part1(input: &str) -> i64 {
    let mut g: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines() {
        let (a, rest) = line.split_once('-').unwrap();
        let a: u64 = a.parse().unwrap();

        for b in rest.split(',') {
            let b: u64 = b.parse().unwrap();
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
        }
    }

    let n: u64 = g.len().isqrt() as u64;

    let corners: HashSet<u64> = g
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect();

    let diag1: HashSet<u64> = bfs(&g, *corners.iter().next().unwrap())
        .iter()
        .filter(|(_, v)| **v == n - 1)
        .map(|(&k, _)| k)
        .collect();

    let mut second_corner = 0;
    for c in corners {
        if diag1.contains(&c) {
            second_corner = c;
            break;
        }
    }

    let diag2: HashSet<u64> = bfs(&g, second_corner)
        .iter()
        .filter(|(_, v)| **v == n - 1)
        .map(|(&k, _)| k)
        .collect();

    let common: Vec<&u64> = diag1.intersection(&diag2).collect();
    assert_eq!(common.len(), 1, "expected exactly one middle light");

    *common[0] as i64
}

fn part2(input: &str) -> i64 {
    input.lines().count() as i64 // TODO
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p6/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
