use std::{fs::read_to_string};

use Op::{Minus, Plus};

#[derive(Debug, Clone)]
enum Op {
    Plus,
    Minus
}

#[derive(Debug, Clone)]
struct Cond {
    lt: bool,
    amt: i64
}

#[derive(Debug, Clone)]
struct Instr {
    op: Op,
    amt: i64,
    cond: Option<Cond>,
}

fn parse_input(f: &str) -> Vec<Instr> {
    f.lines().map(|l| {
        let parse_cond = |xs: &[&str]| {
            let c = if xs[2] == "<" {
                true
            } else if xs[2] == ">" {
                false
            } else {
                unreachable!()
            };
            let amt = xs[3].parse::<i64>().unwrap();
            Cond {lt: c, amt}
        };
        let s = l.split(" ").skip(2).collect::<Vec<&str>>();
        let cond = if s.len() > 3 {
            Some(parse_cond(&s[3..]))
        } else {
            None
        };
        let x = if s[0] == "acc" {
            (Plus, s[2].parse::<i64>().unwrap())
        } else {
            (Minus, s[0].parse::<i64>().unwrap())
        };
        Instr {
            op: x.0, amt: x.1, cond
        }
    }).collect()
}

fn apply_instr(instr: &Instr, acc: i64) -> i64 {
    match &instr.cond {
        Some(cond) => {
            if cond.lt {
                if !(acc < cond.amt) {
                    return acc;
                }
            } else {
                if !(acc > cond.amt) {
                    return acc;
                }
            }
        },
        None => {}
    }
    match &instr.op {
        Plus => {
            acc + instr.amt
        },
        Minus => {
            instr.amt - acc
        }
    }
}

fn part1(instrs: &[Instr]) {
    let mut acc = 2026;
    for instr in instrs {
        acc = apply_instr(instr, acc);
    }
    println!("{acc}");
}

fn undo_instr(instr: &Instr, n: i64) -> Vec<i64> {
    match &instr.cond {
        None => {
            match instr.op {
                Plus => {
                    return vec![n-instr.amt];
                },
                Minus => {
                    return vec![instr.amt - n];
                }
            }
        },
        Some(cond) => {
            let mut res = Vec::new();

            let new_x = match instr.op {
                Plus => {
                    n - instr.amt
                },
                Minus => {
                    instr.amt - n
                }
            };
            if (cond.lt && !(new_x < cond.amt)) || (!cond.lt && !(new_x > cond.amt)) {

            } else {
                res.push(new_x);
            }

            if (cond.lt && !(n < cond.amt)) || (!cond.lt && !(n > cond.amt)) {
                res.push(n);
            }

            return res;
        }
    }
}

fn undo_range(instr: &Instr, r: [i64; 2]) -> Vec<[i64; 2]> {
    match &instr.cond {
        None => {
            let a = undo_instr(instr, r[0]);
            assert!(a.len() == 1);
            let a = a[0];
            let b = undo_instr(instr, r[1]);
            assert!(b.len() == 1);
            let b = b[0];

            return vec![[i64::min(a, b), i64::max(a, b)]];
        },
        Some(cond) => {
            let mut res = Vec::new();

            let mut new = instr.clone();
            new.cond = None;

            let a = undo_instr(&new, r[0]);
            assert!(a.len() == 1);
            let a = a[0];
            let b = undo_instr(&new, r[1]);
            assert!(b.len() == 1);
            let b = b[0];

            let clip_range = |x, y| {
                if cond.lt {
                    if x >= cond.amt {
                        return None;
                    } else {
                        return Some((x, i64::min(cond.amt-1, y)));
                    }
                } else {
                    if y <= cond.amt {
                        return None;
                    } else {
                        return Some((i64::max(cond.amt+1, x), y));
                    }
                }
            };

            if let Some((x, y)) = clip_range(i64::min(a, b), i64::max(a, b)) {
                res.push([x, y]);
            }
            if cond.lt {
                if r[1] >= cond.amt {
                    res.push([i64::max(r[0], cond.amt), r[1]]);
                }
            } else {
                if r[0] <= cond.amt {
                    res.push([r[0], i64::min(r[1], cond.amt)]);
                }
            }
            return res;
        }
    }
}

fn merge_ranges(x: &mut Vec<[i64; 2]>) {
    // x sorted
    let mut i = 0;
    let mut y = Vec::new();
    while i < x.len() {
        if i == x.len() - 1 {
            y.push(x[i]);
        } else {
            if x[i][1] >= x[i+1][0]-1 {
                x[i+1] = [x[i][0], i64::max(x[i][1], x[i + 1][1])];
            } else {
                y.push(x[i]);
            }
        }
        i += 1;
    }
    *x = y;
}

fn part2(instrs: &[Instr]) {
    let mut rs: Vec<[i64; 2]> = Vec::new();
    rs.push([2026, 2026]);
    for i in (0..instrs.len()).rev() {
        let mut x = Vec::new();
        for r in &rs {
            let n = undo_range(&instrs[i], *r);
            x.extend(n);
        }
        x.sort();
        merge_ranges(&mut x);
        rs = x;
    }
    let res: i64 = rs.iter().map(|[x, y]| y-x+1).sum();
    println!("{res}");
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let instrs = parse_input(&f);
    part1(&instrs);
    part2(&instrs);
}
