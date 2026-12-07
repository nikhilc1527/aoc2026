use std::{collections::HashMap, fs::read_to_string};

use bimap::BiMap;
use nalgebra::{DMatrix, Vector2};

#[derive(Debug)]
enum Inp {
    Loc(i32, i32),
    Rel(String, i32, i32),
    Bet(String, String)
}

// impl From<&Inp> for u8 {
//     fn from(inp: &Inp) -> Self {
//         match inp {
//             Inp::Loc ( .. ) => 0,
//             Inp::Rel ( .. ) => 1,
//             _ => 2
//         }
//     }
// }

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

struct Equation {
    terms: Vec<(usize, f64)>,
    rhs: Vector2<f64>
}

fn solve(
    num_points: usize,
    equations: &[Equation],
) -> Option<Vec<Vector2<f64>>> {
    let m = equations.len();

    // if m != num_points {
    //     return None;
    // }

    let mut a = DMatrix::<f64>::zeros(m, num_points);
    let mut b = DMatrix::<f64>::zeros(m, 2);

    for (i, eq) in equations.iter().enumerate() {
        for &(j, coefficient) in &eq.terms {
            a[(i, j)] += coefficient;
        }

        b[(i, 0)] = eq.rhs.x;
        b[(i, 1)] = eq.rhs.y;
    }

    // let x = a.lu().solve(&b)?;
    let x = a.svd(true, true).solve(&b, 1e-10).ok()?;

    Some(
        (0..num_points)
            .map(|i| Vector2::new(x[(i, 0)], x[(i, 1)]))
            .collect()
    )
}

fn part2(f: &str) {
    let inps = parse_input_p2(f);
    // let mut coords: HashMap<String, (i32, i32)> = HashMap::new();

    // inps.retain(|k, v| {
    //     if let Inp::Loc(x, y) = v {
    //         coords.insert(k.to_string(), (*x,*y));
    //         false
    //     }
    //     else {
    //         true
    //     }
    // });

    // let mut inds: HashMap<&String, usize> = HashMap::new();
    let mut inds: BiMap<&String, usize> = BiMap::new();
    let mut eqs = Vec::new();
    let mut i = 0;

    let mut get_ind = |k| {
        if !inds.contains_left(k) {
            inds.insert(k, i);
            i += 1;
        }
        *inds.get_by_left(k).unwrap()
    };

    for (p, inp) in &inps {
        let ip = get_ind(p);
        match inp {
            Inp::Loc(x, y) => {
                eqs.push(Equation {
                    terms: Vec::from([(ip, 1.)]),
                    rhs: Vector2::new(*x as f64, *y as f64)
                });
            }
            Inp::Rel(q, dx, dy) => {
                let iq = get_ind(q);
                eqs.push(Equation {
                    terms: Vec::from([(ip, 1.), (iq, -1.)]),
                    rhs: Vector2::new(*dx as f64, *dy as f64)
                });
            },
            Inp::Bet(q, r) => {
                // q + r - 2p = 0
                let iq = get_ind(q);
                let ir = get_ind(r);
                eqs.push(Equation {
                    terms: Vec::from([(iq, 1.), (ir, 1.), (ip, -2.)]),
                    rhs: Vector2::new(0., 0.)
                });
            }
        }
    }

    // for (s, (x,y)) in &coords {
    //     let is = get_ind(&s);
    //     eqs.push(Equation {
    //         terms: Vec::from([(is, 1.)]),
    //         rhs: Vector2::new(*x as f64, *y as f64)
    //     });
    // }

    // println!("{}, {}", eqs.len(), inds.len());

    let res = solve(inds.len(), &eqs).expect("could not solve eqs");

    // for (j, row) in res.iter().enumerate() {
    //     let x = row[0].round();
    //     let y = row[1].round();
    //     let sx = *inds.get_by_right(&j).unwrap();
    //     println!("{sx}: ({x}, {y})");
    // }
    // println!("{:?}", res);
    let sx = *inds.get_by_left(&"X".to_string()).unwrap();
    let x = res[sx][0].round();
    let y = res[sx][1].round();
    println!("{},{}", x, y);
}

// part 1 strats didnt work
// fn part2(f: &str) {
//     let mut inps = parse_input_p2(f);
//     let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
//     for (_, v) in inps.iter_mut() {
//         v.sort_by(|a, b| {
//             u8::from(a).cmp(&u8::from(b))
//         });
//     }

//     inps.retain(|k, v| {
//         if let Inp::Loc(x, y) = v[0] {
//             coords.insert(k.to_string(), (x,y));
//             false
//         }
//         else {
//             true
//         }
//     });

//     while !inps.is_empty() {
//         let mut removed = false;
//         inps.retain(|k, v| {
//             for inp in v {
//                 match inp {
//                     Inp::Rel(p, dx, dy) => {
//                         if let Some((x,y)) = coords.get(p) {
//                             coords.insert(k.to_string(), ((*x + *dx), (*y + *dy)));
//                             removed = true;
//                             return false;
//                         }
//                     },
//                     Inp::Bet(p, q) => {
//                         if let Some(&(x1,y1)) = coords.get(p) && let Some(&(x2,y2)) = coords.get(q) {
//                             let x = (x1+x2)/2;
//                             let y = (y1+y2)/2;
//                             coords.insert(k.to_string(), (x,y));
//                             removed = true;
//                             return false;
//                         }
//                     },
//                     Inp::Across {mid, otside} => {
//                         if let Some(&(x1,y1)) = coords.get(mid) && let Some(&(x2,y2)) = coords.get(otside) {
//                             let dx = (x2-x1)/2;
//                             let dy = (y2-y1)/2;
//                             let x  = x2 - 2*dx;
//                             let y  = y2 - 2*dy;
//                             coords.insert(k.to_string(), (x,y));
//                             removed = true;
//                             return false;
//                         }
//                     }
//                     _ => unreachable!()
//                 }
//             }

//             true
//         });
//         if !removed {
//             break;
//         }
//     }

//     println!("{inps:?}\n{coords:?}");

//     // let (x,y) = coords["X"];
//     // println!("{x},{y}");
// }

fn main() {
    let f = read_to_string("input.txt").unwrap();
    part1(&f);
    part2(&f);
}
