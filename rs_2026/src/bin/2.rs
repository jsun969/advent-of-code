use std::{collections::HashMap, fs};

fn main() {
    let mut input = fs::read_to_string("io/2/p.in").unwrap();
    input.retain(|c| c.is_lowercase());
    let pos = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let q1 = || {
        let mut moves = 0;
        let mut cur_pos = 0;
        input.chars().for_each(|c| {
            moves += (6 + pos[&c] - cur_pos) % 6;
            cur_pos = pos[&c];
        });
        moves
    };

    let q2 = || {
        let mut freq = HashMap::new();
        input.chars().for_each(|c| {
            freq.entry(c).and_modify(|f| *f += 1).or_insert(1);
        });
        let mut moves = if freq.contains_key(&'r') {
            freq[&'r'] * 6
        } else {
            0
        };
        let mut cur_pos = 0;
        ['v', 'b', 'g', 'y', 'o'].iter().for_each(|c| {
            if !freq.contains_key(c) {
                return;
            }
            moves += (6 + pos[c] - cur_pos) % 6;
            moves += (freq[c] - 1) * 6;
            cur_pos = pos[c];
        });
        moves
    };

    println!("Question 1: {}", q1());
    println!("Question 2: {}", q2());
}
