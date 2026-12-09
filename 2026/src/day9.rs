use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    fs,
    io::Write as _,
};

use itertools::Itertools;

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut map = input
        .lines()
        .map(|x| {
            x.chars()
                .map(|y| match y {
                    '#' => 0,
                    '.' => 1 | 2 | 4 | 8,
                    '|' => 1 | 4,
                    '-' => 2 | 8,
                    'F' => 1 | 2,
                    '7' => 1 | 8,
                    'L' => 2 | 4,
                    'J' => 4 | 8,
                    _ => unreachable!(),
                })
                .collect_vec()
        })
        .collect_vec();

    loop {
        let mut exit = true;

        for i in 0..map.len() {
            for j in 0..map[i].len() {
                if map[i][j] != 1 | 2 | 4 | 8 {
                    continue;
                }
                // println!("{i} {j} {}", map[i][j]);
                let mut can_connect = 0;
                let mut must_connect = 0;
                if i < map.len() - 1 && map[i + 1][j] & 4 == 4 {
                    can_connect |= 1;
                    if map[i + 1][j] < 15 {
                        must_connect |= 1;
                    }
                    // println!("\t1");
                }
                if j < map[i].len() - 1 && map[i][j + 1] & 8 == 8 {
                    can_connect |= 2;
                    if map[i][j + 1] < 15 {
                        must_connect |= 2;
                    }
                    // println!("\t2");
                }
                if i > 0 && map[i - 1][j] & 1 == 1 {
                    can_connect |= 4;
                    if map[i - 1][j] < 15 {
                        must_connect |= 4;
                    }
                    // println!("\t4");
                }
                if j > 0 && map[i][j - 1] & 2 == 2 {
                    can_connect |= 8;
                    if map[i][j - 1] < 15 {
                        must_connect |= 8;
                    }
                    // println!("\t8");
                }

                // println!("\tpossible {can_connect}:");
                let mut possible = Vec::with_capacity(6);
                for i in 0..16i32 {
                    if i.count_ones() != 2 {
                        continue;
                    }
                    if i & can_connect == i {
                        if must_connect != 0 && i & must_connect != must_connect {
                            continue;
                        }
                        // println!("\t{i}");
                        possible.push(i);
                    }
                }
                if possible.len() == 1 {
                    map[i][j] = possible.pop().unwrap();
                    // println!("{}", map[i][j]);
                    exit = false;
                }
            }
        }

        if exit {
            break;
        }
    }
    let i32_to_char = |i: i32| -> char {
        match i {
            0 => '#',
            15 => '.',
            5 => '|',
            10 => '-',
            3 => 'F',
            9 => '7',
            6 => 'L',
            12 => 'J',
            _ => unreachable!(),
        }
    };
    map.iter().for_each(|x| {
        x.iter().for_each(|y| print!("{}", i32_to_char(*y)));
        println!()
    });

    let mut total_price = 0;
    let trace_price = |i: i32| -> usize {
        match i {
            5 => 2,
            10 => 3,
            3 => 5,
            9 => 7,
            6 => 11,
            12 => 13,
            _ => unreachable!(),
        }
    };
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] == 15 || map[i][j] == 0 {
                continue;
            }
            total_price += trace_price(map[i][j]) * (1 + i + j * 1000);
        }
    }

    println!("{total_price}");
}

