#![allow(unused)]
use std::{collections::{BTreeSet, HashMap, HashSet}, fs::read_to_string};

fn part2() {
    let f = read_to_string("input.txt").unwrap();
    let v: Vec<Vec<char>> = f.lines().map(|l| l.chars().collect()).collect();
    let mut res = 0;
    let mut inds: Vec<(usize, usize)> = v.iter().enumerate().map(|(i, w)| w
        .iter().enumerate().filter_map(|(j, c)| if *c == '#' { Some((i as usize, j as usize)) } else { None })
        .collect::<Vec<(usize, usize)>>()).flatten().collect();
    inds.sort_by(|a, b| if a.0 == b.0 {a.1.cmp(&b.1)} else { a.0.cmp(&b.0) });
    let inds = inds;
    let n = v.len();
    let m = v[0].len();

    for (i, p1) in inds.iter().enumerate() {
        for (j, p2) in inds[i+1..].iter().enumerate() {
            let k1 = p2.0 - p1.0;
            if p2.1 <= p1.1 {
                continue;
            }
            let k2 = p2.1 - p1.1;

            let x2 = p2.0 + k2;
            if k1 > p2.1 {
                continue;
            }
            let y2 = p2.1 - k1;

            let x3 = x2 - k1;
            if k2 > y2 {
                continue;
            }
            let y3 = y2 - k2;

            if x2 < n {
                if v[x2][y2] == '#' && v[x3][y3] == '#' {
                    res += 1;
                }
            }
        }
    }

    println!("{res}");
}

fn part1_2() {
    let f = read_to_string("input.txt").unwrap();
    let v: Vec<Vec<char>> = f.lines().map(|l| l.chars().collect()).collect();
    let mut res = 0;
    let mut inds: Vec<(usize, usize)> = v.iter().enumerate().map(|(i, w)| w.iter().enumerate().filter_map(|(j, c)| if *c == '#' { Some((i, j)) } else { None })
        .collect::<Vec<(usize, usize)>>()).flatten().collect();
    inds.sort_by(|a, b| if a.0 == b.0 {a.1.cmp(&b.1)} else { a.0.cmp(&b.0) });
    let inds = inds;

    for (i, x) in inds.iter().enumerate() {
        for y in inds[i+1..].iter() {
            let k = y.0 - x.0;
            if y.0 <= x.0 || y.1 <= x.1 || y.1 - x.1 != k {
                continue;
            }

            if v[x.0+k][x.1] == '#' && v[x.0][x.1+k] == '#' {
                res += 1;
            }
        }
    }

    println!("{res}");
}

fn part1_1() {
    let f = read_to_string("input.txt").unwrap();
    let v: Vec<Vec<char>> = f.lines().map(|l| l.chars().collect()).collect();
    let n = v.len();
    let m = v[0].len();
    let mut res = 0;

    for i in 0..n {
        for j in 0..m {
            if v[i][j] == '#' {
                for k in 1..((n-i).min(m-j)) {
                    if v[i+k][j] == '#' && v[i][j+k] == '#' && v[i+k][j+k] == '#' {
                        res += 1;
                    }
                }
            }
        }
    }

    println!("{res}");
}

fn main() {
    part2();
}
