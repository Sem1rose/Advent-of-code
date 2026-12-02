use std::time::Instant;

mod day1;
mod day2;

fn main() {
    let now = Instant::now();

    day1::part_one();
    day1::part_two();

    let elapsed = now.elapsed();
    println!("Elapsed time: {:?}", elapsed);
}
