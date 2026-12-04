use std::fs;

use itertools::Itertools;

fn match_block(block: &[Option<usize>], code: &[Option<usize>]) -> bool {
    let block_len = block.len();
    let mut new_block = block.to_vec();
    for (j, inst) in new_block.iter_mut().enumerate() {
        for i in 0..(code.len().div_ceil(block_len)) {
            let code_idx = j + i * block_len;
            if code_idx >= code.len() {
                continue;
            }
            if code[code_idx].is_none() {
                continue;
            }
            if inst.is_none() && code[code_idx].is_some() {
                *inst = code[code_idx];
                continue;
            }
            if *inst != code[code_idx] {
                return false;
            }
        }
    }

    true
}

const char_value: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();
    let mut total_instructions = 0;
    for line in input.lines() {
        if line.chars().filter(|&x| x == '?').count() >= line.chars().count() - 1 {
            total_instructions += 1;
            continue;
        }

        let barcode = line
            .chars()
            .map(|x| {
                if x == '?' {
                    None
                } else {
                    Some(char_value.iter().position(|y| *y == x).unwrap())
                }
            })
            .collect_vec();
        for i in 1..=barcode.len() {
            let unit = barcode[..i].iter().copied().collect_vec();
            if match_block(&unit, &barcode) {
                total_instructions += i;
                break;
            }
        }
    }

    println!("{total_instructions}")
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap().lines().join("");
    let barcode = input
        .chars()
        .map(|x| {
            if x == '?' {
                None
            } else {
                Some(char_value.iter().position(|y| *y == x).unwrap())
            }
        })
        .collect_vec();
    for i in 1..=barcode.len() {
        let unit = barcode[..i].iter().copied().collect_vec();
        if match_block(&unit, &barcode) {
            return println!("{i}");
        }
    }
}
