use std::{collections::HashMap, fs};

use itertools::Itertools;

#[derive(Debug)]
enum Locations {
    Exact(isize, isize),
    Offset(String, isize, isize),
    Between(String, String),
}

fn get_dependencies(l: &Locations) -> Vec<String> {
    match l {
        Locations::Exact(_, _) => vec![],
        Locations::Offset(from, _, _) => vec![from.clone()],
        Locations::Between(a, b) => vec![a.clone(), b.clone()],
    }
}

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();
    let mut location_instructions = HashMap::new();
    location_instructions.extend(input.lines().map(|x| {
        let values = x.split(" ").collect_vec();
        if values[2] == "at" {
            let position: [&str; 2] = values[3].split(",").collect_array().unwrap();
            (
                values[0].to_string(),
                Locations::Exact(position[0].parse().unwrap(), position[1].parse().unwrap()),
            )
        } else if values[2] == "between" {
            (
                values[0].to_string(),
                Locations::Between(values[3].to_string(), values[5].to_string()),
            )
        } else {
            let offset: [&str; 2] = values[2].split(",").collect_array().unwrap();
            (
                values[0].to_string(),
                Locations::Offset(
                    values[4].to_string(),
                    offset[0].parse().unwrap(),
                    offset[1].parse().unwrap(),
                ),
            )
        }
    }));

    let mut locations = HashMap::new();
    locations.extend(location_instructions.iter().map(|(k, v)| {
        (
            k.clone(),
            if let Locations::Exact(x, y) = v {
                Some((*x, *y))
            } else {
                None
            },
        )
    }));

    let can_be_calculated =
        |l: &Locations, locations: &HashMap<String, Option<(isize, isize)>>| -> bool {
            get_dependencies(l).iter().all(|x| locations[x].is_some())
        };

    let mut dependencies = vec!["SHOVEL".to_string()];
    loop {
        let dependency = dependencies.pop().unwrap();
        if locations[&dependency].is_none() {
            let instruction = &location_instructions[&dependency];
            if can_be_calculated(instruction, &locations) {
                match instruction {
                    Locations::Exact(_, _) => unreachable!(),
                    Locations::Offset(from, x, y) => {
                        let from = locations[from].unwrap();
                        locations.insert(dependency, Some((from.0 + x, from.1 + y)));
                    }
                    Locations::Between(a, b) => {
                        let a = locations[a].unwrap();
                        let b = locations[b].unwrap();
                        locations.insert(dependency, Some(((a.0 + b.0) / 2, (a.1 + b.1) / 2)));
                    }
                }
            } else {
                dependencies.push(dependency.clone());
                dependencies.extend(get_dependencies(instruction));
            }
        }
        if dependencies.is_empty() {
            break;
        }
    }

    println!(
        "{},{}",
        locations["SHOVEL"].unwrap().0,
        locations["SHOVEL"].unwrap().1
    )
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();
    let mut location_instructions = HashMap::new();
    for line in input.lines() {
        let values = line.split(" ").collect_vec();
        if values[2] == "at" {
            let position: [&str; 2] = values[3].split(",").collect_array().unwrap();
            location_instructions
                .entry(values[0].to_string())
                .and_modify(|x: &mut Vec<Locations>| {
                    x.push(Locations::Exact(
                        position[0].parse().unwrap(),
                        position[1].parse().unwrap(),
                    ))
                })
                .or_insert(vec![Locations::Exact(
                    position[0].parse().unwrap(),
                    position[1].parse().unwrap(),
                )]);
        } else if values[2] == "between" {
            location_instructions
                .entry(values[0].to_string())
                .and_modify(|x: &mut Vec<Locations>| {
                    x.push(Locations::Between(
                        values[3].to_string(),
                        values[5].to_string(),
                    ))
                })
                .or_insert(vec![Locations::Between(
                    values[3].to_string(),
                    values[5].to_string(),
                )]);
        } else {
            let offset: [&str; 2] = values[2].split(",").collect_array().unwrap();
            location_instructions
                .entry(values[0].to_string())
                .and_modify(|x: &mut Vec<Locations>| {
                    x.push(Locations::Offset(
                        values[4].to_string(),
                        offset[0].parse().unwrap(),
                        offset[1].parse().unwrap(),
                    ))
                })
                .or_insert(vec![Locations::Offset(
                    values[4].to_string(),
                    offset[0].parse().unwrap(),
                    offset[1].parse().unwrap(),
                )]);
        }
    }

    let mut locations = HashMap::new();
    locations.extend(location_instructions.iter().filter_map(|(k, v)| {
        v.iter()
            .find_map(|l| {
                if let Locations::Exact(x, y) = l {
                    Some((*x, *y))
                } else {
                    None
                }
            })
            .map(|x| (k.clone(), x))
    }));
    // locations.insert("X".into(), (1, 0));
    // location_instructions.retain(|k, _| !locations.contains_key(k));

    let can_be_calculated = |l: &Locations, locations: &HashMap<String, (isize, isize)>| -> bool {
        get_dependencies(l)
            .iter()
            .all(|x| locations.contains_key(x))
    };
    let goal = "ASS";
    loop {
        let mut exit = false;
        println!("=");
        for (k, v) in location_instructions.iter() {
            // if k == "PG" {
            //     println!(
            //         "AA {k} {:?}",
            //         v.iter()
            //             .map(|x| (
            //                 x,
            //                 get_dependencies(x)
            //                     .iter()
            //                     .map(|y| if locations.contains_key(y) {
            //                         Some(locations[y])
            //                     } else {
            //                         None
            //                     })
            //                     .collect_vec()
            //             ))
            //             .collect_vec()
            //     );
            // }
            if locations.contains_key(k) && v.iter().any(|l| !can_be_calculated(l, &locations)) {
                print!(
                    "{k} {:?}",
                    v.iter()
                        .map(|x| (
                            x,
                            get_dependencies(x)
                                .iter()
                                .map(|y| if locations.contains_key(y) {
                                    Some(locations[y])
                                } else {
                                    None
                                })
                                .collect_vec()
                        ))
                        .collect_vec()
                );
                for l in v
                    .iter()
                    .filter(|l| !can_be_calculated(l, &locations))
                    .collect_vec()
                {
                    match l {
                        Locations::Offset(from, x, y) => {
                            if from == goal {
                                exit = true
                            }
                            locations
                                .insert(from.clone(), (locations[k].0 - x, locations[k].1 - y));
                            print!(" {from}");
                        }
                        Locations::Between(a, b)
                            if locations.contains_key(a) || locations.contains_key(b) =>
                        {
                            if a == goal || b == goal {
                                exit = true
                            }
                            let l1 = if locations.contains_key(a) {
                                locations[a]
                            } else {
                                locations[b]
                            };
                            locations.insert(
                                if locations.contains_key(a) { b } else { a }.clone(),
                                (locations[k].0 * 2 - l1.0, locations[k].1 * 2 - l1.1),
                            );
                            print!(" {}", if locations.contains_key(a) { b } else { a });
                        }
                        Locations::Exact(_, _) => unreachable!(),
                        _ => (),
                    }
                }
                println!();
            } else if !locations.contains_key(k) {
                print!(
                    "{k}? {:?}",
                    v.iter()
                        .map(|x| (
                            x,
                            get_dependencies(x)
                                .iter()
                                .map(|y| if locations.contains_key(y) {
                                    Some(locations[y])
                                } else {
                                    None
                                })
                                .collect_vec()
                        ))
                        .collect_vec()
                );
                if let Some(l) = v.iter().find(|l| can_be_calculated(l, &locations)) {
                    print!(" V");
                    if k == goal {
                        exit = true
                    }
                    match l {
                        Locations::Exact(_, _) => unreachable!(),
                        Locations::Offset(from, x, y) => {
                            let from = locations[from];
                            locations.insert(k.clone(), (from.0 + x, from.1 + y));
                        }
                        Locations::Between(a, b) => {
                            let a = locations[a];
                            let b = locations[b];
                            locations.insert(k.clone(), ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
                        }
                    }
                }
                println!();
            }
        }
        if exit {
            break;
        }
    }

    println!("{},{}", locations[goal].0, locations[goal].1)
}
