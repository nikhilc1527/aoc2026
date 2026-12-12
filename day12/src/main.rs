use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, VecDeque}, fs::read_to_string};

#[derive(Debug)]
struct Room {
    rec: Vec<Vec<u8>>,
    mun: Vec<Vec<u8>>,
}

#[derive(Debug, Eq, PartialEq)]
struct Pt {
    x: i64,
    y: i64,
}

const DIRS:  [Pt; 4] = [Pt {x: -1, y: 0}, Pt {x: 0, y: -1}, Pt {x: 0, y: 1}, Pt {x: 1, y: 0}];
const SIDES: [Pt; 4] = [
    Pt {x: 0, y: N/2},
    Pt {x: N/2, y: 0},
    Pt {x: N/2, y: N-1},
    Pt {x: N-1, y: N/2},
];

fn parse_input(f: &str) -> HashMap<u8, Room>{
    let mut res = HashMap::new();

    let f: Vec<&str> = f.lines().collect();

    let mut i = 0;
    while i < f.len() {
        let name = f[i].as_bytes()[6];
        let mut j = i+2;
        let mut rec: Vec<Vec<u8>> = Vec::new();
        while f[j] != "" {
            rec.push(f[j].as_bytes().to_vec());
            j += 1;
        }
        j += 1;

        let mut mun: Vec<Vec<u8>> = Vec::new();
        while j < f.len() && f[j] != "" {
            mun.push(f[j].as_bytes().to_vec());
            j += 1;
        }
        j += 2;
        i = j;
        res.insert(name, Room {rec, mun});
    }

    res
}

fn apply_dir(x: i64, y: i64, dir: usize) -> Option<(i64, i64)> {
    let newx = x + DIRS[dir].x;
    let newy = y + DIRS[dir].y;
    if newx >= 0 && newx < N && newy >= 0 && newy < N {
        Some((newx, newy))
    } else {
        None
    }
}

fn solve_mun(mun: &Vec<Vec<u8>>) -> Vec<Vec<usize>> {
    let mut res = vec![vec![usize::MAX; 4]; 4];

    for d in 0..4 {
        let mut q = VecDeque::new();
        let mut seen = vec![vec![false; N as usize]; N as usize];
        q.push_back((SIDES[d].x, SIDES[d].y, 0));

        while let Some((x, y, dist)) = q.pop_front() {
            if mun[y as usize][x as usize] == b'#' {
                continue;
            }
            if seen[x as usize][y as usize] {
                continue;
            }
            seen[x as usize][y as usize] = true;

            if let Some(d2) = SIDES.iter().position(|z| z == &Pt{x, y}) && dist > 0 {
                res[d][d2] = dist;
                continue;
            }

            for ds in 0..4 {
                if let Some((x2, y2)) = apply_dir(x, y, ds) {
                    q.push_back((x2, y2, dist+1));
                }
            }
        }
    }

    res
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct St {
    dist: Reverse<usize>,
    x: i64,
    y: i64,
    side: usize
}

fn solve_rec(rooms: &HashMap<u8, Room>, n: u8, level: usize, mun_sols: &HashMap<u8, Vec<Vec<usize>>>, rec_sols: &mut HashMap<(u8, usize), Vec<Vec<usize>>>) -> Vec<Vec<usize>> {
    if level == 0 {
        return mun_sols[&n].clone();
    }

    for l in &rooms[&n].rec {
        for &y in l {
            if !rec_sols.contains_key(&(y, level-1)) {
                let s = solve_rec(rooms, y, level-1, mun_sols, rec_sols);
                rec_sols.insert((y, level-1), s);
            }
        }
    }

    let mut res = vec![vec![usize::MAX; 4]; 4];

    for d in 0..4 {
        let mut q: BinaryHeap<St> = BinaryHeap::new();
        let mut bests: Vec<Vec<Vec<usize>>> = vec![vec![vec![usize::MAX; 4]; N as usize]; N as usize];
        q.push(St { dist: Reverse(0), x: SIDES[d].x, y: SIDES[d].y, side: d });

        while let Some(st) = q.pop() {
            if bests[st.x as usize][st.y as usize][st.side] <= st.dist.0 {
                continue;
            }

            bests[st.x as usize][st.y as usize][st.side] = st.dist.0;

            let room_name = rooms[&n].rec[st.y as usize][st.x as usize];
            let crossings = &rec_sols[&(room_name, level-1)][st.side];

            if let Some(d2) = SIDES.iter().position(|p| p.x == st.x && p.y == st.y)
                && d2 != d
            {
                let cross = crossings[d2];
                if cross < usize::MAX {
                    res[d][d2] = res[d][d2].min(st.dist.0 + cross);
                }
            }

            for ds in 0..4 {
                if let Some((x2, y2)) = apply_dir(st.x, st.y, ds) {
                    let cross = crossings[ds];
                    if cross < usize::MAX {
                        let newdist = st.dist.0 + cross + 1;
                        q.push(St { dist: Reverse(newdist), x: x2, y: y2, side: 3-ds });
                    }
                }
            }
        }
    }

    res
}

fn solve(rooms: &HashMap<u8, Room>) {
    let mut mun_sols = HashMap::new();

    for (&name, r) in rooms {
        // let s = solve_mun(&r.mun);
        // println!("{}:", *name as char);
        // for x in 0..4 {
        //     for y in 0..4 {
        //         if s[x][y] == usize::MAX {
        //             print!(" x ");
        //         } else {
        //             print!("{:^3}", s[x][y]);
        //         }
        //     }
        //     println!();
        // }
        // println!();

        let s = solve_mun(&r.mun);
        mun_sols.insert(name, s);
    }

    let mut rec_sols = HashMap::new();
    let res = solve_rec(rooms, b'T', 9, &mun_sols, &mut rec_sols);
    println!("{}", res[0][3]);
}

const N: i64 = 19;
fn main() {
    let f = read_to_string("input.txt").unwrap();

    let rooms = parse_input(&f);
    assert!(N as usize == rooms[&b'T'].mun.len());

    solve(&rooms);
}
