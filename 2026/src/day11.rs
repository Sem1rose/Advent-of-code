use std::fs;

use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Add(isize),
    Sub(isize),
}
#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();
    let instructions = input
        .lines()
        .map(|line| {
            let parts = line
                .split("acc = ")
                .last()
                .unwrap()
                .split(" ")
                .collect_vec();
            let mut instruction = (
                if parts[1] == "+" {
                    Instruction::Add(parts[2].parse().unwrap())
                } else {
                    Instruction::Sub(parts[0].parse().unwrap())
                },
                None,
            );
            if parts.len() > 3 {
                instruction.1 = if parts[5] == "<" {
                    Some(Condition::LessThan(parts[6].parse().unwrap()))
                } else {
                    Some(Condition::GreaterThan(parts[6].parse().unwrap()))
                };
            }

            instruction
        })
        .collect_vec();

    let mut acc = 2026;
    for (instruction, condition) in instructions {
        if let Some(condition) = condition
            && !match condition {
                Condition::LessThan(n) => acc < n,
                Condition::GreaterThan(n) => acc > n,
            }
        {
            continue;
        }

        acc = match instruction {
            Instruction::Add(n) => acc + n,
            Instruction::Sub(n) => n - acc,
        };
    }

    println!("{acc}")
}

fn recurse(
    _i: usize,
    max_count: &mut usize,
    acc: isize,
    instructions: &[(Instruction, Option<Condition>)],
) -> usize {
    if _i >= instructions.len() {
        return 1;
    }
    let mut count = 0;
    let (instruction, condition) = instructions[_i];
    // println!("{_i:<02}: {acc} {instruction:?} {condition:?}");
    match instruction {
        Instruction::Add(n) => {
            let last_acc = acc - n;
            // print!("\tlast={last_acc} ");
            if condition.is_none()
                || match condition.unwrap() {
                    Condition::LessThan(n) => last_acc < n,
                    Condition::GreaterThan(n) => last_acc > n,
                }
            {
                // println!(
                //     "\tcondition ok\t{}",
                //     condition.is_some()
                //         && match condition.unwrap() {
                //             Condition::LessThan(n) => acc >= n,
                //             Condition::GreaterThan(n) => acc <= n,
                //         }
                // );
                count += recurse(_i + 1, max_count, last_acc, instructions);
                if condition.is_some()
                    && match condition.unwrap() {
                        Condition::LessThan(n) => acc >= n,
                        Condition::GreaterThan(n) => acc <= n,
                    }
                {
                    count += recurse(_i + 1, max_count, acc, instructions);
                }
            } else {
                // print!("\tcondition err");
                if match condition.unwrap() {
                    Condition::LessThan(n) => acc >= n,
                    Condition::GreaterThan(n) => acc <= n,
                } {
                    // println!("\ttrying with acc");
                    count += recurse(_i + 1, max_count, acc, instructions);
                } else {
                    // println!();
                }
            }
        }
        Instruction::Sub(n) => {
            let last_acc = n - acc;
            // print!("\tlast={last_acc} ");
            if condition.is_none()
                || match condition.unwrap() {
                    Condition::LessThan(n) => last_acc < n,
                    Condition::GreaterThan(n) => last_acc > n,
                }
            {
                // println!(
                //     "\tcondition ok\t{}",
                //     condition.is_some()
                //         && match condition.unwrap() {
                //             Condition::LessThan(n) => acc >= n,
                //             Condition::GreaterThan(n) => acc <= n,
                //         }
                // );
                count += recurse(_i + 1, max_count, last_acc, instructions);
                if condition.is_some()
                    && match condition.unwrap() {
                        Condition::LessThan(n) => acc >= n,
                        Condition::GreaterThan(n) => acc <= n,
                    }
                {
                    count += recurse(_i + 1, max_count, acc, instructions);
                }
            } else {
                // println!("\tcondition err");
                if match condition.unwrap() {
                    Condition::LessThan(n) => acc >= n,
                    Condition::GreaterThan(n) => acc <= n,
                } {
                    // println!("\ttrying with acc");
                    count += recurse(_i + 1, max_count, acc, instructions);
                } else {
                    // println!();
                }
            }
        }
    }
    if count > *max_count {
        *max_count = count;
        println!("{max_count}");
    }
    count
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();
    let instructions = input
        .lines()
        .map(|line| {
            let parts = line
                .split("acc = ")
                .last()
                .unwrap()
                .split(" ")
                .collect_vec();
            let mut instruction = (
                if parts[1] == "+" {
                    Instruction::Add(parts[2].parse().unwrap())
                } else {
                    Instruction::Sub(parts[0].parse().unwrap())
                },
                None,
            );
            if parts.len() > 3 {
                instruction.1 = if parts[5] == "<" {
                    Some(Condition::LessThan(parts[6].parse().unwrap()))
                } else {
                    Some(Condition::GreaterThan(parts[6].parse().unwrap()))
                };
            }

            instruction
        })
        .rev()
        .collect_vec();

    let mut final_result = 2026;
    let mut x = 0;
    println!("{}", recurse(0, &mut x, final_result, &instructions));

    // for i in 0.. {
    //  let mut acc = 2026;
    //  for (instruction, condition) in instructions {
    //      if let Some(condition) = condition
    //          && !match condition {
    //              Condition::LessThan(n) => acc < n,
    //              Condition::GreaterThan(n) => acc > n,
    //          }
    //      {
    //          continue;
    //      }

    //      acc = match instruction {
    //          Instruction::Add(n) => acc + n,
    //          Instruction::Sub(n) => n - acc,
    //      };
    //  }
    // }

    // println!("{acc}")
}
