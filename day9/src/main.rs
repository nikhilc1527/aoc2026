use std::{collections::VecDeque, fmt::Debug, fs::read_to_string, mem::replace};

use St::*;

fn parse_input(f: &str) -> Vec<Vec<u8>> {
    f.lines().map(|l| l.as_bytes().iter().map(|x| *x).collect()).collect()
}

#[derive(Debug, Copy, Clone)]
enum St {
    Cant, Able, Need
}

impl Default for St {
    fn default() -> Self {
        Able
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Dirs {
    u: St,
    d: St,
    l: St,
    r: St,
}

impl Dirs {
    fn count_able(&self) -> usize {
        [self.u, self.d, self.l, self.r].iter().filter(|&&x| matches!(x, Able)).count()
    }
    fn count_need(&self) -> usize {
        [self.u, self.d, self.l, self.r].iter().filter(|&&x| matches!(x, Need)).count()
    }
}

fn get_score(grid: &Vec<Vec<u8>>) -> usize {
    let mut res = 0;
    for (i, r) in grid.iter().enumerate() {
        for (j, c) in r.iter().enumerate() {
            res += (1 + i + j*1000) * (match *c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0
            });
        }
    }
    res
}

fn tile_dirs(t: u8) -> [St; 4] {
    match t {
        b'#' => [Cant, Cant, Cant, Cant],
        b'|' => [Need, Need, Cant, Cant],
        b'-' => [Cant, Cant, Need, Need],
        b'7' => [Cant, Need, Need, Cant],
        b'F' => [Cant, Need, Cant, Need],
        b'L' => [Need, Cant, Cant, Need],
        b'J' => [Need, Cant, Need, Cant],
        _ => unreachable!(),
    }
}

fn apply_dirs(dirs: &mut [Vec<Dirs>], i: usize, j: usize, [u, d, l, r]: [St; 4]) -> [St; 4] {
    [
        replace(&mut dirs[i][j + 1].d, u),
        replace(&mut dirs[i + 2][j + 1].u, d),
        replace(&mut dirs[i + 1][j].r, l),
        replace(&mut dirs[i + 1][j + 2].l, r),
    ]
}

fn apply_tile(dirs: &mut [Vec<Dirs>], i: usize, j: usize, t: u8) -> [St; 4] {
    apply_dirs(dirs, i, j, tile_dirs(t))
}

fn get_dirs(grid: &[Vec<u8>]) -> (Vec<Vec<Dirs>>, VecDeque<(usize, usize)>) {
    assert!(grid.iter().all(|x| x.len() == grid[0].len()));

    let n = grid.len();
    let m = grid[0].len();
    let mut dirs = vec![vec![Dirs::default(); m+2]; n+2];

    let mut queue = VecDeque::new();
    for (i, r) in grid.iter().enumerate() {
        for (j, &c) in r.iter().enumerate() {
            if c == b'.' {
                queue.push_back((i, j));
            } else {
                apply_tile(&mut dirs, i, j, c);
            }
        }
    }

    for i in 0..n {
        dirs[i+1][1].l = Cant;
        dirs[i+1][m].r = Cant;
    }
    for j in 0..m {
        dirs[1][j+1].u = Cant;
        dirs[n][j+1].d = Cant;
    }

    (dirs, queue)
}

fn deductions(grid: &mut Vec<Vec<u8>>) {
    let n = grid.len();
    let m = grid[0].len();
    let (mut dirs, mut queue) = get_dirs(grid);

    while let Some((i, j)) = queue.pop_front() {
        if grid[i][j] != b'.' {
            continue;
        }

        let c = &dirs[i + 1][j + 1];
        let cnt_a = c.count_able();
        let cnt_n = c.count_need();
        if cnt_n != 2 && cnt_n + cnt_a != 2 {
            continue;
        }

        let connects = |dir| matches!(dir, Need) || (cnt_n < 2 && matches!(dir, Able));
        let t = match (connects(c.u), connects(c.d), connects(c.l), connects(c.r)) {
            (true, false, true, false) => b'J',
            (true, false, false, true) => b'L',
            (false, true, true, false) => b'7',
            (false, true, false, true) => b'F',
            (true, true, false, false) => b'|',
            (false, false, true, true) => b'-',
            _ => unreachable!(),
        };

        grid[i][j] = t;
        apply_tile(&mut dirs, i, j, t);

        if i > 0 && grid[i - 1][j] == b'.' {
            queue.push_back((i - 1, j));
        }
        if i + 1 < n && grid[i + 1][j] == b'.' {
            queue.push_back((i + 1, j));
        }
        if j > 0 && grid[i][j - 1] == b'.' {
            queue.push_back((i, j - 1));
        }
        if j + 1 < m && grid[i][j + 1] == b'.' {
            queue.push_back((i, j + 1));
        }
    }
}

fn part1(grid: &mut Vec<Vec<u8>>) {
    let score = get_score(&grid);

    println!("{score}");
}

fn get_tiles(c: &Dirs) -> impl Iterator<Item = u8> + '_ {
    [b'|', b'-', b'7', b'F', b'L', b'J'].into_iter().filter(|&t| fits(c, t))
}

