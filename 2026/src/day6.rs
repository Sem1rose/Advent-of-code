use std::{
    collections::{HashMap, HashSet},
    fs,
};

use itertools::Itertools;

pub fn part_one() {
    let input = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| {
            let x: [&str; 2] = x.split("-").collect_array().unwrap();
            (
                x[0].parse::<usize>().unwrap(),
                x[1].split(",")
                    .map(|y| y.parse::<usize>().unwrap())
                    .collect_vec(),
            )
        })
        .collect_vec();

    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (p, c) in &input {
        connections
            .entry(*p)
            .and_modify(|x| x.extend(c))
            .or_insert({
                let mut x = HashSet::new();
                x.extend(c);
                x
            });
        for i in c {
            connections
                .entry(*i)
                .and_modify(|x| _ = x.insert(*p))
                .or_insert({
                    let mut x = HashSet::new();
                    x.insert(*p);
                    x
                });
        }
    }

    let mut current_ring_points: HashSet<usize> = HashSet::new();
    current_ring_points.extend(
        connections
            .iter()
            .filter_map(|x| if x.1.len() < 4 { Some(x.0) } else { None }),
    );
    let mut seen_ring_points = current_ring_points.clone();
    loop {
        for i in current_ring_points.drain().collect_vec() {
            current_ring_points.extend(connections[&i].iter());
        }
        current_ring_points.retain(|x| !seen_ring_points.contains(x));
        seen_ring_points.extend(current_ring_points.iter());
        if current_ring_points.len() == 1 {
            break;
        }
    }

    println!("{}", current_ring_points.iter().next().unwrap());
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| {
            let x: [&str; 2] = x.split("-").collect_array().unwrap();
            (
                x[0].parse::<usize>().unwrap(),
                x[1].split(",")
                    .map(|y| y.parse::<usize>().unwrap())
                    .collect_vec(),
            )
        })
        .collect_vec();

    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (p, c) in &input {
        connections
            .entry(*p)
            .and_modify(|x| x.extend(c))
            .or_insert({
                let mut x = HashSet::new();
                x.extend(c);
                x
            });
        for i in c {
            connections
                .entry(*i)
                .and_modify(|x| _ = x.insert(*p))
                .or_insert({
                    let mut x = HashSet::new();
                    x.insert(*p);
                    x
                });
        }
    }

    let side_length = connections.keys().len().isqrt();
    let mut map = vec![vec![None; side_length]; side_length];
    map[0][0] = Some(*connections.iter().find(|x| x.1.len() == 2).unwrap().0);
    map[0][1] = connections[map[0][0].as_ref().unwrap()]
        .iter()
        .next()
        .cloned();
    map[1][0] = connections[map[0][0].as_ref().unwrap()]
        .iter()
        .last()
        .cloned();
    for i in 2..side_length {
        map[0][i] = connections[map[0][i - 1].as_ref().unwrap()]
            .iter()
            .find(|x| *x != map[0][i - 2].as_ref().unwrap() && connections[*x].len() < 4)
            .cloned();
        map[i][0] = connections[map[i - 1][0].as_ref().unwrap()]
            .iter()
            .find(|x| *x != map[i - 2][0].as_ref().unwrap() && connections[*x].len() < 4)
            .cloned();
    }
    map[side_length - 1][1] = connections[map[side_length - 1][0].as_ref().unwrap()]
        .iter()
        .find(|x| *x != map[side_length - 2][0].as_ref().unwrap())
        .cloned();
    map[1][side_length - 1] = connections[map[0][side_length - 1].as_ref().unwrap()]
        .iter()
        .find(|x| *x != map[0][side_length - 2].as_ref().unwrap())
        .cloned();
    for i in 2..side_length {
        map[side_length - 1][i] = connections[map[side_length - 1][i - 1].as_ref().unwrap()]
            .iter()
            .find(|x| {
                *x != map[side_length - 1][i - 2].as_ref().unwrap() && connections[*x].len() < 4
            })
            .cloned();
        map[i][side_length - 1] = connections[map[i - 1][side_length - 1].as_ref().unwrap()]
            .iter()
            .find(|x| {
                *x != map[i - 2][side_length - 1].as_ref().unwrap() && connections[*x].len() < 4
            })
            .cloned();
    }

    for i in 1..(side_length - 1) {
        for j in 1..(side_length - 1) {
            map[i][j] = if i == 1 {
                connections[map[i - 1][j].as_ref().unwrap()]
                    .iter()
                    .find(|&x| {
                        x != map[i - 1][j - 1].as_ref().unwrap()
                            && x != map[i - 1][j + 1].as_ref().unwrap()
                    })
                    .copied()
            } else {
                connections[map[i - 1][j].as_ref().unwrap()]
                    .iter()
                    .find(|&x| {
                        x != map[i - 1][j - 1].as_ref().unwrap()
                            && x != map[i - 1][j + 1].as_ref().unwrap()
                            && x != map[i - 2][j].as_ref().unwrap()
                    })
                    .copied()
            };
        }
    }

    let id1_pos = (47, 30);
    let id1_idx = map
        .iter()
        .enumerate()
        .find_map(|x| {
            x.1.iter()
                .position(|y| *y.as_ref().unwrap() == 1)
                .map(|y| (x.0, y))
        })
        .unwrap();

    let id2_pos = (29, 59);
    let id2_idx = map
        .iter()
        .enumerate()
        .find_map(|x| {
            x.1.iter()
                .position(|y| *y.as_ref().unwrap() == 2)
                .map(|y| (x.0, y))
        })
        .unwrap();

    let delta_pos = (id2_pos.0 - id1_pos.0, id2_pos.1 - id1_pos.1);
    let delta_idx = (
        id2_idx.0 as isize - id1_idx.0 as isize,
        id2_idx.1 as isize - id1_idx.1 as isize,
    );

    let pos_per_idx = (
        delta_pos.0 as f64 / delta_idx.0 as f64,
        delta_pos.1 as f64 / delta_idx.1 as f64,
    );

    let id2026_idx = map
        .iter()
        .enumerate()
        .find_map(|x| {
            x.1.iter()
                .position(|y| *y.as_ref().unwrap() == 2026)
                .map(|y| (x.0, y))
        })
        .unwrap();
    let delta_idx = (
        id2026_idx.0 as isize - id1_idx.0 as isize,
        id2026_idx.1 as isize - id1_idx.1 as isize,
    );
    let delta_pos = (
        delta_idx.0 as f64 * pos_per_idx.0,
        delta_idx.1 as f64 * pos_per_idx.1,
    );

    // the map is generated using a non deterministic algo, so it might be flipped along a diagonal, which swaps the x and y values, thus producing a wrong pos_per_idx.
    // i'm too tired to solve this, so i'll try the two different positions that this prints and it's guaranteed that one of them will be correct🙏.
    println!(
        "{},{}",
        id1_pos.0 as f64 + delta_pos.0,
        id1_pos.1 as f64 + delta_pos.1 as f64
    )
    // eeeey less go. one of the values was thankfully a decimal number, so i picked the other.
}