struct Node((usize, usize), usize);
impl Node {
    fn get_node(&self) -> (usize, usize) {
        self.0
    }
}
impl Eq for Node {}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        self.1.cmp(&other.1).then_with(|| self.0.cmp(&other.0))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
fn pause() {
    std::io::stdout().flush().unwrap();
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
}
fn a_star(map: &[Vec<i32>], start: (usize, usize)) -> Option<Vec<(usize, usize)>> {
    let max_score = map
        .iter()
        .map(|x| x.iter().filter(|y| **y != 0).count())
        .sum();

    let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut bad_nexts: HashMap<Vec<(usize, usize)>, Vec<(usize, usize)>> = HashMap::new();

    let mut gscore: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    gscore.insert(start, vec![]);

    loop {
        let mut explore: BinaryHeap<Node> = BinaryHeap::new();
        explore.push(Node(start, 0));
        let mut just_started = true;
        while let Some(Node(node, _)) = explore.pop() {
            println!(
                "\n{node:?} {}",
                gscore.get(&node).map(|x| x.len()).unwrap_or_default()
            );
            if node == start {
                println!("\twas start");
                if gscore.get(&node).map(|x| x.len()).unwrap_or_default() == max_score {
                    println!("\tfinished");
                    let mut final_path = vec![];
                    let mut node = node;
                    while let Some(prev) = came_from.get(&node) {
                        node = *prev;
                        final_path.push(node);
                    }

                    return Some(final_path);
                } else if !just_started {
                    println!("\tnot finished");
                    let prev = came_from.remove(&node).unwrap();
                    let mut final_path = vec![node, prev];
                    let mut n = prev;
                    while let Some(prev) = came_from.get(&n) {
                        n = *prev;
                        final_path.push(n);
                    }
                    final_path.reverse();

                    for i in 0..map.len() {
                        for j in 0..map[i].len() {
                            if final_path.contains(&(i, j)) {
                                print!(
                                    "{}",
                                    ('A'..='Z')
                                        .chain('a'..='z')
                                        .chain('0'..='9')
                                        .chain(['/', '-'])
                                        .nth(final_path.iter().position(|x| x == &(i, j)).unwrap())
                                        .unwrap()
                                );
                            } else {
                                print!(
                                    "{}",
                                    match map[i][j] {
                                        0 => '#',
                                        15 => '.',
                                        5 => '|',
                                        10 => '-',
                                        3 => 'F',
                                        9 => '7',
                                        6 => 'L',
                                        12 => 'J',
                                        _ => unreachable!(),
                                    }
                                )
                            }
                        }
                        println!()
                    }
                    pause();

                    n = node;
                    while let Some(prev) = came_from.get(&n) {
                        _ = gscore.remove(&final_path.pop().unwrap());
                        bad_nexts
                            .entry(final_path.clone())
                            .and_modify(|x| x.push(n))
                            .or_insert(vec![n]);
                        n = *prev;
                    }
                    continue;
                }
            }
            just_started = false;
            // pause();

            let mut neighbors = vec![];
            if map[node.0][node.1] & 1 == 1
                && node.0 < map.len() - 1
                && map[node.0 + 1][node.1] & 4 == 4
                && came_from
                    .get(&node)
                    .map(|x| *x != (node.0 + 1, node.1))
                    .unwrap_or(true)
                && !gscore[&node].contains(&(node.0 + 1, node.1))
            {
                neighbors.push((node.0 + 1, node.1));
            }
            if map[node.0][node.1] & 2 == 2
                && node.1 < map[0].len() - 1
                && map[node.0][node.1 + 1] & 8 == 8
                && came_from
                    .get(&node)
                    .map(|x| *x != (node.0, node.1 + 1))
                    .unwrap_or(true)
                && !gscore[&node].contains(&(node.0, node.1 + 1))
            {
                neighbors.push((node.0, node.1 + 1));
            }
            if map[node.0][node.1] & 4 == 4
                && node.0 > 0
                && map[node.0 - 1][node.1] & 1 == 1
                && came_from
                    .get(&node)
                    .map(|x| *x != (node.0 - 1, node.1))
                    .unwrap_or(true)
                && !gscore[&node].contains(&(node.0 - 1, node.1))
            {
                neighbors.push((node.0 - 1, node.1));
            }
            if map[node.0][node.1] & 8 == 8
                && node.1 > 0
                && map[node.0][node.1 - 1] & 2 == 2
                && came_from
                    .get(&node)
                    .map(|x| *x != (node.0, node.1 - 1))
                    .unwrap_or(true)
                && !gscore[&node].contains(&(node.0, node.1 - 1))
            {
                neighbors.push((node.0, node.1 - 1));
            }

            let mut neighbor_prev_nodes = gscore[&node].clone();
            if node != start {
                neighbor_prev_nodes.push(node);
            }
            if bad_nexts.contains_key(&neighbor_prev_nodes) {
                let bad = &bad_nexts[&neighbor_prev_nodes];
                neighbors.retain(|x| !bad.contains(x));
            }
            println!("\tneighbors: ");
            // neighbors.iter().for_each(|x| print!("{x:?} "));
            // println!();
            if neighbors.is_empty() {
                let mut final_path = vec![node];
                let mut n = node;
                while let Some(prev) = came_from.get(&n) {
                    n = *prev;
                    final_path.push(n);
                }
                final_path.reverse();

                for i in 0..map.len() {
                    for j in 0..map[i].len() {
                        if final_path.contains(&(i, j)) {
                            print!(
                                "{}",
                                ('A'..='Z')
                                    .chain('a'..='z')
                                    .chain('0'..='9')
                                    .chain(['/', '-'])
                                    .nth(final_path.iter().position(|x| x == &(i, j)).unwrap())
                                    .unwrap()
                            );
                        } else {
                            print!(
                                "{}",
                                match map[i][j] {
                                    0 => '#',
                                    15 => '.',
                                    5 => '|',
                                    10 => '-',
                                    3 => 'F',
                                    9 => '7',
                                    6 => 'L',
                                    12 => 'J',
                                    _ => unreachable!(),
                                }
                            )
                        }
                    }
                    println!()
                }
                pause();

                n = node;
                while let Some(prev) = came_from.get(&n) {
                    _ = gscore.remove(&final_path.pop().unwrap());
                    bad_nexts
                        .entry(final_path.clone())
                        .and_modify(|x| x.push(n))
                        .or_insert(vec![n]);
                    n = *prev;
                }
                continue;
            }
            for neighbor in neighbors {
                let score = gscore.get(&node).map(|x| x.len()).unwrap() + 1;
                println!(
                    "\t\t{neighbor:?}: prev:{} new:{score}",
                    gscore
                        .get(&neighbor)
                        .map(|x| x.len() as isize)
                        .unwrap_or(-1)
                );
                if gscore
                    .get(&neighbor)
                    .map(|x| x.len() >= score)
                    .unwrap_or_default()
                {
                    println!("\t\tno");
                    continue;
                }
                println!("\t\tyes");
                // pause();

                came_from.insert(neighbor, node);
                gscore.insert(neighbor, neighbor_prev_nodes.clone());
                if let Some(x) = explore.iter().find(|x| x.0 == neighbor) {
                    if x.1 < score {
                        explore.retain(|x| x.0 != neighbor);
                        explore.push(Node(neighbor, score));
                    }
                } else {
                    explore.push(Node(neighbor, score));
                }
            }
        }
    }

    // None
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut map = input
        .lines()
        .map(|x| {
            x.chars()
                .map(|y| match y {
                    '#' => 0,
                    '.' => 1 | 2 | 4 | 8,
                    '|' => 1 | 4,
                    '-' => 2 | 8,
                    'F' => 1 | 2,
                    '7' => 1 | 8,
                    'L' => 2 | 4,
                    'J' => 4 | 8,
                    _ => unreachable!(),
                })
                .collect_vec()
        })
        .collect_vec();

    loop {
        let mut exit = true;

        for i in 0..map.len() {
            for j in 0..map[i].len() {
                if map[i][j] != 1 | 2 | 4 | 8 {
                    continue;
                }
                // println!("{i} {j} {}", map[i][j]);
                let mut can_connect = 0;
                let mut must_connect = 0;
                if i < map.len() - 1 && map[i + 1][j] & 4 == 4 {
                    can_connect |= 1;
                    if map[i + 1][j] < 15 {
                        must_connect |= 1;
                    }
                    // println!("\t1");
                }
                if j < map[i].len() - 1 && map[i][j + 1] & 8 == 8 {
                    can_connect |= 2;
                    if map[i][j + 1] < 15 {
                        must_connect |= 2;
                    }
                    // println!("\t2");
                }
                if i > 0 && map[i - 1][j] & 1 == 1 {
                    can_connect |= 4;
                    if map[i - 1][j] < 15 {
                        must_connect |= 4;
                    }
                    // println!("\t4");
                }
                if j > 0 && map[i][j - 1] & 2 == 2 {
                    can_connect |= 8;
                    if map[i][j - 1] < 15 {
                        must_connect |= 8;
                    }
                    // println!("\t8");
                }

                // println!("\tpossible {can_connect}:");
                let mut possible = Vec::with_capacity(6);
                for i in 0..16i32 {
                    if i.count_ones() != 2 {
                        continue;
                    }
                    if i & can_connect == i {
                        if must_connect != 0 && i & must_connect != must_connect {
                            continue;
                        }
                        // println!("\t{i}");
                        possible.push(i);
                    }
                }
                if possible.len() == 1 {
                    map[i][j] = possible.pop().unwrap();
                    // println!("{}", map[i][j]);
                    exit = false;
                }
            }
        }

        if exit {
            break;
        }
    }
    let i32_to_char = |i: i32| -> char {
        match i {
            0 => '#',
            15 => '.',
            5 => '|',
            10 => '-',
            3 => 'F',
            9 => '7',
            6 => 'L',
            12 => 'J',
            _ => unreachable!(),
        }
    };
    map.iter().for_each(|x| {
        x.iter().for_each(|y| print!("{}", i32_to_char(*y)));
        println!()
    });

    for i in a_star(&map, (0, 0)).unwrap() {
        println!("{i:?}");
    }

    let mut total_price = 0;
    let trace_price = |i: i32| -> usize {
        match i {
            5 => 2,
            10 => 3,
            3 => 5,
            9 => 7,
            6 => 11,
            12 => 13,
            _ => unreachable!(),
        }
    };
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] == 15 || map[i][j] == 0 {
                continue;
            }
            total_price += trace_price(map[i][j]) * (1 + i + j * 1000);
        }
    }

    println!("{total_price}");
}
