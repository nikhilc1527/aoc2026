use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, VecDeque}, fs::read_to_string};

fn parse_input(f: &str) -> Vec<Vec<Vec<char>>> {
    f.lines().map(|l| l.chars().collect()).collect::<Vec<Vec<char>>>().split(|x| x.is_empty()).map(Vec::from).collect()
}

fn find_mins(room: &[Vec<char>]) -> Vec<Vec<usize>> {
    let n = room.len();
    let m = room[0].len();
    assert!(room.iter().all(|row| row.len() == m));

    let mut mins = vec![vec![usize::MAX; m]; n];
    let mut q = VecDeque::new();

    for i in 0..n {
        for j in 0..m {
            if room[i][j] == 'S' {
                mins[i][j] = 0;
                q.push_back((i, j));
            }
        }
    }

    while let Some((i, j)) = q.pop_front() {
        let dist = mins[i][j] + 1;

        for (x, y) in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
            if room[x][y] != '#' && mins[x][y] == usize::MAX {
                mins[x][y] = dist;
                q.push_back((x, y));
            }
        }
    }
    mins
}

fn part1_room(room: &[Vec<char>]) -> usize {
    let n = room.len();
    let m = room[0].len();

    let mins = find_mins(room);

    let mut sum = 0;
    for i in 0..n {
        for j in 0..m {
            if room[i][j] == '@' {
                sum += mins[i][j];
            }
        }
    }

    sum
}

fn part1(rooms: &[Vec<Vec<char>>]) {
    let res = rooms.iter().map(|x| part1_room(x)).product::<usize>();

    println!("{res}");
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct State {
    score: Reverse<usize>,
    robs: [u16; 12],
    dist: usize,
}

impl State {
    fn new(robs: [u16; 12], dist: usize, mins: &[usize]) -> Self {
        let score = dist + robs.iter().map(|&id| mins[id as usize]).max().unwrap();
        Self {
            score: Reverse(score), robs, dist
        }
    }
}

fn part2_room(room: &[Vec<char>]) -> usize {
    let n = room.len();
    let m = room[0].len();

    assert!(n * m - 1 <= u16::MAX as usize);
    let mut mins: Vec<usize> = find_mins(room).into_iter().flatten().collect();
    mins[0] = 0;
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
                '#' => continue,
                '@' => {
                    robs[nrobs] = id;
                    nrobs += 1;
                }
                'S' => {
                    shels[nshels] = id;
                    nshels += 1;
                }
                '.' => {},
                _ => unreachable!()
            }

            for (d, [dx, dy]) in dirs.iter().copied().enumerate() {
                let newx = i.checked_add_signed(dx).unwrap();
                let newy = j.checked_add_signed(dy).unwrap();
                next[id as usize][d] = if room[newx][newy] == '#' {
                    id
                } else {
                    (newx * m + newy) as u16
                };
            }
        }
    }

    let mut vis: HashMap<[u16; 12], usize> = HashMap::new();

    let mut q: BinaryHeap<State> = BinaryHeap::new();
    q.push(State::new(robs, 0, &mins));

    while let Some(x) = q.pop() {
        if vis.contains_key(&x.robs) {
            continue;
        }
        vis.insert(x.robs, x.dist);
        if x.robs[..nrobs] == shels[..nshels] {
            break;
        }

        for d in 0..dirs.len() {
            let new_robs = x.robs.map(|id| next[id as usize][d]);
            if !vis.contains_key(&new_robs) {
                q.push(State::new(new_robs, x.dist + 1, &mins));
            }
        }
    }

    vis[&shels]
}

fn part2(rooms: &[Vec<Vec<char>>]) {
    let res = rooms.iter().map(|x| part2_room(x)).product::<usize>();

    println!("{res}");
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let rooms = parse_input(&f);
    part1(&rooms);
    part2(&rooms);
}
