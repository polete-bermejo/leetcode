use std::time::Instant;

use leetcode::*;

fn main() {
    let instant = Instant::now();
    dbg!(easy::search_insert(vec![1, 3, 5, 6], 5));
    println!("{:?}", instant.elapsed());
}
