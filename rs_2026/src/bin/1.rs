use std::{collections::HashMap, fs};

fn q1(ids: &[u32]) -> u32 {
    let mut cnt = HashMap::new();
    ids.iter().for_each(|id| {
        cnt.entry(id).and_modify(|i| *i += 1).or_insert(1);
    });
    let mut sorted = cnt.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    *sorted[0].0 * *sorted[1].0 * *sorted[2].0
}

fn q2(ids: &[u32]) -> u32 {
    let mut cnt = HashMap::new();
    ids.iter().for_each(|id| {
        cnt.entry(id).and_modify(|i| *i += 1).or_insert(1);
    });
    let mut sorted = cnt.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    *sorted[0].0 * *sorted[1].0 * *sorted[2].0
}

fn main() {
    let input = fs::read_to_string("io/1/puzzle.in");
    let ids: Vec<u32> = input
        .unwrap()
        .split_whitespace()
        .map(|s| s.parse::<u32>().unwrap())
        .collect();
    println!("q1: {}", q1(&ids));
    println!("q2: {}", q2(&ids));
}
