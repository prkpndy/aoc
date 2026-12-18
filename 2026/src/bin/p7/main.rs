use std::{collections::HashMap, env, fs};

use crate::Location::{At, Between, From};

struct Position {
    x: i64,
    y: i64,
}

enum Location {
    At(Position),
    From(String, Position),
    Between(String, String),
}

fn parse_input(input: &str) -> HashMap<String, Location> {
    let mut locations: HashMap<String, Location> = HashMap::new();

    let parse_position = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        Position {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    };

    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").unwrap();

        let location = if let Some(pos) = rest.strip_prefix("at ") {
            At(parse_position(pos))
        } else if let Some(names) = rest.strip_prefix("between ") {
            let (a, b) = names.split_once(" and ").unwrap();
            Between(a.to_string(), b.to_string())
        } else {
            let (offset, from) = rest.split_once(" from ").unwrap();
            Location::From(from.to_string(), parse_position(offset))
        };

        locations.insert(name.to_string(), location);
    }

    return locations;
}

fn get_position(locations: &HashMap<String, Location>, of: &str) -> Position {
    let loc = &locations[of];
    match loc {
        At(pos) => Position { x: pos.x, y: pos.y },
        From(s, pos) => {
            let p = get_position(locations, &s);
            Position {
                x: p.x + pos.x,
                y: p.y + pos.y,
            }
        }
        Between(s1, s2) => {
            let p1 = get_position(locations, &s1);
            let p2 = get_position(locations, &s2);
            Position {
                x: (p1.x + p2.x) / 2,
                y: (p1.y + p2.y) / 2,
            }
        }
    }
}

fn part1(input: &str) -> String {
    let locations = parse_input(input);
    let showel = get_position(&locations, "SHOVEL");

    let x = showel.x;
    let y = showel.y;
    return format!("{x},{y}");
}

fn part2(input: &str) -> i64 {
    input.lines().count() as i64 // TODO
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p7/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
