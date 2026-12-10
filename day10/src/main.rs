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
struct State {
    robs: [u16; 12],
    dist: usize,
    score: usize,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.score.cmp(&self.score)
            .then_with(|| self.dist.cmp(&other.dist))
            .then_with(|| self.robs.cmp(&other.robs))
    }
}

impl State {
    fn new(robs: [u16; 12], dist: usize, mins: &[usize]) -> Self {
        let score = dist + robs.iter().map(|&id| mins[id as usize]).max().unwrap();
        Self {
            robs, dist, score
        }
    }
}

fn part2_room(room: &Vec<Vec<Cell>>) -> usize {
    let n = room.len();
    let m = room[0].len();

    assert!(n * m - 1 <= u16::MAX as usize);
    let mut mins: Vec<usize> = find_mins(room).into_iter().flatten().collect();
    mins[0] = 0; // The top-left wall is the padding ID.
    let dirs = [[-1,0],[1,0],[0,-1],[0,1]];
    let mut next = vec![[0u16; 4]; n * m];
    let mut robs = [0; 12];
    let mut shels = [0; 12];
    let mut nrobs = 0;
    let mut nshels = 0;

    for i in 0..n {
        for j in 0..m {
            let id = (i * m + j) as u16;
            match room[i][j] {
                Crys => continue,
                Rob => {
                    robs[nrobs] = id;
                    nrobs += 1;
                }
                Shel => {
                    shels[nshels] = id;
                    nshels += 1;
                }
                Path => {}
            }

            for (d, [dx, dy]) in dirs.iter().copied().enumerate() {
                let newx = i.checked_add_signed(dx).unwrap();
                let newy = j.checked_add_signed(dy).unwrap();
                next[id as usize][d] = if matches!(room[newx][newy], Crys) {
                    id
                } else {
                    (newx * m + newy) as u16
                };
            }
        }
    }

    let apply_dir = |v: &[u16; 12], d: usize| {
        let mut res = *v;
        for id in &mut res[..nrobs] {
            *id = next[*id as usize][d];
        }
        res
    };

    let mut vis: HashMap<[u16; 12], usize> = HashMap::new();

    let mut q: BinaryHeap<State> = BinaryHeap::new();
    q.push(State::new(robs, 0, &mins));

    while let Some(x) = q.pop() {
        if vis.contains_key(&x.robs) {
            continue;
        }
        vis.insert(x.robs, x.dist);
        if &x.robs[..nrobs] == &shels[..nshels] {
            break;
        }

        for d in 0..dirs.len() {
            let new_robs = apply_dir(&x.robs, d);
            if !vis.contains_key(&new_robs) {
                q.push(State::new(new_robs, x.dist + 1, &mins));
            }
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
