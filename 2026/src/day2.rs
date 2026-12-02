use std::fs;

fn sub_with_wrap(a: usize, b: usize) -> usize {
    if a <= b { a + 6 - b } else { a - b }
}

const char_value: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
pub fn part_one() {
    let mut pos = 0;
    for waypoint in fs::read_to_string("./src/input").unwrap().chars() {
        let value = char_value.iter().position(|x| *x == waypoint).unwrap();
        pos += sub_with_wrap(value, pos % 6);
    }
    println!("{pos}");
}

fn sub_with_wrap2(a: usize, b: usize) -> usize {
    if a < b { a + 6 - b } else { a - b }
}
pub fn part_two() {
    let mut pos = 0;
    let chars = fs::read_to_string("./src/input")
        .unwrap()
        .chars()
        .map(|x| char_value.iter().position(|y| *y == x).unwrap())
        .collect::<Vec<_>>();
    let chars_counts = (0..6)
        .map(|x| chars.iter().filter(|y| **y == x).count())
        .collect::<Vec<_>>();
    let mut used_chars_counts = [0, 0, 0, 0, 0, 0];
    while used_chars_counts.iter().sum::<usize>() < chars.len() {
        let mut value = 0;
        for i in 0..6 {
            let val = sub_with_wrap2(pos % 6, i);
            if chars_counts[val] > used_chars_counts[val] {
                used_chars_counts[val] += 1;
                value = val;
                break;
            }
        }
        pos += sub_with_wrap(value, pos % 6);
    }
    println!("{pos}");
}
