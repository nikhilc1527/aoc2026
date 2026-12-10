use std::{cmp::Ordering::{Greater, Less}, fs::read_to_string, io::Error};

fn translate(c: char) -> i32 {
    match c as char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!()
    }
}

fn dist(a:i32, b: i32) -> i32 {
    (b - a - 6) % 6 + 6
}

fn part1() -> Result<(), Error> {
    let f = read_to_string("input.txt")?;
    let s = f.as_bytes();
    let mut last = 0;
    let mut total = 0;
    for i in 0..s.len()-1 {
        let c = s[i] as char;
        let cur = translate(c);
        total += dist(last, cur);
        last = cur;
    }
    println!("{total}");
    Ok(())
}

fn part2() -> Result<(), Error> {
    let f = read_to_string("input.txt")?;
    let mut s: Vec<_> = f.as_bytes()[0..f.as_bytes().len()-1].iter().map(|x| translate(*x as char)).collect();
    s.sort_by(|a,b| if *a == 0 {Less} else if *b == 0 {Greater} else {b.cmp(a)});
    let mut total = 0;
    let mut cur = 0;
    for x in s {
        total += dist(cur, x);
        cur = x;
    }
    println!("{total}");
    Ok(())
}

// fn part2() -> Result<(), Error> {
//     let f = read_to_string("sample.txt")?;
//     let mut freqs = DefaultHashMap::<i32, i32>::new();
//     for c in f.chars() {
//         if c != '\n' {
//             let x = translate(c);
//             freqs[x] += 1;
//         }
//     }
//     let mut cur = 0;
//     let mut total = 0;

//     total += 6 * freqs[0];

//     for i in (1..6).rev() {
//         if freqs[i] > 0 {
//             total += dist(cur, i);
//             total += 6 * freqs[i];
//             cur = i;
//         }
//     }

//     println!("{}", total);
//     Ok(())
// }

// roygbv
fn main() -> Result<(), Error> {
    part1()?;
    part2()?;
    Ok(())
}
