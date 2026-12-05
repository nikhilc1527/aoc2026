use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug, Clone, Copy)]
enum Op {
    Oct, Bksp, Arr(char, char), Mult(u32), Digit(u32), Div(u32)
}

fn parse_op(s: &str) -> Op {
    match s {
        "[bksp]" => return Op::Bksp,
        "[oct]" => return Op::Oct,
        _ => {}
    };
    match s.as_bytes() {
        [b'[', c, b']'] => return Op::Digit(*c as u32 - b'0' as u32),
        [b'[', b'*', c, b']'] => return Op::Mult(*c as u32 - b'0' as u32),
        [b'[', b'/', c, b']'] => return Op::Div(*c as u32 - b'0' as u32),
        [b'[', a, b'-', b'>', b, b']'] => return Op::Arr(*a as char, *b as char),
        _ => panic!("got to here for {}", s)
    };
}

fn perform(op: Op, s: String) -> String {
    match op {
        Op::Oct => { format!("{:o}", s.parse::<u32>().unwrap()) },
        Op::Bksp => if s.len() == 1 {"0".to_string()} else { s[..s.len()-1].to_string() },
        Op::Digit(c) => s + &c.to_string(),
        Op::Mult(y) => (s.parse::<u32>().unwrap() * y).to_string(),
        Op::Div(y) => (s.parse::<u32>().unwrap() / y).to_string(),
        Op::Arr(a,b) => s.chars().map(|c| if c == a {b} else {c}).collect(),
    }
}

fn find_nums(ops: &[Op], s: String, set: &mut HashSet<u32>) {
    let n = s.parse::<u32>().unwrap();
    if s.len() > 4 || set.contains(&n) {
        return;
    }
    set.insert(n);

    for &op in ops {
        find_nums(ops, perform(op, s.clone()), set);
    }
}

fn part2(ops: &[Op]) {
    let mut set = HashSet::new();
    find_nums(ops, "0".to_string(), &mut set);
    let sum: u32 = set.iter().sum();
    println!("{sum}");
}

fn part1(ops: &[Op]) {
    let mut set = HashSet::new();
    for &a in ops {
        for &b in ops {
            for &c in ops {
                let num = perform(a, perform(b, perform(c, "0".to_string()))).parse::<u32>().unwrap();
                set.insert(num);
            }
        }
    }
    let sum: u32 = set.iter().sum();
    println!("{sum}");
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let ops_s = f.strip_suffix("\n").unwrap().split(" ").collect::<Vec<_>>();
    let ops = ops_s.iter().map(|s| parse_op(s)).collect::<Vec<Op>>();
    part1(&ops);
    part2(&ops);
}
