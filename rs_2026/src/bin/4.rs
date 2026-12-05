use std::fs;

/*
2 ptr
keep moving the right pointer forward
until eq to first char
check sub str match:
- skip "??"
- replace ? in "? char" or "char ?"
*/
fn min_inst(barcode: &[char]) -> usize {
    if barcode.len() == 1 {
        return 1;
    }
    for st in 1..barcode.len() {
        let mut l = 0;
        let mut r = st;
        let mut checking_barcode = barcode.to_vec();
        let ok = loop {
            if r >= barcode.len() {
                break true;
            }
            if checking_barcode[l] == checking_barcode[r] {
                l += 1;
                r += 1;
                continue;
            } else if checking_barcode[l] == '?' {
                checking_barcode[l] = checking_barcode[r];
            } else if checking_barcode[r] == '?' {
                checking_barcode[r] = checking_barcode[l];
            } else {
                break false;
            }
        };
        if ok {
            return st;
        }
    }
    barcode.len()
}

fn main() {
    let input = fs::read_to_string("io/4/p.in").unwrap();
    let barcodes = input.split_whitespace().collect::<Vec<_>>();

    let q1 = barcodes
        .iter()
        .fold(0, |acc, b| acc + min_inst(&b.chars().collect::<Vec<_>>()));
    println!("Question1: {}", q1);
    let q2 = min_inst(&barcodes.join("").chars().collect::<Vec<_>>());
    println!("Question2: {}", q2);
}
