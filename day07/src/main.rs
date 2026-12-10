use std::{collections::HashMap, fs::read_to_string};

use z3::{SatResult, Solver, ast::Real};

#[derive(Debug)]
enum Clue {
    Loc(i32, i32),
    Rel(String, i32, i32),
    Bet(String, String)
}

// actually doesnt work, some rules are overwritten, fortunately works for part1 but not part2
fn parse_input_p1(f: &str) -> HashMap<String, Clue> {
    let mut res = HashMap::new();
    for l in f.lines() {
        let s: Vec<_> = l.split(" ").collect();
        let a = s[0].to_string();
        match s[2] {
            "between" => {
                res.insert(a, Clue::Bet(s[3].to_string(), s[5].to_string()));
            },
            "at" => {
                let x = s[3].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.insert(a, Clue::Loc(x[0], x[1]));
            }
            _ => {
                let x = s[2].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.insert(a, Clue::Rel(s[4].to_string(), x[0], x[1]));
            }
        }
    }
    res
}

fn get_coord(clues: &HashMap<String, Clue>, coords: &mut HashMap<String, (i32, i32)>, n: &str) -> (i32, i32) {
    if coords.contains_key(n) {
        return coords[n];
    }

    match &clues[n] {
        Clue::Loc(x,y) => {
            coords.insert(n.to_string(), (*x,*y));
            return (*x,*y);
        },
        Clue::Rel(m, dx, dy) => {
            let (px,py) = get_coord(clues, coords, &m);
            let x = (px as i32 + dx) as i32;
            let y = (py as i32 + dy) as i32;
            coords.insert(n.to_string(), (x, y));
            return (x,y);
        },
        Clue::Bet(a, b) => {
            let (ax,ay) = get_coord(clues, coords, &a);
            let (bx,by) = get_coord(clues, coords, &b);
            let x = (ax+bx)/2;
            let y = (ay+by)/2;
            coords.insert(n.to_string(), (x, y));
            return (x,y);
        },
    }
}

fn part1(f: &str) {
    let clues = &parse_input_p1(f);
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let (x,y) = get_coord(clues, &mut coords, "SHOVEL");
    println!("{x},{y}");
}

fn parse_input_p2(f: &str) -> Vec<(String, Clue)> {
    let mut res = Vec::new();
    for l in f.lines() {
        let s: Vec<_> = l.split(" ").collect();
        let a = s[0].to_string();
        match s[2] {
            "between" => {
                res.push((a, Clue::Bet(s[3].to_string(), s[5].to_string())));
            },
            "at" => {
                let x = s[3].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.push((a, Clue::Loc(x[0], x[1])));
            }
            _ => {
                let x = s[2].split(",").map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>();
                res.push((a, Clue::Rel(s[4].to_string(), x[0], x[1])));
            }
        }
    }
    res
}

struct Equation<'a> {
    terms: Vec<(&'a str, i64)>,
    rhs: (i32, i32),
}

fn part2(f: &str) {
    let clues = parse_input_p2(f);
    let equations = clues.iter().map(|(p, clue)| match clue {
        Clue::Loc(x, y) => Equation {
            terms: vec![(p, 1)],
            rhs: (*x, *y),
        },
        Clue::Rel(q, dx, dy) => Equation {
            terms: vec![(p, 1), (q, -1)],
            rhs: (*dx, *dy),
        },
        Clue::Bet(q, r) => Equation {
            terms: vec![(q, 1), (r, 1), (p, -2)],
            rhs: (0, 0),
        },
    });

    let solver = Solver::new_for_logic("QF_LRA").unwrap();
    let mut points = HashMap::new();
    for equation in equations {
        let mut axes: [Vec<Real>; 2] = std::array::from_fn(|_| Vec::with_capacity(equation.terms.len()));
        for (point, coefficient) in equation.terms {
            let variables = points.entry(point).or_insert_with(|| {
                [
                    Real::new_const(format!("{point}_x")),
                    Real::new_const(format!("{point}_y")),
                ]
            });
            let coefficient = Real::from_rational(coefficient, 1);
            for (terms, variable) in axes.iter_mut().zip(variables.iter()) {
                terms.push(variable * &coefficient);
            }
        }
        let (x, y) = equation.rhs;
        for (terms, rhs) in axes.iter().zip([x, y]) {
            solver.assert(Real::add(terms).eq(Real::from_rational(i64::from(rhs), 1)));
        }
    }

    assert_eq!(solver.check(), SatResult::Sat, "unsat");
    let model = solver.get_model().unwrap();
    let [x, y] = points.get("X").expect("couldnt solve X").each_ref().map(|point| {
        model.eval(point, false).unwrap().approx_f64().round()
    });
    println!("{},{}", x, y);
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    part1(&f);
    part2(&f);
}
