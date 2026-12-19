use std::{collections::HashSet, env, fs};

enum Condition {
    None,
    Lt(i64),
    Gt(i64),
}

enum Instruction {
    Add(i64, Condition),
    Sub(i64, Condition),
}

impl Instruction {
    /*
     * Conditional functions (otherwise f(x) = x)
     * The inverse below is the set of preimages for output y.
     * A term {value | condition} is included only when the condition holds.
     * The union may be empty or contain multiple values; duplicates count once.
     *
     * 1. f(x) = x + a if x < b, otherwise x.
     * f^(-1)(y) = {y - a | y < b + a} union {y | y >= b}
     *
     * 2. f(x) = x + a if x > b, otherwise x.
     * f^(-1)(y) = {y - a | y > b + a} union {y | y <= b}
     *
     * 3. f(x) = a - x if x < b, otherwise x.
     * f^(-1)(y) = {a - y | y > a - b} union {y | y >= b}
     *
     * 4. f(x) = a - x if x > b, otherwise x.
     * f^(-1)(y) = {a - y | y < a - b} union {y | y <= b}
     *
     */
    fn inverse(&self, acc: i64) -> Vec<i64> {
        match self {
            Instruction::Add(x, cond) => match cond {
                Condition::None => vec![acc - x],
                Condition::Lt(y) => {
                    let mut invs: Vec<i64> = Vec::new();
                    if acc < x + y {
                        invs.push(acc - x);
                    }
                    if acc >= *y {
                        invs.push(acc);
                    }
                    invs
                }
                Condition::Gt(y) => {
                    let mut invs: Vec<i64> = Vec::new();
                    if acc > x + y {
                        invs.push(acc - x);
                    }
                    if acc <= *y {
                        invs.push(acc);
                    }
                    invs
                }
            },
            Instruction::Sub(x, cond) => match cond {
                Condition::None => vec![x - acc],
                Condition::Lt(y) => {
                    let mut invs: Vec<i64> = Vec::new();
                    if acc > x - y {
                        invs.push(x - acc);
                    }
                    if acc >= *y {
                        invs.push(acc);
                    }
                    invs
                }
                Condition::Gt(y) => {
                    let mut invs: Vec<i64> = Vec::new();
                    if acc < x - y {
                        invs.push(x - acc);
                    }
                    if acc <= *y {
                        invs.push(acc);
                    }
                    invs
                }
            },
        }
    }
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

fn get_starts(starts: &mut HashSet<i64>, instructions: &Vec<Instruction>, i: usize, acc: i64) {
    let invs = instructions[i].inverse(acc);
    for inv in invs {
        if i == 0 {
            starts.insert(inv);
        } else {
            get_starts(starts, instructions, i - 1, inv);
        }
    }
}

fn part2(input: &str) -> usize {
    let instructions = parse_input(input);

    let acc = 2026;
    let mut starts: HashSet<i64> = HashSet::new();
    get_starts(&mut starts, &instructions, instructions.len() - 1, acc);

    starts.len()
}

fn main() {
    // "input" by default, or pass "example"
    let name = env::args().nth(1).unwrap_or("input".to_string());
    let input = fs::read_to_string(format!("src/bin/p11/{name}.txt")).unwrap();

    println!("part 1 = {}", part1(&input));
    println!("part 2 = {}", part2(&input));
}
