use std::time::Instant;
mod easy;
mod hard;
mod medium;

fn main() {
    let instant = Instant::now();
    dbg!(easy::is_palindrome(14541));
    println!("{:?}", instant.elapsed());
}
