use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, VecDeque}, fs::read_to_string};

use Cell::{Crys, Path, Rob, Shel};

#[derive(Clone, Copy)]
enum Cell {
    Rob,
    Shel,
    Crys,
    Path
}

fn c_to_cell(c: char) -> Cell {
    match c {
        '@' => Rob,
        'S' => Shel,
        '#' => Crys,
        '.' => Path,
        _ => unreachable!()
    }
}

fn parse_input(f: &str) -> Vec<Vec<Vec<Cell>>> {
    f.lines().map(|l| l.chars().map(c_to_cell).collect()).collect::<Vec<Vec<Cell>>>().split(|x| x.is_empty()).map(Vec::from).collect()
}

fn find_mins(room: &Vec<Vec<Cell>>) -> Vec<Vec<usize>> {
    let n = room.len();
    let m = room[0].len();
    assert!(room.iter().map(|x| x.len() == m).all(|x| x));

    let mut mins = vec![vec![usize::MAX; m]; n];
    let shels: Vec<(usize, usize)> = (0..n).map(|i| {
        (0..m).filter_map(move |j| {
            if matches!(room[i][j], Shel) {
                Some((i, j))
            } else {
                None
            }
        })
    }).flatten().collect();

    let mut q = shels.iter().copied().
        zip((0..=0).cycle()).collect::<VecDeque<_>>();

    while !q.is_empty() {
        let ((i, j), dist) = q.pop_front().unwrap();
        if mins[i][j] <= dist {
            continue;
        }

        if !matches!(room[i][j], Crys) {
            mins[i][j] = dist;
            q.push_back(((i+1, j), dist+1));
            q.push_back(((i-1, j), dist+1));
            q.push_back(((i, j+1), dist+1));
            q.push_back(((i, j-1), dist+1));
        }
    }

    mins
}

fn part1_room(room: &Vec<Vec<Cell>>) -> usize {
    let n = room.len();
    let m = room[0].len();

    let mins = find_mins(room);

    let mut sum = 0;
    for i in 0..n {
        for j in 0..m {
            if matches!(room[i][j], Rob) {
                sum += mins[i][j];
            }
        }
    }

    sum
}

fn part1(rooms: &Vec<Vec<Vec<Cell>>>) {
    let res = rooms.iter().map(part1_room).fold(1, |a, b| a * b);

    println!("{res}");
}

// fn fill_cc(cc: &mut Vec<Vec<usize>>, vis: &mut HashSet<(usize, usize)>, room: &Vec<Vec<Cell>>, i: usize, j: usize) -> usize {
//     if vis.contains(&(i, j)) || matches!(room[i][j], Crys) {
//         return 0;
//     }
//     vis.insert((i, j));
//     1 + fill_cc(cc, vis, room, i-1, j) + fill_cc(cc, vis, room, i+1, j) + fill_cc(cc, vis, room, i, j-1) + fill_cc(cc, vis, room, i, j+1)
// }

#[derive(Eq, PartialEq)]
struct State<'a> {
    robs: Vec<(usize, usize)>,
    dist: usize,
    mins: &'a Vec<Vec<usize>>,
}

impl PartialOrd for State<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        let x = self.dist + self.robs.iter().map(|&(i, j)| self.mins[i][j]).max().unwrap();
        let y = other.dist + other.robs.iter().map(|&(i, j)| other.mins[i][j]).max().unwrap();
        y.cmp(&x)
    }
}

fn part2_room(room: &Vec<Vec<Cell>>) -> usize {
    let n = room.len();
    let m = room[0].len();

    let mins = find_mins(room);
    // for i in 0..n {
    //     for j in 0..m {
    //         if mins[i][j] == usize::MAX {
    //             print!("   ");
    //         } else {
    //             print!("{:3}", mins[i][j]);
    //         }
    //     }
    //     println!();
    // }
    // println!();

    // let mut cc = vec![vec![0, m]; n];
    // let mut vis = HashSet::new();
    // for i in 0..n {
    //     for j in 0..m {
    //         let x = fill_cc(&mut cc, &mut vis, room, i, j);
    //         if x > 0 {
    //             print!("{},", x);
    //         }
    //     }
    // }
    // println!();

    let dirs = [[-1,0],[1,0],[0,-1],[0,1]];
    let apply_dir = |v: &Vec<(usize, usize)>, dir: &[i32]| {
        let dx = dir[0];
        let dy = dir[1];
        let mut res = Vec::new();
        for &(x, y) in v {
            let newx = ((x as i32) + dx) as usize;
            let newy = ((y as i32) + dy) as usize;
            if matches!(room[newx][newy], Crys) {
                res.push((x, y));
            } else {
                res.push((newx, newy));
            }
        }
        res
    };

    let robs: Vec<(usize, usize)> = (0..n).map(|i| {
        (0..m).filter_map(move |j| {
            if matches!(room[i][j], Rob) {
                Some((i, j))
            } else {
                None
            }
        })
    }).flatten().collect();
    let shels: Vec<(usize, usize)> = (0..n).map(|i| {
        (0..m).filter_map(move |j| {
            if matches!(room[i][j], Shel) {
                Some((i, j))
            } else {
                None
            }
        })
    }).flatten().collect();

    let mut vis: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();

    let mut q: BinaryHeap<State> = BinaryHeap::new();
    q.push(State {robs, dist: 0, mins: &mins});

    while let Some(x) = q.pop() {
        if vis.contains_key(&x.robs) {
            continue;
        }
        vis.insert(x.robs.clone(), x.dist);
        if x.robs == shels {
            break;
        }

        for d in dirs {
            let new_robs = apply_dir(&x.robs, &d);
            q.push(State {robs: new_robs, dist: x.dist + 1, mins: &mins});
        }
    }

    let res = vis[&shels];

    res
}

fn part2(rooms: &Vec<Vec<Vec<Cell>>>) {
    let res = rooms.iter().map(part2_room).fold(1, |a, b| a * b);

    println!("{res}");
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let rooms = parse_input(&f);
    part1(&rooms);
    part2(&rooms);
}
