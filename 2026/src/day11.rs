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

fn test(mut acc: isize, instructions: &[(Instruction, Option<Condition>)]) -> Option<isize> {
    for (instruction, condition) in instructions {
        if let Some(condition) = condition
            && !match condition {
                Condition::LessThan(n) => acc < *n,
                Condition::GreaterThan(n) => acc > *n,
            }
        {
            continue;
        }

        acc = match instruction {
            Instruction::Add(n) => acc.checked_add(*n)?,
            Instruction::Sub(n) => n.checked_sub(acc)?,
        };
    }

    Some(acc)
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

    println!("{}", test(2026, &instructions).unwrap())
}

// static THREADS_COUNT: RwLock<usize> = RwLock::new(0);
// const MAX_THREADS: usize = 8;
// fn recurse(
//     _i: usize,
//     in_a_thread: bool,
//     acc: isize,
//     instructions: &[(Instruction, Option<Condition>)],
// ) -> usize {
//     if _i >= instructions.len() {
//         return 1;
//     }
//     let mut count = 0;
//     let (instruction, condition) = instructions[_i];
//     // println!("{_i:<02}: {acc} {instruction:?} {condition:?}");
//     match instruction {
//         Instruction::Add(n) => {
//             let last_acc = acc - n;
//             // print!("\tlast={last_acc} ");
//             if condition.is_none()
//                 || match condition.unwrap() {
//                     Condition::LessThan(n) => last_acc < n,
//                     Condition::GreaterThan(n) => last_acc > n,
//                 }
//             {
//                 // println!(
//                 //     "\tcondition ok\t{}",
//                 //     condition.is_some()
//                 //         && match condition.unwrap() {
//                 //             Condition::LessThan(n) => acc >= n,
//                 //             Condition::GreaterThan(n) => acc <= n,
//                 //         }
//                 // );
//                 let try_2 = condition.is_some()
//                     && match condition.unwrap() {
//                         Condition::LessThan(n) => acc >= n,
//                         Condition::GreaterThan(n) => acc <= n,
//                     };
//                 if try_2 && *THREADS_COUNT.read().unwrap() < MAX_THREADS {
//                     // if *threads_count.read().unwrap() < 4 {
//                     if !in_a_thread {
//                         *(THREADS_COUNT.write().unwrap()) += 1;
//                     }
//                     println!("{}", THREADS_COUNT.read().unwrap());
//                     // }
//                     let result = thread::scope(|s| {
//                         let mut handles =
//                             vec![s.spawn(|| recurse(_i + 1, true, last_acc, instructions))];
//                         if condition.is_some()
//                             && match condition.unwrap() {
//                                 Condition::LessThan(n) => acc >= n,
//                                 Condition::GreaterThan(n) => acc <= n,
//                             }
//                         {
//                             handles.push(s.spawn(|| recurse(_i + 1, true, acc, instructions)));
//                         }

