use std::{collections::HashSet, fs, hash::RandomState, thread};

use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Ops {
    Num(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

fn execute_ops(ops: &[Ops]) -> usize {
    let mut num = 0;
    for &op in ops {
        match op {
            Ops::Num(n) => num = num * 10 + n,
            Ops::Mul(n) => num *= n,
            Ops::Div(n) => num /= n,
            Ops::Replace(n, w) => {
                num = num
                    .to_string()
                    .replace(&n.to_string(), &w.to_string())
                    .parse()
                    .unwrap()
            }
            Ops::Oct => num = format!("{num:o}").parse().unwrap(),
            Ops::Bksp => num /= 10,
        }
    }

    num
}

pub fn part_one() {
    let ops = fs::read_to_string("./src/input")
        .unwrap()
        .split(" ")
        .map(|x| {
            let op = x.strip_circumfix("[", "]").unwrap().to_string();
            if op == "oct" {
                Ops::Oct
            } else if op == "bksp" {
                Ops::Bksp
            } else if op.len() == 1 {
                Ops::Num(op.parse().unwrap())
            } else if op.len() == 2 {
                if op.starts_with('/') {
                    Ops::Div(op.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
                } else if op.starts_with('*') {
                    Ops::Mul(op.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
                } else {
                    unreachable!()
                }
            } else {
                op.split("->")
                    .collect_tuple()
                    .map(|(x, y)| Ops::Replace(x.parse().unwrap(), y.parse().unwrap()))
                    .unwrap()
            }
        })
        .collect_vec();

    // let mut hashset = HashSet::with_capacity(ops.len().pow(3));
    // let total_len = ops.len().pow(3);
    // let batch_size = total_len.div_ceil(12);
    // for i in 0..12 {
    //     let operations = ((i * batch_size)..((i + 1) * batch_size))
    //         .filter_map(|x| {
    //             if x < total_len {
    //                 Some(vec![ops[x % 9], ops[(x / 9) % 9], ops[(x / 81) % 9]])
    //             } else {
    //                 None
    //             }
    //         })
    //         .collect_vec();
    //     for op in operations {
    //         hashset.insert(execute_ops(&op));
    //     }
    // }
    // println!("{}", hashset.iter().sum::<usize>())

    println!(
        "{}",
        thread::scope(|s| {
            let mut handles = Vec::with_capacity(12);

            let total_len = ops.len().pow(3);
            let batch_size = total_len.div_ceil(12);
            for i in 0..12 {
                let operations = ((i * batch_size)..((i + 1) * batch_size))
                    .filter_map(|x| {
                        if x < total_len {
                            Some(vec![ops[x % 9], ops[(x / 9) % 9], ops[(x / 81) % 9]])
                        } else {
                            None
                        }
                    })
                    .collect_vec();
                handles.push(s.spawn(move || {
                    let mut nums = Vec::with_capacity(256);
                    for op in operations {
                        nums.push(execute_ops(&op));
                    }

                    nums
                }));
            }

            HashSet::<usize, RandomState>::from_iter(
                handles.into_iter().flat_map(|x| x.join().unwrap()),
            )
        })
        .iter()
        .sum::<usize>()
    );
}

fn execute_ops2(ops: &[Ops]) -> usize {
    let mut num = 0;
    for &op in ops {
        let new_num = match op {
            Ops::Num(n) => num * 10 + n,
            Ops::Mul(n) => num * n,
            Ops::Div(n) => num / n,
            Ops::Replace(n, w) => num
                .to_string()
                .replace(&n.to_string(), &w.to_string())
                .parse()
                .unwrap(),
            Ops::Oct => format!("{num:o}").parse().unwrap(),
            Ops::Bksp => num / 10,
        };
        if new_num < 10000 {
            num = new_num;
        }
    }

    num
}

pub fn part_two() {
    let ops = fs::read_to_string("./src/input")
        .unwrap()
        .split(" ")
        .map(|x| {
            let op = x.strip_circumfix("[", "]").unwrap().to_string();
            if op == "oct" {
                Ops::Oct
            } else if op == "bksp" {
                Ops::Bksp
            } else if op.len() == 1 {
                Ops::Num(op.parse().unwrap())
            } else if op.len() == 2 {
                if op.starts_with('/') {
                    Ops::Div(op.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
                } else if op.starts_with('*') {
                    Ops::Mul(op.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
                } else {
                    unreachable!()
                }
            } else {
                op.split("->")
                    .collect_tuple()
                    .map(|(x, y)| Ops::Replace(x.parse().unwrap(), y.parse().unwrap()))
                    .unwrap()
            }
        })
        .collect_vec();

    // let mut hashset = HashSet::with_capacity(1024);
    // let mut ops_count = 1;
    // loop {
    //     let total_len = ops.len().pow(ops_count);
    //     let batch_size = total_len.div_ceil(12);
    //     for i in 0..12 {
    //         let operations = ((i * batch_size)..((i + 1) * batch_size))
    //             .filter_map(|x| {
    //                 if x < total_len {
    //                     Some(
    //                         (0..ops_count)
    //                             .map(|p| ops[(x / 9usize.pow(p)) % 9])
    //                             .collect_vec(),
    //                     )
    //                 } else {
    //                     None
    //                 }
    //             })
    //             .collect_vec();
    //         for op in operations {
    //             hashset.insert(execute_ops2(&op));
    //         }
    //     }

    //     println!("{}", hashset.iter().sum::<usize>());
    //     ops_count += 1;
    // }
    let mut hashset = HashSet::new();
    let mut ops_count = 1;
    loop {
        let mut handles = Vec::with_capacity(2);
        let total_len = ops.len().pow(ops_count);
        let batch_size = total_len.div_ceil(2);
        for i in 0..2 {
            let operations = ((i * batch_size)..((i + 1) * batch_size))
                .filter_map(|x| {
                    if x < total_len {
                        Some(
                            (0..ops_count)
                                .map(|p| ops[(x / ops.len().pow(p)) % ops.len()])
                                .collect_vec(),
                        )
                    } else {
                        None
                    }
                })
                .collect_vec();
            handles.push(thread::spawn(move || {
                let mut nums = Vec::with_capacity(256);
                for op in operations {
                    nums.push(execute_ops2(&op));
                }

                nums
            }));
        }

        hashset.extend(handles.into_iter().flat_map(|x| x.join().unwrap()));
        println!("{}", hashset.iter().sum::<usize>());
        ops_count += 1;
    }
}
