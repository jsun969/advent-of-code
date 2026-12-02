use std::{collections::HashMap, fs};

fn main() {
    let mut input = fs::read_to_string("io/2/e2-2.in").unwrap();
    input.retain(|c| c.is_lowercase());
    let pos = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let q1 = || {
        let mut moves = 0;
        let mut cur_pos = 0;
        input.chars().for_each(|c| {
            let mut dist = pos[&c] - cur_pos;
            if dist <= 0 {
                dist += 6;
            }
            moves += dist;
            cur_pos = pos[&c];
        });
        moves
    };

    let q2 = || {
        let mut freq = HashMap::new();
        input.chars().for_each(|c| {
            freq.entry(c).and_modify(|f| *f += 1).or_insert(1);
        });
        let mut moves = 0;
        let mut cur_pos = 0;
        moves += freq[&'r'] * 6;
        ['v', 'b', 'g', 'y', 'o'].iter().for_each(|c| {
            if !freq.contains_key(c) {
                return;
            }
            let mut dist = pos[c] - cur_pos;
            if dist <= 0 {
                dist += 6;
            }
            moves += dist;
            moves += (freq[c] - 1) * 6;
            cur_pos = pos[c];
        });
        moves
    };

    println!("Question 1: {}", q1());
    println!("Question 2: {}", q2());
}