//                         handles.into_iter().map(|x| x.join().unwrap()).sum()
//                     });
//                     *(THREADS_COUNT.write().unwrap()) -= 1;
//                     return result;
//                 }
//                 // if _i <= 8 && _i >= 7 {
//                 // }
//                 count += recurse(_i + 1, false, last_acc, instructions);
//                 if try_2 {
//                     count += recurse(_i + 1, false, acc, instructions);
//                 }
//             } else {
//                 // print!("\tcondition err");
//                 if match condition.unwrap() {
//                     Condition::LessThan(n) => acc >= n,
//                     Condition::GreaterThan(n) => acc <= n,
//                 } {
//                     // println!("\ttrying with acc");
//                     count += recurse(_i + 1, false, acc, instructions);
//                 } else {
//                     // println!();
//                 }
//             }
//         }
//         Instruction::Sub(n) => {
//             let last_acc = n - acc;
//             // print!("\tlast={last_acc} ");
//             if condition.is_none()
//                 || match condition.unwrap() {
//                     Condition::LessThan(n) => last_acc < n,
//                     Condition::GreaterThan(n) => last_acc > n,
//                 }
//             {
//                 // println!(
//                 //     "\tcondition ok\t{}",
//                 //     condition.is_some()
//                 //         && match condition.unwrap() {
//                 //             Condition::LessThan(n) => acc >= n,
//                 //             Condition::GreaterThan(n) => acc <= n,
//                 //         }
//                 // );
//                 let try_2 = condition.is_some()
//                     && match condition.unwrap() {
//                         Condition::LessThan(n) => acc >= n,
//                         Condition::GreaterThan(n) => acc <= n,
//                     };
//                 // if !in_a_thread {
//                 if try_2 && *THREADS_COUNT.read().unwrap() < MAX_THREADS {
//                     *(THREADS_COUNT.write().unwrap()) += 1;
//                     println!("{}", THREADS_COUNT.read().unwrap());
//                     // }
//                     let result = thread::scope(|s| {
//                         let mut handles =
//                             vec![s.spawn(|| recurse(_i + 1, true, last_acc, instructions))];
//                         if condition.is_some()
//                             && match condition.unwrap() {
//                                 Condition::LessThan(n) => acc >= n,
//                                 Condition::GreaterThan(n) => acc <= n,
//                             }
//                         {
//                             handles.push(s.spawn(|| recurse(_i + 1, true, acc, instructions)));
//                         }

//                         handles.into_iter().map(|x| x.join().unwrap()).sum()
//                     });
//                     *(THREADS_COUNT.write().unwrap()) -= 1;
//                     return result;
//                 }
//                 // if _i <= 8 && _i >= 7 {
//                 // }
//                 count += recurse(_i + 1, false, last_acc, instructions);
//                 if try_2 {
//                     count += recurse(_i + 1, false, acc, instructions);
//                 }
//             } else {
//                 // println!("\tcondition err");
//                 if match condition.unwrap() {
//                     Condition::LessThan(n) => acc >= n,
//                     Condition::GreaterThan(n) => acc <= n,
//                 } {
//                     // println!("\ttrying with acc");
//                     count += recurse(_i + 1, false, acc, instructions);
//                 } else {
//                     // println!();
//                 }
//             }
//         }
//     }
//     // if count > *max_count.read().unwrap() {
//     //     *(max_count.write().unwrap()) = count;
//     //     println!("{count}");
//     // }
//     count
// }

