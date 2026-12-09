use std::collections::HashMap;
use std::fs;
use std::fs::File;

fn main() {
    let input_str = fs::read_to_string("input.txt").unwrap();

    let ids: Vec<u16> = input_str.lines().map(|x| x.parse().unwrap()).collect();

    let mut counts: HashMap<u16, u16> = HashMap::new();

    for &value in &ids {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut c = counts.iter().collect::<Vec<_>>();
    c.sort_by(|a, b| b.1.cmp(a.1));


    let mut product : u64 = 1;
    for i in 0 .. 3 {
        println!("{} {}", c[i].0, c[i].1);
        product *= *c[i].0 as u64;
    }

    println!("{}", product);
}