use std::{collections::{HashMap, HashSet}, fs::read_to_string};

use defaultmap::DefaultBTreeMap;

fn parse_input(inp: &str) -> DefaultBTreeMap<usize, Vec<usize>> {
    let mut adj: DefaultBTreeMap<usize, Vec<usize>> = DefaultBTreeMap::new();
    for l in inp.lines() {
        let mut s1 = l.split("-");
        let x = s1.next().unwrap().parse::<usize>().unwrap();
        let s2 = s1.next().unwrap().split(",").map(|y| y.parse::<usize>().unwrap());
        for y in s2 {
            adj[x].push(y);
            adj[y].push(x);
        }
    }
    adj
}

fn part2(adj: &DefaultBTreeMap<usize, Vec<usize>>) {
    let corner = adj.keys().find(|&x| adj[x].len() == 2).unwrap();
    let mut vis = HashSet::new();
    let mut level = Vec::from([*corner]);
    let mut levels = Vec::new();
    while !level.is_empty() {
        let mut next: Vec<usize> = Vec::new();
        for (j, &q) in level.iter().enumerate() {
            vis.insert(q);
            let kids: Vec<usize> = adj[q].iter().filter_map(|x| if !vis.contains(x) {Some(*x)} else {None}).collect();
            if j == 0 {
                next.extend(&kids);
                continue;
            }
            else {
                if !kids.contains(&next[next.len()-1]) {
                    let n = next.len();
                    next.swap(n-2, n-1);
                }
                let k = next[next.len()-1];
                let good = kids.iter().filter(|x| **x != k);
                next.extend(good);
            }
        }
        levels.push(level);
        level = next;
    }
    let mut coords = HashMap::new();
    let n = (levels.len() + 1) / 2;
    for (d, level) in levels.iter().enumerate() {
        for (i, val) in level.iter().enumerate() {
            let y = usize::min(d, n-1)-i;
            let x = d - y;
            coords.insert(val, (x,y));
        }
    }

    // println!("{levels:?}");
    // println!("{coords:?}");
    // println!("1: {:?}, 2: {:?}, 3: {:?}, 2026: {:?}", coords[&1], coords[&2], coords[&3], coords[&2026]);
    // let c1 = coords[&1];
    // let c2 = coords[&2];
    // let c3 = coords[&3];
    let c6 = coords[&2026];

    // println!("c1: {:?}, c2: {:?}, c3: {:?}, c6: {:?}", c1, c2, c3, c6);
    let res = (60 - c6.0, 66 - c6.1);
    println!("{},{}", res.0, res.1);
}

fn part1(adj: &DefaultBTreeMap<usize, Vec<usize>>) {
    let mut level = Vec::new();
    let mut vis: HashSet<usize> = HashSet::new();
    for &k in adj.keys() {
        if adj[k].len() == 2 || adj[k].len() == 3 {
            level.push(k);
            vis.insert(k);
        }
    }

    let mut next;
    loop {
        if level.len() == 1 {
            println!("{}", level[0]);
            break;
        }
        next = Vec::new();
        for &x in &level {
            for &y in &adj[x] {
                if !vis.contains(&y) {
                    vis.insert(y);
                    next.push(y);
                }
            }
        }
        level = next;
    }
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let adj = parse_input(&f);
    part1(&adj);
    part2(&adj);
}
