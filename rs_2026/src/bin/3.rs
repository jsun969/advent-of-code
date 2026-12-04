use std::fs;

fn q1(grid: &[&[char]]) -> i32 {
    let mut cnt = 0;
    let rows = grid.len();
    let cols = grid[0].len();
    for i in 0..(rows - 1) {
        for j in 0..(cols - 1) {
            if grid[i][j] != '#' {
                continue;
            }
            for k in (j + 1)..cols {
                if grid[i][k] != '#' {
                    continue;
                }
                let size = k - j;
                if i + size >= rows {
                    continue;
                }
                if grid[i + size][k] == '#' && grid[i + size][j] == '#' {
                    cnt += 1;
                }
            }
        }
    }
    cnt
}

/*
Corner positions:
    top left: x1   y2
   top right: x1+a y2+b
 bottom left: x1+b y1-a
bottom right: x2+b y2-a
*/
fn q2(grid: &[&[char]]) -> i32 {
    let mut cnt = 0;
    let rows = grid.len();
    let cols = grid[0].len();
    for x1 in 0..(rows - 1) {
        for y1 in 0..(cols - 1) {
            if grid[x1][y1] != '#' {
                continue;
            }
            for x2 in x1..rows {
                for y2 in (y1 + 1)..cols {
                    if grid[x2][y2] != '#' {
                        continue;
                    }
                    // delta
                    let a = x2 - x1;
                    let b = y2 - y1;
                    // bottom corner positions
                    let x3 = x1 + b;
                    let Some(y3) = y1.checked_sub(a) else {
                        continue;
                    };
                    let x4 = x2 + b;
                    let Some(y4) = y2.checked_sub(a) else {
                        continue;
                    };
                    // check
                    if x3 >= rows || x4 >= rows || grid[x3][y3] != '#' || grid[x4][y4] != '#' {
                        continue;
                    }
                    cnt += 1;
                }
            }
        }
    }
    cnt
}

fn main() {
    let input = fs::read_to_string("io/3/p.in")
        .unwrap()
        .split_whitespace()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let grid = &input.iter().map(|s| s.as_slice()).collect::<Vec<&[char]>>();
    println!("Question 1: {}", q1(grid));
    println!("Question 2: {}", q2(grid));
}
