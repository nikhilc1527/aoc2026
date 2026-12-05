#[allow(unused)]
use std::{fs::read_to_string, time::Instant};

#[allow(unused)]
fn part2(f: &str) {
    part1(&f.lines().collect::<String>());
}

#[allow(unused)]
fn part1(f: &str) {
    let mut res = 0;
    for l in f.lines() {
        let b = l.as_bytes();
        for i in 1..=b.len() {
            let mut valid = true;
            for j in 0..i {
                let mut c = b'?';
                let mut k = j;
                while k < b.len() {
                    if c == b[k] || b[k] == b'?' {

                    } else if c == b'?' {
                        c = b[k];
                    } else {
                        valid = false;
                        break;
                    }
                    k += i;
                }
                if !valid {
                    break;
                }
            }
            if valid {
                res += i;
                break;
            }
        }
    }
    println!("{res}");
}

fn main() {
    let f = read_to_string("input.txt").expect("Unable to read file");
    // let now = Instant::now();
    part1(&f);
    // println!("part1: {:?}", now.elapsed());
    // let now = Instant::now();
    part2(&f);
    // println!("part2: {:?}", now.elapsed());
}
