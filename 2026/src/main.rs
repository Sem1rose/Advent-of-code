use std::time::Instant;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

fn main() {
    let now = Instant::now();

    // day5::part_one();
    day5::part_two();

    let elapsed = now.elapsed();
    println!("Elapsed time: {:?}", elapsed);
}
