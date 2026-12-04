use std::time::Instant;

mod day1;
mod day2;
mod day3;

fn main() {
    let now = Instant::now();

    day3::part_one();
    day3::part_two();

    let elapsed = now.elapsed();
    println!("Elapsed time: {:?}", elapsed);
}
