use std::time::Instant;

mod day1;
mod day2;
mod day3;
mod day4;

fn main() {
    let now = Instant::now();

    day4::part_one();
    day4::part_two();

    let elapsed = now.elapsed();
    println!("Elapsed time: {:?}", elapsed);
}
