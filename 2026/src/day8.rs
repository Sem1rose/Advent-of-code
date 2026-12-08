use std::fs;

use itertools::Itertools;

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut pass_password_word = input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let pass_password_start = input
        .lines()
        .nth(1)
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let pass_password_len = input
        .lines()
        .last()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut n = 0;
    while pass_password_word.len() < pass_password_start + pass_password_len {
        pass_password_word.push_str(&pass_password_word[n..=(2 * n)].chars().rev().join(""));
        n += 1;
    }

    println!(
        "{}",
        &pass_password_word[pass_password_start..(pass_password_start + pass_password_len)]
    )
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut pass_password_word = input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let pass_password_start = input
        .lines()
        .nth(1)
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1
        + 100000000000000;
    let pass_password_len = input
        .lines()
        .last()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut n = 0;
    while pass_password_word.len() < pass_password_start + pass_password_len {
        pass_password_word.push_str(&pass_password_word[n..=(2 * n)].chars().rev().join(""));
        n += 1;
        println!(
            "{n} {}",
            pass_password_word.len() as f64 / (pass_password_start + pass_password_len) as f64
        )
    }

    println!(
        "{}",
        &pass_password_word[pass_password_start..(pass_password_start + pass_password_len)]
    )
}
