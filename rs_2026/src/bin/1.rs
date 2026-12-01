use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, fs};

fn main() {
    let input = fs::read_to_string("io/1/puzzle.in");
    let mut ids: Vec<i32> = vec![];
    for ids_str in input.unwrap().split('\n') {
        let id_parse_res = ids_str.parse::<i32>();
        if let Ok(id) = id_parse_res {
            ids.push(id);
        }
    }
    // dbg!(&ids);
    let mut cnt = HashMap::new();
    for id in ids {
        cnt.entry(id).and_modify(|i| *i += 1).or_insert(1);
    }
    // dbg!(&cnt);
    let mut pq = BinaryHeap::new();
    for (i, c) in cnt {
        // pq.push((c, i)); // for q1
        pq.push(Reverse((c, i))); // for q2
    }
    let mut ans: i32 = 1;
    for _ in 0..3 {
        let t = pq.pop().unwrap();
        // ans *= t.1; // for q1
        ans *= t.0.1; // for q2
    }
    println!("{ans}");
}
