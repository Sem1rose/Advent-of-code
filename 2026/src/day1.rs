use std::fs;

// sort input | uniq -c | sort -r
pub fn part_one() {
    let mut input = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    input.sort();
    let mut chunks = input
        .chunk_by(|a, b| a == b)
        .map(|x| (x[0], x.len()))
        .collect::<Vec<_>>();
    chunks.sort_by_key(|x| x.1);
    chunks.reverse();
    println!(
        "{:?}",
        chunks.iter().take(3).map(|x| x.0).product::<usize>()
    );
}

// sort input | uniq -c | sort
pub fn part_two() {
    let mut input = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    input.sort();
    let mut chunks = input
        .chunk_by(|a, b| a == b)
        .map(|x| (x[0], x.len()))
        .collect::<Vec<_>>();
    chunks.sort_by_key(|x| x.1);
    println!(
        "{:?}",
        chunks.iter().take(3).map(|x| x.0).product::<usize>()
    );
}
// thus concluding that bash is far superior to rust 👌👌