// fn recurse(
//     _i: usize,
//     acc: isize,
//     max_count: &mut usize,
//     history: &mut HashMap<(usize, isize), usize>,
//     instructions: &[(Instruction, Option<Condition>)],
// ) -> usize {
//     if _i >= instructions.len() {
//         return 1;
//     }
//     let mut count: usize = 0;
//     let (instruction, condition) = instructions[_i];
//     // println!("{_i:<02}: {acc} {instruction:?} {condition:?}");
//     match instruction {
//         Instruction::Add(n) => {
//             let last_acc = acc - n;
//             // print!("\tlast={last_acc} ");
//             if condition.is_none()
//                 || match condition.unwrap() {
//                     Condition::LessThan(n) => last_acc < n,
//                     Condition::GreaterThan(n) => last_acc > n,
//                 }
//             {
//                 // println!(
//                 //     "\tcondition ok\t{}",
//                 //     condition.is_some()
//                 //         && match condition.unwrap() {
//                 //             Condition::LessThan(n) => acc >= n,
//                 //             Condition::GreaterThan(n) => acc <= n,
//                 //         }
//                 // );
//                 if history.contains_key(&(_i + 1, last_acc)) {
//                     count += history[&(_i + 1, last_acc)];
//                 } else {
//                     let result = recurse(_i + 1, last_acc, max_count, history, instructions);
//                     history.insert((_i + 1, last_acc), result);
//                     count += result;
//                 }
//                 if history.contains_key(&(_i + 1, acc)) {
//                     count += history[&(_i + 1, acc)];
//                 } else if condition.is_some()
//                     && match condition.unwrap() {
//                         Condition::LessThan(n) => acc >= n,
//                         Condition::GreaterThan(n) => acc <= n,
//                     }
//                 {
//                     let result = recurse(_i + 1, acc, max_count, history, instructions);
//                     history.insert((_i + 1, acc), result);
//                     count += result;
//                 }
//             } else {
//                 // print!("\tcondition err");
//                 if history.contains_key(&(_i + 1, acc)) {
//                     count += history[&(_i + 1, acc)];
//                 } else if match condition.unwrap() {
//                     Condition::LessThan(n) => acc >= n,
//                     Condition::GreaterThan(n) => acc <= n,
//                 } {
//                     let result = recurse(_i + 1, acc, max_count, history, instructions);
//                     history.insert((_i + 1, acc), result);
//                     count += result;
//                 }
//             }
//         }
//         Instruction::Sub(n) => {
//             let last_acc = n - acc;
//             // print!("\tlast={last_acc} ");
//             if condition.is_none()
//                 || match condition.unwrap() {
//                     Condition::LessThan(n) => last_acc < n,
//                     Condition::GreaterThan(n) => last_acc > n,
//                 }
//             {
//                 // println!(
//                 //     "\tcondition ok\t{}",
//                 //     condition.is_some()
//                 //         && match condition.unwrap() {
//                 //             Condition::LessThan(n) => acc >= n,
//                 //             Condition::GreaterThan(n) => acc <= n,
//                 //         }
//                 // );
//                 if history.contains_key(&(_i + 1, last_acc)) {
//                     count += history[&(_i + 1, last_acc)];
//                 } else {
//                     let result = recurse(_i + 1, last_acc, max_count, history, instructions);
//                     history.insert((_i + 1, last_acc), result);
//                     count += result;
//                 }
//                 if history.contains_key(&(_i + 1, acc)) {
//                     count += history[&(_i + 1, acc)];
//                 } else if condition.is_some()
//                     && match condition.unwrap() {
//                         Condition::LessThan(n) => acc >= n,
//                         Condition::GreaterThan(n) => acc <= n,
//                     }
//                 {
//                     let result = recurse(_i + 1, acc, max_count, history, instructions);
//                     history.insert((_i + 1, acc), result);
//                     count += result;
//                 }
//             } else {
//                 // println!("\tcondition err");
//                 if history.contains_key(&(_i + 1, acc)) {
//                     count += history[&(_i + 1, acc)];
//                 } else if match condition.unwrap() {
//                     Condition::LessThan(n) => acc >= n,
//                     Condition::GreaterThan(n) => acc <= n,
//                 } {
//                     let result = recurse(_i + 1, acc, max_count, history, instructions);
//                     history.insert((_i + 1, acc), result);
//                     count += result;
//                 }
//             }
//         }
//     }
//     if count > *max_count {
//         *max_count = count;
//         println!("{max_count}");
//     }
//     count
// }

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
        .collect_vec();

    // let mut x = 0;
    // let mut history: HashMap<(usize, isize), usize> = HashMap::new();
    // println!("{}", recurse(0, 2026, &mut x, &mut history, &instructions));

    // let mut range = vec![isize::MIN + 1, isize::MAX];
    // let limit = instructions
    //     .iter()
    //     .map(|x| x.0)
    //     .map(|x| match x {
    //         Instruction::Add(n) | Instruction::Sub(n) => (
    //             n,
    //             isize::MIN.checked_sub(n),
    //             isize::MIN.checked_add(n),
    //             isize::MAX.checked_sub(n),
    //             isize::MAX.checked_add(n),
    //         ),
    //     })
    //     .fold([1, 0], |mut acc, x| {
    //         if x.1.is_none() && x.0 > acc[0] {
    //             acc[0] = x.0;
    //         }
    //         if x.2.is_none() && x.0.abs() > acc[0] {
    //             acc[0] = x.0.abs();
    //         }
    //         if x.3.is_none() && x.0.abs() > acc[0] {
    //             acc[1] = x.0.abs();
    //         }
    //         if x.4.is_none() && x.0 > acc[0] {
    //             acc[1] = x.0;
    //         }
    //         acc
    //     });
    let mut ranges = vec![isize::MIN + 1, isize::MAX];
    ranges.extend(instructions.iter().filter_map(|x| {
        x.1.map(|y| match y {
            Condition::LessThan(n) | Condition::GreaterThan(n) => n,
        })
    }));
    ranges.sort();
    ranges.dedup();
    //59800600213911
    let mut ranges = ranges.into_iter().array_windows().collect_vec();
    for _ in 0..18 {
        // println!("{ranges:?}");
        let mut new_ranges = vec![];
        for [a, b] in ranges {
            let mut cont = false;
            let mut a_b = [a, b];
            // println!("{a_b:?}");
            loop {
                if a_b[1].abs_diff(a_b[0]) <= 100 {
                    break;
                }
                let a_test = if let Some(v) = test(a_b[0], &instructions) {
                    v
                } else {
                    cont = true;
                    break;
                };
                let b_test = if let Some(v) = test(a_b[1], &instructions) {
                    v
                } else {
                    cont = true;
                    break;
                };
                let range: [(usize, isize); 2] = [a_test, b_test]
                    .into_iter()
                    .enumerate()
                    .sorted_by_key(|x| x.1)
                    .collect_array()
                    .unwrap();
                if 2026 < range[0].1 || 2026 > range[1].1 {
                    cont = true;
                    break;
                }
                let diff = [2026 - range[0].1, range[1].1 - 2026];
                // println!("\t{range:?} {diff:?}");
                if diff[0] > 100 || diff[1] > 100 {
                    let to_be_replaced = if diff[0] > diff[1] { 0 } else { 1 };
                    let middle = (a_b[1] - a_b[0]) / 2 + a_b[0];
                    let middle_test = if let Some(v) = test(middle, &instructions) {
                        v
                    } else {
                        break;
                    };
                    // println!(
                    // "\tnew middle test: {middle_test} diff:{}",
                    // 2026isize.abs_diff(middle_test)
                    // );
                    if 2026isize.abs_diff(middle_test) <= 100 {
                        break;
                    }

                    a_b[range[to_be_replaced].0] = middle;
                    // println!("\tnew: {a_b:?}");
                } else if diff[0] <= 100 && diff[1] <= 100 {
                    break;
                }
                if a_b[1] - a_b[0] < 1 {
                    break;
                }
            }
            if cont {
                continue;
            }

            // println!("{a_b:?} {}", a_b[1] - a_b[0] + 1);
            new_ranges.push(a_b);

            // count += a_b[1] - a_b[0];
            // for i in a_b[0]..a_b[1] {
            //     if test(i, &instructions).unwrap() == 2026 {
            //         count += 1
            //     }
            // }
            // println!(
            //     "a:{a}={:5}{:5}{:5}\tb:{b}={:5}{:5}{:5}",
            //     test(*a - 1, &instructions),
            //     test(*a, &instructions),
            //     test(*a + 1, &instructions),
            //     test(*b - 1, &instructions),
            //     test(*b, &instructions),
            //     test(*b + 1, &instructions),
            // );
        }
        ranges = new_ranges
            .into_iter()
            .flat_map(|x| {
                if x[1].abs_diff(x[0]) <= 100 {
                    [x, x]
                } else {
                    [
                        [x[0], (x[1] - x[0]) / 2 + x[0]],
                        [(x[1] - x[0]) / 2 + x[0], x[1]],
                    ]
                }
            })
            .dedup()
            .filter(|x| x[0] != x[1])
            .collect_vec();
    }
    let mut count = 0;
    println!(
        "{} {}",
        ranges.len(),
        ranges.iter().map(|x| x[1] - x[0]).sum::<isize>()
    );
    for [a, b] in ranges {
        println!("({a},{b}) {}", b - a);
        // for i in a..b {
        //     println!("{}", test(i, &instructions).unwrap());
        println!("1: {}", test(a, &instructions).unwrap());
        println!("2: {}", test(a + (b - a) / 2, &instructions).unwrap());
        println!("3: {}", test(b, &instructions).unwrap());
        // }
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        // count += b - a;
    }
    // println!("{count}")
}
