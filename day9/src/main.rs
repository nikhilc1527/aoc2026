use std::{collections::VecDeque, fmt::{Debug}, fs::read_to_string};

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

fn part1(mut grid: Vec<Vec<u8>>) {
    let n = grid.len();
    let m = grid[0].len();
    let mut dirs = vec![vec![Dirs::default(); m+2]; n+2];

    for (i, r) in grid.iter().enumerate() {
        for (j, c) in r.iter().enumerate() {
            let [x, y, z] = dirs.get_disjoint_mut([i, i+1, i+2]).unwrap();
            let u = &mut x[j+1];
            let [l, r] = y.get_disjoint_mut([j, j+2]).unwrap();
            let d = &mut z[j+1];

            match c { // need to block
                b'#' => {
                    u.d = Cant;
                    d.u = Cant;
                    l.r = Cant;
                    r.l = Cant;
                },
                b'.' => {  },
                b'|' => {
                    l.r = Cant;
                    r.l = Cant;
                    u.d = Need;
                    d.u = Need;
                },
                b'-' => {
                    u.d = Cant;
                    d.u = Cant;
                    l.r = Need;
                    r.l = Need;
                },
                b'7' => {
                    u.d = Cant;
                    d.u = Need;
                    r.l = Cant;
                    l.r = Need;
                },
                b'F' => {
                    u.d = Cant;
                    d.u = Need;
                    l.r = Cant;
                    r.l = Need;
                },
                b'L' => {
                    d.u = Cant;
                    u.d = Need;
                    l.r = Cant;
                    r.l = Need;
                },
                b'J' => {
                    d.u = Cant;
                    u.d = Need;
                    r.l = Cant;
                    l.r = Need;
                },
                _ => unreachable!()
            };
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

    let mut queue = VecDeque::new();
    for (i, r) in grid.iter().enumerate() {
        for (j, c) in r.iter().enumerate() {
            if *c == b'.' {
                queue.push_back((i, j));
            }
        }
    }

    while let Some((i, j)) = queue.pop_front() {
        if grid[i][j] != b'.' {
            continue;
        }
        let mut changed = false;

        let [x,y,z] = dirs.get_disjoint_mut([i,i+1,i+2]).unwrap();
        let u = &mut x[j+1];
        let [l, c, r] = y.get_disjoint_mut([j,j+1,j+2]).unwrap();
        let d = &mut z[j+1];
        let cnt_a = c.count_able();
        let cnt_n = c.count_need();

        if cnt_n == 2 || cnt_a == 2 || (cnt_n == 1 && cnt_a == 1) {
            if (matches!((c.u, c.l), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.u, c.l), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.u, c.l), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'J';
                u.d = Need;
                l.r = Need;
                r.l = Cant;
                d.u = Cant;
                changed = true;
            }
            else if (matches!((c.u, c.r), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.u, c.r), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.u, c.r), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'L';
                u.d = Need;
                r.l = Need;
                l.r = Cant;
                d.u = Cant;
                changed = true;
            }
            else if (matches!((c.d, c.l), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.d, c.l), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.d, c.l), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'7';
                d.u = Need;
                l.r = Need;
                r.l = Cant;
                u.d = Cant;
                changed = true;
            }
            else if (matches!((c.d, c.r), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.d, c.r), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.d, c.r), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'F';
                d.u = Need;
                r.l = Need;
                l.r = Cant;
                u.d = Cant;
                changed = true;
            }
            else if (matches!((c.u, c.d), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.u, c.d), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.u, c.d), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'|';
                d.u = Need;
                u.d = Need;
                r.l = Cant;
                l.r = Cant;
                changed = true;
            }
            else if (matches!((c.r, c.l), (Need, Need))) || (cnt_a == 2 && cnt_n == 0 && matches!((c.r, c.l), (Able, Able)))
                || (cnt_n == 1 && cnt_a == 1 && matches!((c.r, c.l), (Need, Able) | (Able, Need))) {
                grid[i][j] = b'-';
                r.l = Need;
                l.r = Need;
                d.u = Cant;
                u.d = Cant;
                changed = true;
            }
        }

        if changed {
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

    // let s = grid.iter().map(|v| v.iter().map(|&c| c as char).collect::<String>()).intersperse("\n".to_string()).collect::<String>();
    // println!("{s}");

    let score = get_score(&grid);

    println!("{score}");

    // for i in 0..n {
    //     for j in 0..m {
    //         println!("({i},{j}): {:?}", dirs[i][j]);
    //     }
    // }
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
//     let f =
// r"...
// .#.
// ...";
    let grid = parse_input(&f);

    part1(grid);
}
