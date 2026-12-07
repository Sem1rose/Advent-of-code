use std::{
    collections::{HashMap, HashSet},
    fs,
    process::exit,
};

use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Instruction {
    Exact(isize, isize),
    Offset(String, (isize, isize)),
    Between(String, String),
}
impl Default for Instruction {
    fn default() -> Self {
        Instruction::Exact(0, 0)
    }
}

fn get_dependencies(l: &Instruction) -> Vec<String> {
    match l {
        Instruction::Exact(_, _) => vec![],
        Instruction::Offset(from, _) => vec![from.clone()],
        Instruction::Between(a, b) => vec![a.clone(), b.clone()],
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
                Instruction::Exact(position[0].parse().unwrap(), position[1].parse().unwrap()),
            )
        } else if values[2] == "between" {
            (
                values[0].to_string(),
                Instruction::Between(values[3].to_string(), values[5].to_string()),
            )
        } else {
            let offset: [&str; 2] = values[2].split(",").collect_array().unwrap();
            (
                values[0].to_string(),
                Instruction::Offset(
                    values[4].to_string(),
                    (offset[0].parse().unwrap(), offset[1].parse().unwrap()),
                ),
            )
        }
    }));

    let mut locations = HashMap::new();
    locations.extend(location_instructions.iter().map(|(k, v)| {
        (
            k.clone(),
            if let Instruction::Exact(x, y) = v {
                Some((*x, *y))
            } else {
                None
            },
        )
    }));

    let can_be_calculated =
        |l: &Instruction, locations: &HashMap<String, Option<(isize, isize)>>| -> bool {
            get_dependencies(l).iter().all(|x| locations[x].is_some())
        };

    let mut dependencies = vec!["SHOVEL".to_string()];
    loop {
        let dependency = dependencies.pop().unwrap();
        if locations[&dependency].is_none() {
            let instruction = &location_instructions[&dependency];
            if can_be_calculated(instruction, &locations) {
                match instruction {
                    Instruction::Exact(_, _) => unreachable!(),
                    Instruction::Offset(from, (x, y)) => {
                        let from = locations[from].unwrap();
                        locations.insert(dependency, Some((from.0 + x, from.1 + y)));
                    }
                    Instruction::Between(a, b) => {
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
                .and_modify(|x: &mut Vec<Instruction>| {
                    x.push(Instruction::Exact(
                        position[0].parse().unwrap(),
                        position[1].parse().unwrap(),
                    ))
                })
                .or_insert(vec![Instruction::Exact(
                    position[0].parse().unwrap(),
                    position[1].parse().unwrap(),
                )]);
        } else if values[2] == "between" {
            location_instructions
                .entry(values[0].to_string())
                .and_modify(|x: &mut Vec<Instruction>| {
                    x.push(Instruction::Between(
                        values[3].to_string(),
                        values[5].to_string(),
                    ))
                })
                .or_insert(vec![Instruction::Between(
                    values[3].to_string(),
                    values[5].to_string(),
                )]);
        } else {
            let offset: [&str; 2] = values[2].split(",").collect_array().unwrap();
            location_instructions
                .entry(values[0].to_string())
                .and_modify(|x: &mut Vec<Instruction>| {
                    x.push(Instruction::Offset(
                        values[4].to_string(),
                        (offset[0].parse().unwrap(), offset[1].parse().unwrap()),
                    ))
                })
                .or_insert(vec![Instruction::Offset(
                    values[4].to_string(),
                    (offset[0].parse().unwrap(), offset[1].parse().unwrap()),
                )]);
        }
    }

    let mut locations = HashMap::new();
    locations.extend(location_instructions.iter().filter_map(|(k, v)| {
        v.iter()
            .find_map(|l| {
                if let Instruction::Exact(x, y) = l {
                    Some((*x, *y))
                } else {
                    None
                }
            })
            .map(|x| (k.clone(), x))
    }));

    let mut aliases: HashMap<String, HashSet<String>> = HashMap::new();
    macro_rules! get_alias {
        ($v:expr) => {
            aliases.iter().find_map(|(k, v)| {
                if v.contains($v) {
                    Some(k.clone())
                } else {
                    None
                }
            })
        };
    }

    for _ in 0..20 {
        let mut instruction_to_delete: HashSet<String> = HashSet::new();
        let kk = location_instructions.keys().cloned().collect_vec();
        let mut i = 0;
        loop {
            if i >= kk.len() - 1 {
                break;
            }
            let mut j = i + 1;
            loop {
                if j >= kk.len() || i >= kk.len() - 1 {
                    break;
                }

                if location_instructions[&kk[i]]
                    .iter()
                    .any(|x| location_instructions[&kk[j]].contains(x))
                {
                    let keys_to_be_deleted = [kk[i].clone(), kk[j].clone()];
                    let key = aliases.len().to_string();
                    aliases
                        .entry(key.clone())
                        .and_modify(|x| x.extend(keys_to_be_deleted.clone()))
                        .or_insert({
                            let mut x = HashSet::new();
                            x.extend(keys_to_be_deleted.clone());
                            x
                        });

                    for instructions in location_instructions.values_mut() {
                        for instruction in instructions.iter_mut().filter(|x| {
                            get_dependencies(x)
                                .iter()
                                .any(|y| aliases[&key].contains(y))
                        }) {
                            match instruction {
                                Instruction::Exact(_, _) => (),
                                Instruction::Offset(from, _) => {
                                    *from = key.clone();
                                }
                                Instruction::Between(a, b) => {
                                    if aliases[&key].contains(a) {
                                        *a = key.clone();
                                    }
                                    if aliases[&key].contains(b) {
                                        *b = key.clone();
                                    }
                                }
                            }
                        }
                    }

                    let mut new_instructions = HashSet::new();
                    new_instructions.extend(
                        keys_to_be_deleted
                            .iter()
                            .flat_map(|x| location_instructions[x].iter().cloned())
                            .collect_vec(),
                    );
                    instruction_to_delete.extend(keys_to_be_deleted);
                    location_instructions
                        .insert(key.clone(), new_instructions.into_iter().collect_vec());

                    let keys_to_be_deleted = locations
                        .keys()
                        .filter(|x| aliases[&key].contains(*x))
                        .cloned()
                        .collect_vec();
                    if !keys_to_be_deleted.is_empty() {
                        locations.insert(key, locations[&keys_to_be_deleted[0]]);
                        locations.retain(|x, _| !keys_to_be_deleted.contains(x));
                    }
                }

                j += 1;
            }
            i += 1;
        }
        location_instructions.retain(|x, _| !instruction_to_delete.contains(x));
        instruction_to_delete.clear();

        for k in location_instructions.keys().cloned().collect_vec() {
            if instruction_to_delete.contains(&k) {
                continue;
            }
            let mut i = 0;
            loop {
                if location_instructions[&k].is_empty() || i >= location_instructions[&k].len() - 1
                {
                    break;
                }
                let mut j = i + 1;
                loop {
                    if j >= location_instructions[&k].len()
                        || i >= location_instructions[&k].len() - 1
                    {
                        break;
                    }
                    match (
                        location_instructions[&k][i].clone(),
                        location_instructions[&k][j].clone(),
                    ) {
                        (Instruction::Offset(a, av), Instruction::Offset(b, bv)) if av == bv => {
                            if a == b {
                                location_instructions.get_mut(&k).unwrap().remove(j);
                                continue;
                            }

                            let key = aliases.len().to_string();
                            aliases
                                .entry(key.clone())
                                .and_modify(|x| x.extend([a.to_string(), b.to_string()]))
                                .or_insert({
                                    let mut x = HashSet::new();
                                    x.extend([a.to_string(), b.to_string()]);
                                    x
                                });
                            location_instructions
                                .get_mut(&k)
                                .unwrap()
                                .insert(i, Instruction::Offset(key.clone(), av));

                            for instructions in location_instructions.values_mut() {
                                for instruction in instructions.iter_mut().filter(|x| {
                                    get_dependencies(x)
                                        .iter()
                                        .any(|y| aliases[&key].contains(y))
                                }) {
                                    match instruction {
                                        Instruction::Exact(_, _) => (),
                                        Instruction::Offset(from, _) => {
                                            *from = key.clone();
                                        }
                                        Instruction::Between(a, b) => {
                                            if aliases[&key].contains(a) {
                                                *a = key.clone();
                                            } else if aliases[&key].contains(b) {
                                                *b = key.clone();
                                            }
                                        }
                                    }
                                }
                            }
                            let keys_to_be_deleted = location_instructions
                                .keys()
                                .filter(|x| aliases[&key].contains(*x))
                                .cloned()
                                .collect_vec();
                            let mut new_instructions = HashSet::new();
                            new_instructions.extend(
                                keys_to_be_deleted
                                    .iter()
                                    .flat_map(|x| location_instructions[x].iter().cloned())
                                    .collect_vec(),
                            );
                            instruction_to_delete.extend(keys_to_be_deleted);
                            location_instructions
                                .insert(key.clone(), new_instructions.into_iter().collect_vec());

                            let keys_to_be_deleted = locations
                                .keys()
                                .filter(|x| aliases[&key].contains(*x))
                                .cloned()
                                .collect_vec();
                            if !keys_to_be_deleted.is_empty() {
                                locations.insert(key, locations[&keys_to_be_deleted[0]]);
                                locations.retain(|x, _| !keys_to_be_deleted.contains(x));
                            }
                        }
                        (Instruction::Between(a, b), Instruction::Between(c, d)) => {
                            if (a == c && b == d) || (a == d && b == c) {
                                location_instructions.get_mut(&k).unwrap().remove(j);
                                continue;
                            }

                            let new_keys;
                            let new_a;
                            let new_b;
                            if a == c {
                                new_a = a.to_string();
                                let key = aliases.len().to_string();
                                new_keys = vec![key.clone()];
                                aliases
                                    .entry(key.clone())
                                    .and_modify(|x| x.extend([b.to_string(), d.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([b.to_string(), d.to_string()]);
                                        x
                                    });
                                new_b = key;
                            } else if a == d {
                                new_a = a.to_string();
                                let key = aliases.len().to_string();
                                new_keys = vec![key.clone()];
                                aliases
                                    .entry(key.clone())
                                    .and_modify(|x| x.extend([b.to_string(), c.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([b.to_string(), c.to_string()]);
                                        x
                                    });
                                new_b = key;
                            } else if b == c {
                                new_b = b.to_string();
                                let key = aliases.len().to_string();
                                new_keys = vec![key.clone()];
                                aliases
                                    .entry(key.clone())
                                    .and_modify(|x| x.extend([a.to_string(), d.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([a.to_string(), d.to_string()]);
                                        x
                                    });
                                new_a = key;
                            } else if b == d {
                                new_b = b.to_string();
                                let key = aliases.len().to_string();
                                new_keys = vec![key.clone()];
                                aliases
                                    .entry(key.clone())
                                    .and_modify(|x| x.extend([a.to_string(), c.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([a.to_string(), c.to_string()]);
                                        x
                                    });
                                new_a = key;
                            } else {
                                let key1 = aliases.len().to_string();
                                let key2 = (aliases.len() + 1).to_string();
                                new_keys = vec![key1.clone(), key2.clone()];
                                aliases
                                    .entry(key1.clone())
                                    .and_modify(|x| x.extend([a.to_string(), c.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([a.to_string(), c.to_string()]);
                                        x
                                    });
                                aliases
                                    .entry(key2.clone())
                                    .and_modify(|x| x.extend([b.to_string(), d.to_string()]))
                                    .or_insert({
                                        let mut x = HashSet::new();
                                        x.extend([b.to_string(), d.to_string()]);
                                        x
                                    });
                                new_a = key1;
                                new_b = key2;
                            }

                            location_instructions
                                .get_mut(&k)
                                .unwrap()
                                .insert(i, Instruction::Between(new_a, new_b));

                            for key in new_keys {
                                for instructions in location_instructions.values_mut() {
                                    for instruction in instructions.iter_mut().filter(|x| {
                                        get_dependencies(x)
                                            .iter()
                                            .any(|y| aliases[&key].contains(y))
                                    }) {
                                        match instruction {
                                            Instruction::Exact(_, _) => (),
                                            Instruction::Offset(from, _) => {
                                                *from = key.clone();
                                            }
                                            Instruction::Between(a, b) => {
                                                if aliases[&key].contains(a) {
                                                    *a = key.clone();
                                                }
                                                if aliases[&key].contains(b) {
                                                    *b = key.clone();
                                                }
                                            }
                                        }
                                    }
                                }
                                let keys_to_be_deleted = location_instructions
                                    .keys()
                                    .filter(|x| aliases[&key].contains(*x))
                                    .cloned()
                                    .collect_vec();
                                let mut new_instructions = HashSet::new();
                                new_instructions.extend(
                                    keys_to_be_deleted
                                        .iter()
                                        .flat_map(|x| location_instructions[x].iter().cloned())
                                        .collect_vec(),
                                );
                                instruction_to_delete.extend(keys_to_be_deleted);
                                location_instructions.insert(
                                    key.clone(),
                                    new_instructions.into_iter().collect_vec(),
                                );

                                let keys_to_be_deleted = locations
                                    .keys()
                                    .filter(|x| aliases[&key].contains(*x))
                                    .cloned()
                                    .collect_vec();
                                if !keys_to_be_deleted.is_empty() {
                                    locations.insert(key, locations[&keys_to_be_deleted[0]]);
                                    locations.retain(|x, _| !keys_to_be_deleted.contains(x));
                                }
                            }
                        }
                        _ => j += 1,
                    }
                }
                i += 1;
            }
        }
        location_instructions.retain(|x, _| !instruction_to_delete.contains(x));
    }

    // exit(1);

    // locations.insert("WSMGHH".into(), (16225, 13781)); // fuck you i'm manually analyzing this shit
    // locations.insert("TDH".into(), (16225, 13781));
    // locations.insert("PBGH".into(), (16225, 13781));

    let can_be_calculated =
        |l: &Instruction, locations: &HashMap<String, (isize, isize)>| -> bool {
            get_dependencies(l)
                .iter()
                .all(|x| locations.contains_key(x))
        };
    let mut goal = "X".to_string();
    loop {
        let mut exit = true;

        if let Some(alias) = get_alias!(&goal) {
            goal = alias;
            exit = false;
        }

        if exit {
            break;
        }
    }
    let goal = &goal;
    loop {
        loop {
            let mut exit = true;
            println!("={goal}");
            println!("{:?}\n{:?}", aliases, locations);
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
                if locations.contains_key(k) && v.iter().any(|l| !can_be_calculated(l, &locations))
                {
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
                            Instruction::Offset(from, (x, y)) => {
                                if from == goal {
                                    exit = true
                                }
                                locations
                                    .insert(from.clone(), (locations[k].0 - x, locations[k].1 - y));
                                print!(" {from}");
                            }
                            Instruction::Between(a, b)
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
                            Instruction::Exact(_, _) => unreachable!(),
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
                        if k == goal {
                            exit = true
                        }
                        print!(" V");
                        match l {
                            Instruction::Exact(_, _) => unreachable!(),
                            Instruction::Offset(from, (x, y)) => {
                                let from = locations[from];
                                locations.insert(k.clone(), (from.0 + x, from.1 + y));
                            }
                            Instruction::Between(a, b) => {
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
        if locations.contains_key(goal) {
            break;
        }
        loop {
            let mut exit = true;
            for (not_found, n_instructions) in location_instructions
                .iter()
                .filter(|(k, _)| !locations.contains_key(*k))
                .collect_vec()
            {
                for (found, f_instructions) in location_instructions
                    .iter()
                    .filter(|(k, _)| locations.contains_key(*k))
                    .collect_vec()
                {
                    if n_instructions.iter().any(|x| f_instructions.contains(x)) {
                        locations.insert(not_found.clone(), locations[found]);
                        exit = false;
                    }
                }
            }
            if exit {
                break;
            }
        }
        /*loop {
            let mut exit = true;
            let not_found_locations = location_instructions.iter().collect_vec();
            'ass: for (a, a_instructions) in &not_found_locations {
                for (b, b_instructions) in &not_found_locations {
                    if a_instructions.iter().any(|x| b_instructions.contains(x)) {
                        let new_locations = a_instructions
                            .iter()
                            .chain(
                                b_instructions
                                    .iter()
                                    .filter(|x| !a_instructions.contains(x)),
                            )
                            .cloned()
                            .collect_vec();

                        if locations.contains_key(&get_alias(b, aliases)) {
                            locations.insert(get_alias(a, aliases), locations[&get_alias(b, aliases)]);
                        }

                        aliases
                            .entry(get_alias(a, aliases))
                            .and_modify(|x| x.extend([get_alias(a, aliases), get_alias(b, aliases)]))
                            .or_insert({
                                let x = HashSet::new();
                                x.extend([get_alias(a, aliases), get_alias(b&, aliases)]);
                                x
                            });

                        exit = false;
                        break 'ass;
                    }
                }
            }
            if exit {
                break;
            }
        } */
    }

    println!("{},{}", locations[goal].0, locations[goal].1)
}
