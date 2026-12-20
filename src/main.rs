use std::time::Instant;

use leetcode::*;

fn main() {
    let instant = Instant::now();
    dbg!(easy::is_palindrome(14541));
    println!("{:?}", instant.elapsed());
}
