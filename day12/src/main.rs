use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs::read_to_string,
};

#[derive(Debug)]
struct Room {
    rec: Vec<Vec<u8>>,
    mun: Vec<Vec<u8>>,
}

#[derive(Debug, Eq, PartialEq)]
struct Pt {
    x: usize,
    y: usize,
}

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];
const SIDES: [Pt; 4] = [
    Pt { x: 0, y: N / 2 },
    Pt { x: N / 2, y: 0 },
    Pt { x: N / 2, y: N - 1 },
    Pt { x: N - 1, y: N / 2 },
];

fn parse_input(f: &str) -> HashMap<u8, Room> {
    let mut res = HashMap::new();

    let f: Vec<&str> = f.lines().collect();

    let mut i = 0;
    while i < f.len() {
        let name = f[i].as_bytes()[6];
        let mut j = i + 2;
        let mut rec: Vec<Vec<u8>> = Vec::new();
        while !f[j].is_empty() {
            rec.push(f[j].as_bytes().to_vec());
            j += 1;
        }
        j += 1;

        let mut mun: Vec<Vec<u8>> = Vec::new();
        while j < f.len() && !f[j].is_empty() {
            mun.push(f[j].as_bytes().to_vec());
            j += 1;
        }

        i = j + 2;
        res.insert(name, Room { rec, mun });
    }

    res
}

fn apply_dir(x: usize, y: usize, dir: usize) -> Option<(usize, usize)> {
    let (dx, dy) = DIRS[dir];
    let x = x.checked_add_signed(dx)?;
    let y = y.checked_add_signed(dy)?;
    (x < N && y < N).then_some((x, y))
}

fn solve_mun(mun: &[Vec<u8>]) -> Vec<Vec<usize>> {
    let mut res = vec![vec![usize::MAX; 4]; 4];

    for d in 0..4 {
        let mut q = VecDeque::new();
        let mut seen = vec![vec![false; N]; N];
        q.push_back((SIDES[d].x, SIDES[d].y, 0));

        while let Some((x, y, dist)) = q.pop_front() {
            if mun[y][x] == b'#' {
                continue;
            }
            if seen[x][y] {
                continue;
            }
            seen[x][y] = true;

            if let Some(d2) = SIDES.iter().position(|z| z == &Pt { x, y })
                && dist > 0
            {
                res[d][d2] = dist;
                continue;
            }

            for ds in 0..4 {
                if let Some((x2, y2)) = apply_dir(x, y, ds) {
                    q.push_back((x2, y2, dist + 1));
                }
            }
        }
    }

    res
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct St {
    dist: Reverse<usize>,
    x: usize,
    y: usize,
    side: usize,
}

fn solve_rec(
    rooms: &HashMap<u8, Room>,
    n: u8,
    level: usize,
    rec_sols: &mut HashMap<(u8, usize), Vec<Vec<usize>>>,
) -> Vec<Vec<usize>> {
    if level == 0 {
        return solve_mun(&rooms[&n].mun);
    }

    for l in &rooms[&n].rec {
        for &y in l {
            if !rec_sols.contains_key(&(y, level - 1)) {
                let s = solve_rec(rooms, y, level - 1, rec_sols);
                rec_sols.insert((y, level - 1), s);
            }
        }
    }

    let mut res = vec![vec![usize::MAX; 4]; 4];

    for d in 0..4 {
        let mut q: BinaryHeap<St> = BinaryHeap::new();
        let mut bests: Vec<Vec<Vec<usize>>> = vec![vec![vec![usize::MAX; 4]; N]; N];
        q.push(St {
            dist: Reverse(0),
            x: SIDES[d].x,
            y: SIDES[d].y,
            side: d,
        });

        while let Some(st) = q.pop() {
            if bests[st.x][st.y][st.side] <= st.dist.0 {
                continue;
            }

            bests[st.x][st.y][st.side] = st.dist.0;

            let room_name = rooms[&n].rec[st.y][st.x];
            let crossings = &rec_sols[&(room_name, level - 1)][st.side];

            if let Some(d2) = SIDES.iter().position(|p| p.x == st.x && p.y == st.y)
                && d2 != d
            {
                let cross = crossings[d2];
                if cross < usize::MAX {
                    res[d][d2] = res[d][d2].min(st.dist.0 + cross);
                }
            }

            for (ds, &cross) in crossings.iter().enumerate() {
                if let Some((x2, y2)) = apply_dir(st.x, st.y, ds)
                    && cross < usize::MAX
                {
                    let newdist = st.dist.0 + cross + 1;
                    q.push(St {
                        dist: Reverse(newdist),
                        x: x2,
                        y: y2,
                        side: 3 - ds,
                    });
                }
            }
        }
    }

    res
}

fn solve(rooms: &HashMap<u8, Room>) {
    let mut rec_sols = HashMap::new();

    let res = solve_rec(rooms, b'T', 9, &mut rec_sols);
    println!("{}", res[0][3]);
}

const USE_SAMPLE: bool = false;
const INPUT: (&str, usize) = if USE_SAMPLE {
    ("sample.txt", 5)
} else {
    ("input.txt", 19)
};
const N: usize = INPUT.1;

fn main() {
    let f = read_to_string(INPUT.0).unwrap();

    let rooms = parse_input(&f);
    assert!(N == rooms[&b'T'].mun.len());

    solve(&rooms);
}