fn fits(c: &Dirs, t: u8) -> bool {
    let [u, d, l, r] = tile_dirs(t);
    [(c.u, u), (c.d, d), (c.l, l), (c.r, r)].into_iter().all(|p| {
        matches!(p, (Able, _) | (Need, Need) | (Cant, Cant))
    })
}

// Part 2 uses the padded indices on both ends of an edge.
fn adj(i: usize, j: usize) -> [(usize, usize); 4] {
    [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)]
}

fn get_dir(c: &mut Dirs, k: usize) -> &mut St {
    match k {
        0 => &mut c.u,
        1 => &mut c.d,
        2 => &mut c.l,
        3 => &mut c.r,
        _ => unreachable!(),
    }
}

fn set_edge(dirs: &mut [Vec<Dirs>], i: usize, j: usize, k: usize, st: St) {
    let (x, y) = adj(i, j)[k];
    *get_dir(&mut dirs[i][j], k) = st;
    *get_dir(&mut dirs[x][y], k ^ 1) = st;
}

fn bt(v: &[(usize, usize)], mut dirs: Vec<Vec<Dirs>>) -> Option<Vec<Vec<Dirs>>> {
    let mut q = VecDeque::from_iter(v.iter().copied());
    loop {
        while let Some((i, j)) = q.pop_front() {
            let c = dirs[i][j];
            let cnt_n = c.count_need();
            let cnt_a = c.count_able();
            if cnt_n > 2 || cnt_n + cnt_a < 2 {
                return None;
            }
            let st = if cnt_n == 2 {
                Cant
            } else if cnt_n + cnt_a == 2 {
                Need
            } else {
                continue;
            };
            for (k, ((x, y), d)) in adj(i, j).into_iter().zip([c.u, c.d, c.l, c.r]).enumerate() {
                if matches!(d, Able) {
                    set_edge(&mut dirs, i, j, k, st);
                    q.push_back((x, y));
                }
            }
        }

        let mut vis = vec![vec![false; dirs[0].len()]; dirs.len()];
        for &(i, j) in v {
            if vis[i][j] {
                continue;
            }
            let mut st = vec![(i, j)];
            vis[i][j] = true;
            let mut cnt = 0;
            let mut ends = Vec::new();
            while let Some((x, y)) = st.pop() {
                cnt += 1;
                let c = dirs[x][y];
                if c.count_need() == 1 {
                    ends.push((x, y));
                }
                for ((a, b), d) in adj(x, y).into_iter().zip([c.u, c.d, c.l, c.r]) {
                    if matches!(d, Need) && !vis[a][b] {
                        vis[a][b] = true;
                        st.push((a, b));
                    }
                }
            }
            if cnt == 1 {
                continue;
            }
            let &[(i, j), (x, y)] = ends.as_slice() else {
                return (cnt == v.len()).then_some(dirs);
            };

            if cnt == v.len() {
                continue;
            }
            let c = dirs[i][j];
            let k = adj(i, j).into_iter().zip([c.u, c.d, c.l, c.r])
                .position(|(p, d)| p == (x, y) && matches!(d, Able));
            if let Some(k) = k {
                set_edge(&mut dirs, i, j, k, Cant);
                q.push_back((i, j));
                q.push_back((x, y));
            }
        }
        if q.is_empty() {
            break;
        }
    }

    let &(i, j) = v.iter()
        .filter(|&&(i, j)| dirs[i][j].count_able() > 0)
        .min_by_key(|&&(i, j)| get_tiles(&dirs[i][j]).count())?;
    let c = dirs[i][j];
    for t in get_tiles(&c) {
        let mut ds = dirs.clone();
        for (k, (d, st)) in [c.u, c.d, c.l, c.r].into_iter().zip(tile_dirs(t)).enumerate() {
            if matches!(d, Able) {
                set_edge(&mut ds, i, j, k, st);
            }
        }
        if let Some(ds) = bt(v, ds) {
            return Some(ds);
        }
    }
    None
}

fn part2(grid: &mut Vec<Vec<u8>>) {
    let (mut dirs, _) = get_dirs(grid);
    let mut v = Vec::new();
    for (i, r) in grid.iter().enumerate() {
        for (j, &t) in r.iter().enumerate() {
            if t != b'#' {
                v.push((i + 1, j + 1));
            }
            if t != b'.' {
                assert!(fits(&dirs[i + 1][j + 1], t), "incompatible traces");
                let [u, d, l, r] = tile_dirs(t);
                dirs[i + 1][j + 1] = Dirs { u, d, l, r };
            }
        }
    }

    let dirs = bt(&v, dirs).expect("no single circuit");
    for (i, j) in v {
        grid[i - 1][j - 1] = get_tiles(&dirs[i][j]).next().unwrap();
    }
    println!("{}", get_score(grid));
}

fn main() {
    let f = read_to_string("input.txt").unwrap();

    let mut grid = parse_input(&f);

    deductions(&mut grid);
    part1(&mut grid);
    part2(&mut grid);
}
