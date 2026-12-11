use std::{collections::HashMap, fs};

use itertools::Itertools;

pub fn dijkstra(map: &[Vec<bool>]) -> Vec<(usize, usize)> {
    let mut dist = HashMap::new();
    let mut prev = HashMap::new();
    let mut q = map
        .iter()
        .enumerate()
        .flat_map(|(i, x)| {
            x.iter()
                .enumerate()
                .filter_map(move |(j, y)| if *y { Some((i, j)) } else { None })
        })
        .collect_vec();
    for v in &q {
        dist.insert(*v, usize::MAX);
    }
    dist.insert((0, 0), 0);

    while !q.is_empty() {
        let (i, _) = q.iter().enumerate().min_by_key(|(_, x)| dist[*x]).unwrap();
        let u = q.remove(i);

        let mut neighbors = vec![];
        if u.0 < map.len() - 1 && map[u.0 + 1][u.1] {
            neighbors.push((u.0 + 1, u.1));
        }
        if u.1 < map[0].len() - 1 && map[u.0][u.1 + 1] {
            neighbors.push((u.0, u.1 + 1));
        }
        if u.0 > 0 && map[u.0 - 1][u.1] {
            neighbors.push((u.0 - 1, u.1));
        }
        if u.1 > 0 && map[u.0][u.1 - 1] {
            neighbors.push((u.0, u.1 - 1));
        }

        for v in neighbors {
            let alt = dist[&u] + 1;
            if alt < dist[&v] {
                dist.insert(v, alt);
                prev.insert(v, u);
            }
        }
    }

    let mut u = (map.len() - 1, map[0].len() - 1);
    let mut path = vec![u];
    while let Some(prev) = prev.get(&u) {
        u = *prev;
        path.push(u);
    }
    path.reverse();
    path
}

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut total_cost = 1;
    for region in input.split("\n\n") {
        let mut robot_columns = vec![];
        let mut maps = vec![];
        for line in region.lines() {
            if line.trim().chars().all(|x| x == '#') {
                continue;
            }
            if robot_columns.is_empty() {
                robot_columns = line
                    .char_indices()
                    .filter_map(|(i, c)| if c == '@' { Some(i) } else { None })
                    .collect_vec();
                maps = vec![vec![]; robot_columns.len()];
            }
            for i in 0..robot_columns.len() {
                let next = if i == robot_columns.len() - 1 {
                    line.len() - 1
                } else {
                    robot_columns[i + 1] - 1
                };
                maps[i].push(
                    line[robot_columns[i]..next]
                        .chars()
                        .map(|x| x != '#')
                        .collect_vec(),
                );
            }
        }

        let mut region_cost = 0;
        for map in maps {
            let path = dijkstra(&map);
            // map.iter().for_each(|y| {
            //     y.iter()
            //         .for_each(|z| if *z { print!(".") } else { print!("#") });
            //     println!()
            // });
            // for i in 0..map.len() {
            //     for j in 0..map[i].len() {
            //         if path.contains(&(i, j)) {
            //             print!(".");
            //         } else {
            //             print!("#");
            //         }
            //     }
            //     println!();
            // }
            region_cost += path.len();
            // println!("{}", path.len());
        }
        total_cost *= region_cost;
    }

    println!("{total_cost}");
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut total_cost = 1;
    for region in input.split("\n\n") {
        let mut robot_columns = vec![];
        let mut maps = vec![];
        for line in region.lines() {
            if line.trim().chars().all(|x| x == '#') {
                continue;
            }
            if robot_columns.is_empty() {
                robot_columns = line
                    .char_indices()
                    .filter_map(|(i, c)| if c == '@' { Some(i) } else { None })
                    .collect_vec();
                maps = vec![vec![]; robot_columns.len()];
            }
            for i in 0..robot_columns.len() {
                let next = if i == robot_columns.len() - 1 {
                    line.len() - 1
                } else {
                    robot_columns[i + 1] - 1
                };
                maps[i].push(
                    line[robot_columns[i]..next]
                        .chars()
                        .map(|x| x != '#')
                        .collect_vec(),
                );
            }
        }

        let mut region_paths_steps = vec![];
        for map in maps {
            region_paths_steps.push(
                dijkstra(&map)
                    .into_iter()
                    .tuple_windows()
                    .map(|(x, y)| {
                        match ((y.0 as isize - x.0 as isize), (y.1 as isize - x.1 as isize)) {
                            (-1, _) => 0u8,
                            (1, _) => 1,
                            (_, 1) => 2,
                            (_, -1) => 3,
                            _ => unreachable!(),
                        }
                    })
                    .chunk_by(|y| *y)
                    .into_iter()
                    .map(|(x, v)| (x, v.count()))
                    .collect_vec(),
            );
            map.iter().for_each(|y| {
                y.iter()
                    .for_each(|z| if *z { print!(".") } else { print!("#") });
                println!()
            });
            println!(
                "{}\n",
                region_paths_steps
                    .last()
                    .unwrap()
                    .iter()
                    .map(|(x, l)| match &x {
                        0 => format!("U{l}"),
                        1 => format!("D{l}"),
                        2 => format!("R{l}"),
                        3 => format!("L{l}"),
                        _ => unreachable!(),
                    })
                    .join("")
            );
        }

        let mut steps = vec![];
        // let mut steps_to_revert = vec![vec![]; region_paths_steps.len()];
        loop {
            let lasts = region_paths_steps
                .iter()
                .map(|x| x.last().copied())
                .collect_vec();
            if lasts.iter().all(|x| x.is_none()) {
                break;
            }
            if let Ok(val) = lasts.iter().all_equal_value() {
                steps.push(val.unwrap());
            } else {
                let mut done = false;
                for ((i_a, a), (i_b, b)) in lasts
                    .iter()
                    .enumerate()
                    .permutations(2)
                    .map(|x| x.into_iter().collect_tuple().unwrap())
                {
                    if a == b {}
                }
            }
        }
        total_cost *= steps.len();
    }

    println!("{total_cost}");
}
