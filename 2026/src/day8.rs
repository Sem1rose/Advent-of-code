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

    let pass_password_word = input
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

    // // brute force is impossible, would piss sam altman off by the sheer amount of memory required
    // let needed_length = pass_password_start + 1 + pass_password_len + pass_password_word.len();
    // let num_iterations = (0.5 * (((8 * needed_length + 1) as f64).sqrt() - 3.)).ceil() as usize;
    // for n in 0..num_iterations {
    //     pass_password_word.push_str(&pass_password_word[n..=(2 * n)].chars().rev().join(""));
    //     println!("{n}\t{}", (n + 1) as f64 / num_iterations as f64 * 100.)
    // }

    // println!(
    //     "{}",
    //     &pass_password_word[pass_password_start..(pass_password_start + pass_password_len)]
    // )

    // actually brilliant i'm proud of myself
    let pass_password_word_len = pass_password_word.len();
    let iteration_num_from_needed_length = |needed_len: usize| -> usize {
        (0.5 * (((8 * needed_len + 1) as f64).sqrt() - 1.)).ceil() as usize // hehe magic function go
    };
    let length_from_iteration_num = |iteration_num: usize| -> usize {
        pass_password_word_len + (iteration_num * iteration_num + iteration_num) / 2
    };
    let mut pass_password_word_char_indices = vec![0; pass_password_len];
    for i in 0..pass_password_len {
        let mut index = pass_password_start + i;
        while index >= pass_password_word_len {
            let iteration = iteration_num_from_needed_length(index - pass_password_word_len + 1);
            let length = length_from_iteration_num(iteration);
            index = length - index - 1 + iteration - 1;
        }
        pass_password_word_char_indices[i] = index;
    }
    println!(
        "{}",
        pass_password_word_char_indices
            .into_iter()
            .map(|x| pass_password_word.chars().nth(x).unwrap())
            .join("")
    )
}
