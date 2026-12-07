use std::{collections::HashMap, fs::read_to_string};

use bimap::BiMap;
use nalgebra::{DMatrix, Vector2};

#[derive(Debug)]
enum Inp {
    Loc(i32, i32),
    Rel(String, i32, i32),
    Bet(String, String)
}

// actually doesnt work, some rules are overwritten, fortunately works for part1 but not part2
fn parse_input_p1(inp: &str) -> HashMap<String, Inp> {
    let mut res = HashMap::new();
    for l in inp.lines() {
        let s: Vec<_> = l.split(" ").collect();
        let a = s[0].to_string();
        match s[2] {
            "between" => {
                res.insert(a, Inp::Bet(s[3].to_string(), s[5].to_string()));
            },
            "at" => {
                let x = s[3].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.insert(a, Inp::Loc(x[0], x[1]));
            }
            _ => {
                let x = s[2].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.insert(a, Inp::Rel(s[4].to_string(), x[0], x[1]));
            }
        }
    }
    res
}

fn get_coord(inps: &HashMap<String, Inp>, coords: &mut HashMap<String, (i32, i32)>, n: &str) -> (i32, i32) {
    if coords.contains_key(n) {
        return coords[n];
    }

    match &inps[n] {
        Inp::Loc(x,y) => {
            coords.insert(n.to_string(), (*x,*y));
            return (*x,*y);
        },
        Inp::Rel(m, dx, dy) => {
            let (px,py) = get_coord(inps, coords, &m);
            let x = (px as i32 + dx) as i32;
            let y = (py as i32 + dy) as i32;
            coords.insert(n.to_string(), (x, y));
            return (x,y);
        },
        Inp::Bet(a, b) => {
            let (ax,ay) = get_coord(inps, coords, &a);
            let (bx,by) = get_coord(inps, coords, &b);
            let x = (ax+bx)/2;
            let y = (ay+by)/2;
            coords.insert(n.to_string(), (x, y));
            return (x,y);
        },
    }
}

fn part1(f: &str) {
    let inps = &parse_input_p1(f);
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let (x,y) = get_coord(inps, &mut coords, "SHOVEL");
    println!("{x},{y}");
}

fn parse_input_p2(inp: &str) -> Vec<(String, Inp)> {
    let mut res = Vec::new();
    for l in inp.lines() {
        let s: Vec<_> = l.split(" ").collect();
        let a = s[0].to_string();
        match s[2] {
            "between" => {
                res.push((a, Inp::Bet(s[3].to_string(), s[5].to_string())));
            },
            "at" => {
                let x = s[3].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.push((a, Inp::Loc(x[0], x[1])));
            }
            _ => {
                let x = s[2].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.push((a, Inp::Rel(s[4].to_string(), x[0], x[1])));
            }
        }
    }
    res
}

struct Equation<T> {
    terms: Vec<(T, f64)>,
    rhs: Vector2<f64>
}

fn solve(
    num_points: usize,
    equations: &[Equation<usize>],
) -> Option<Vec<Vector2<f64>>> {
    let m = equations.len();

    let mut a = DMatrix::<f64>::zeros(m, num_points);
    let mut b = DMatrix::<f64>::zeros(m, 2);

    for (i, eq) in equations.iter().enumerate() {
        for &(j, coefficient) in &eq.terms {
            a[(i, j)] += coefficient;
        }

        b[(i, 0)] = eq.rhs.x;
        b[(i, 1)] = eq.rhs.y;
    }

    let x = a.svd(true, true).solve(&b, 1e-10).ok()?;

    Some(
        (0..num_points)
            .map(|i| Vector2::new(x[(i, 0)], x[(i, 1)]))
            .collect()
    )
}

fn part2(f: &str) {
    let clues = parse_input_p2(f);
    let mut equations: Vec<_> = clues
        .iter()
        .map(|(p, clue)| match clue {
            Inp::Loc(x, y) => Equation {
                terms: vec![(p, 1.)],
                rhs: Vector2::new(*x as f64, *y as f64),
            },
            Inp::Rel(q, dx, dy) => Equation {
                terms: vec![(p, 1.), (q, -1.)],
                rhs: Vector2::new(*dx as f64, *dy as f64),
            },
            Inp::Bet(q, r) => Equation {
                terms: vec![(q, 1.), (r, 1.), (p, -2.)],
                rhs: Vector2::zeros(),
            },
        })
        .collect();

    let mut coords = HashMap::new();
    loop {
        let previous_len = equations.len();
        equations.retain_mut(|eq| {
            eq.terms.retain(|(point, coefficient)| {
                if let Some(&value) = coords.get(point) {
                    eq.rhs -= *coefficient * value;
                    false
                } else {
                    true
                }
            });
            match eq.terms.as_slice() {
                [] => false,
                &[(point, coefficient)] => {
                    coords.insert(point, eq.rhs / coefficient);
                    false
                }
                _ => true,
            }
        });
        if equations.len() == previous_len {
            break;
        }
    }

    let mut inds = BiMap::new();
    let mut get_ind = |point| {
        if let Some(&index) = inds.get_by_left(point) {
            index
        } else {
            let index = inds.len();
            inds.insert(point, index);
            index
        }
    };
    let equations: Vec<_> = equations
        .into_iter()
        .map(|eq| Equation {
            terms: eq
                .terms
                .into_iter()
                .map(|(point, coefficient)| (get_ind(point), coefficient))
                .collect(),
            rhs: eq.rhs,
        })
        .collect();

    let res = solve(inds.len(), &equations).expect("could not solve eqs");
    let sx = *inds.get_by_left(&"X".to_string()).unwrap();
    let x = res[sx][0].round();
    let y = res[sx][1].round();
    println!("{},{}", x, y);
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    part1(&f);
    part2(&f);
}
