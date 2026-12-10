use std::{collections::HashMap, fs::read_to_string, io::Error};

fn part1() -> Result<(), Error> {
    let f = read_to_string("input.txt").expect("failed to read file").lines().map(|s| s.parse::<u32>().expect("failed to parse")).collect::<Vec<u32>>();
    let mut m = HashMap::new();
    for x in f {
        m.entry(x).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut v = m.iter().collect::<Vec<(&u32, &u32)>>();
    v.sort_by(|a, b| b.1.cmp(a.1));
    println!("{}", v[0].0*v[1].0*v[2].0);

    Ok(())
}

fn part2() -> Result<(), Error> {
    let f = read_to_string("input.txt").expect("failed to read file").lines().map(|s| s.parse::<u32>().expect("failed to parse")).collect::<Vec<u32>>();
    let mut m = HashMap::new();
    for x in f {
        m.entry(x).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut v = m.iter().collect::<Vec<(&u32, &u32)>>();
    v.sort_by(|a, b| b.1.cmp(a.1));
    v.reverse();
    println!("{}", v[0].0*v[1].0*v[2].0);

    Ok(())
}

fn main() -> Result<(), Error> {
    part2()?;
    Ok(())
}
