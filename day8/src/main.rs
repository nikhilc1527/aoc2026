use std::fs::read_to_string;

struct Input {
    seed: String,
    start: usize,
    len: usize
}

fn parse_input(f: &str) -> Input {
    let lines = f.lines().collect::<Vec<&str>>();
    let seed = lines[0].split(" ").collect::<Vec<_>>().last().unwrap().to_string();
    let start = lines[1].split(" ").collect::<Vec<_>>().last().unwrap().parse::<usize>().unwrap();
    let len   = lines[2].split(" ").collect::<Vec<_>>().last().unwrap().parse::<usize>().unwrap();
    Input {
        seed,
        start,
        len
    }
}

fn part1(input: &Input) {
    let mut s = input.seed.to_string();
    let mut i = 0;
    let mut j = 1;
    while s.len() < input.start + input.len {
        let r = s[i..i+j].to_string();
        i += 1;
        j += 1;
        s.extend(r.chars().rev());
    }
    let res = &s[input.start-1..input.start-1 + input.len];

    println!("{res}");
}

// solving n(n+1)/2 >= k ==> k >= (sqrt(1+8k)-1)/2
fn row(k: usize) -> usize {
    ((f64::sqrt((k as f64)*8.+1.)-1.)/2.).ceil() as usize
}

fn part2(input: &Input) {
    let n = input.seed.len();
    let first = input.start;
    let last = first + input.len;
    let mut res = "".to_string();

    for i in first..last {
        let mut j = i; // we want the jth letter, not letter at index j

        while j-1 >= n {
            let r = row(j-n);
            let b = n + r * (r - 1) / 2 + 1; // begin of that row
            let y = r * 2 - 1; // got jth letter from [rth letter, yth letter]
            let o = j - b; // offset in row
            let newj = y - o; // reverse offset
            j = newj;
        }
        res.push(input.seed.chars().nth(j-1).unwrap());
    }
    println!("{res}");
}

fn main() {
    let f = read_to_string("input.txt").unwrap();
    let mut input = parse_input(&f);
    part1(&input);
    input.start += 100000000000000;
    part2(&input);
}
