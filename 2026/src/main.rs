use std::time::Instant;

mod day1;
mod day10;
mod day11;
mod day12;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    let now = Instant::now();

    day12::part_one();
    // day12::part_two();

    let elapsed = now.elapsed();
    println!("Elapsed time: {:?}", elapsed);
}
