use std::{collections::{HashSet}, fs::read_to_string};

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

#[allow(unused)]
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

// fn find_locs(instrs: &[Instr], vis: &mut HashSet<(i64, usize)>, n: i64, i: usize, res: &mut HashSet<i64>) {
//     if vis.contains(&(n, i)) {
//         return;
//     }
//     vis.insert((n, i));
//     println!("{n},{i}");
//     if i == 0 {
//         res.insert(n);
//         return;
//         // return HashSet::from([n]);
//     }
//     let nexts = undo_instr(&instrs[i], n);
//     for next in nexts {
//         find_locs(instrs, vis, next, i-1, res);
//     }
// }
// fn find_locs(instrs: &[Instr], vis: &mut HashSet<(i64, usize)>, n: i64, i: usize, res: &mut HashSet<i64>) {
//     if vis.contains(&(n, i)) {
//         return;
//     }
//     vis.insert((n, i));
//     println!("{n},{i}");
//     if i == 0 {
//         res.insert(n);
//         return;
//         // return HashSet::from([n]);
//     }
//     match &instrs[i].cond {
//         None => {
//             match instrs[i].op {
//                 Plus => {
//                     find_locs(instrs, vis, n-instrs[i].amt, i-1, res);
//                     return;
//                 },
//                 Minus => {
//                     find_locs(instrs, vis, instrs[i].amt - n, i-1, res);
//                     return;
//                 }
//             }
//         },
//         Some(cond) => {
//             let new_x = match instrs[i].op {
//                 Plus => {
//                     n - instrs[i].amt
//                 },
//                 Minus => {
//                     instrs[i].amt - n
//                 }
//             };
//             if (cond.lt && !(new_x < cond.amt)) || (!cond.lt && !(new_x > cond.amt)) {

//             } else {
//                 find_locs(instrs, vis, new_x, i-1, res)
//             }

//             if (cond.lt && !(n < cond.amt)) || (!cond.lt && !(n > cond.amt)) {
//                 find_locs(instrs, vis, n, i-1, res)
//             } else {

//             }
//         }
//     }
// }

fn part2(instrs: &[Instr]) {
    // let nums = [412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
    //     448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
    //     478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507];
    // for &n in &nums {
    //     let mut acc = n;
    //     for instr in instrs {
    //         acc = apply_instr(instr, acc);
    //         print!("{acc:4},");
    //     }
    //     println!();
    // }

    // let mut vis = HashSet::new();
    // let mut new_instrs = vec![Instr {op: Minus, amt: 0, cond: None}];
    // new_instrs.extend_from_slice(instrs);
    // let mut res = HashSet::new();
    // find_locs(&new_instrs, &mut vis, 2026, new_instrs.len()-1, &mut res);
    // let mut res_sorted: Vec<_> = res.iter().collect();
    // res_sorted.sort();
    // println!("{:?}", res_sorted);
    // println!("{:?}", res_sorted.len());
    // println!("{:?}", nums);

    // let mut lev = vec![2026];
    let mut lev = HashSet::from([2026]);
    for i in (0..instrs.len()).rev() {
        let mut nex = HashSet::new();
        for &n in &lev {
            let nexts = undo_instr(&instrs[i], n);
            nex.extend(&nexts);
            println!("{n}{} -> {:?}", instrs[i].cond.clone().map(|_| 't').unwrap_or('f'), nexts);
        }
        lev = nex;
        println!("{}: {}", i, lev.len());
        if i == instrs.len() - 40 {
            break;
        }
    }
    println!("{}", lev.len());
}

fn main() {
    // let f = read_to_string("sample.txt").unwrap();
    let f = read_to_string("input.txt").unwrap();
    let instrs = parse_input(&f);
    // part1(&instrs);
    part2(&instrs);
}
