use std::{env, fs};

enum Condition {
    None,
    Lt(i64),
    Gt(i64),
}

enum Instruction {
    Add(i64, Condition),
    Sub(i64, Condition),
}

fn parse_input(input: &str) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for line in input.lines() {
        // e.g. ["acc", "=", "acc", "+", "48", "if", "acc", "<", "460"]
        let parts: Vec<&str> = line.split_whitespace().collect();

        let cond = if parts.len() == 5 {
            Condition::None
        } else {
            let y = parts[8].parse().unwrap();
            match parts[7] {
                "<" => Condition::Lt(y),
                ">" => Condition::Gt(y),
                other => panic!("unknown comparison: {other}"),
            }
        };

        let inst = match parts[3] {
            "+" => Instruction::Add(parts[4].parse().unwrap(), cond),
            "-" => Instruction::Sub(parts[2].parse().unwrap(), cond),
            other => panic!("unknown operator: {other}"),
        };

        instructions.push(inst);
    }

    instructions
}

fn part1(input: &str) -> i64 {
    let instructions = parse_input(input);

    let mut acc = 2026;
    for inst in instructions {
        match inst {
            Instruction::Add(x, cond) => match cond {
                Condition::None => acc = acc + x,
                Condition::Lt(y) => {
                    if acc < y {
                        acc = acc + x
                    }
                }
                Condition::Gt(y) => {
                    if acc > y {
                        acc = acc + x
                    }
                }
            },
            Instruction::Sub(x, cond) => match cond {
                Condition::None => acc = x - acc,
                Condition::Lt(y) => {
                    if acc < y {
                        acc = x - acc
                    }
                }
                Condition::Gt(y) => {
                    if acc > y {
                        acc = x - acc
                    }
                }
            },
        }
    }
    acc
}

fn part2(input: &str) -> i64 {
    input.lines().count() as i64 // TODO
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p11/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
