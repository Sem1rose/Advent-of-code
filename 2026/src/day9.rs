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

// struct Node((usize, usize), Vec<(usize, usize)>, usize);
// impl Node {
//     fn get_node(&self) -> (usize, usize) {
//         self.0
//     }
// }
// impl Eq for Node {}
// impl PartialEq for Node {
//     fn eq(&self, other: &Self) -> bool {
//         self.0 == other.0 && self.1 == other.1
//     }
// }
// impl Ord for Node {
//     fn cmp(&self, other: &Self) -> Ordering {
//         self.2.cmp(&other.2).then_with(|| self.0.cmp(&other.0))
//     }
// }
// impl PartialOrd for Node {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         Some(self.cmp(other))
//     }
// }
// fn pause() {
//     std::io::stdout().flush().unwrap();
//     let mut input = String::new();
//     std::io::stdin().read_line(&mut input).unwrap();
// }
// fn a_star(map: &[Vec<u8>], start: (usize, usize)) -> Option<Vec<(usize, usize)>> {
//     let max_score = map
//         .iter()
//         .map(|x| x.iter().filter(|y| **y != 0).count())
//         .sum();

//     let mut explore: BinaryHeap<Node> = BinaryHeap::new();
//     explore.push(Node(start, vec![], 0));

//     let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();

//     let mut gscore: HashMap<((usize, usize), Vec<(usize, usize)>), usize> = HashMap::new();
//     gscore.insert((start, vec![]), 0);

//     let mut just_started = true;
//     while let Some(Node(node, mut prevs, _)) = explore.pop() {
//         // println!("\n{node:?} {}", prevs.len());
//         if node == start {
//             // println!("\twas start");
//             if gscore
//                 .get(&(node, prevs.clone()))
//                 .copied()
//                 .unwrap_or_default()
//                 + 1
//                 == max_score
//             {
//                 prevs.push(node);
//                 return Some(prevs);
//             } else if !just_started {
//                 // println!("\tnot finished");
//                 // let prev = came_from.remove(&node).unwrap();
//                 // let mut final_path = vec![node, prev];
//                 // let mut n = prev;
//                 // while let Some(prev) = came_from.get(&n) {
//                 //     n = *prev;
//                 //     final_path.push(n);
//                 // }
//                 // final_path.reverse();

//                 // for i in 0..map.len() {
//                 //     for j in 0..map[i].len() {
//                 //         if prevs.contains(&(i, j)) {
//                 //             print!(
//                 //                 "{}",
//                 //                 ('A'..='Z')
//                 //                     .chain('a'..='z')
//                 //                     .chain('0'..='9')
//                 //                     .chain(['/', '\\'])
//                 //                     .nth(prevs.iter().position(|x| x == &(i, j)).unwrap())
//                 //                     .unwrap()
//                 //             );
//                 //         } else if node == (i, j) {
//                 //             print!("*");
//                 //         } else {
//                 //             print!(
//                 //                 "{}",
//                 //                 match map[i][j] {
//                 //                     0 => '#',
//                 //                     15 => '.',
//                 //                     5 => '|',
//                 //                     10 => '-',
//                 //                     3 => 'F',
//                 //                     9 => '7',
//                 //                     6 => 'L',
//                 //                     12 => 'J',
//                 //                     _ => unreachable!(),
//                 //                 }
//                 //             )
//                 //         }
//                 //     }
//                 //     println!()
//                 // }
//                 // pause();

//                 continue;
//             }
//         }
//         just_started = false;
//         // pause();

//         let mut neighbors = vec![];
//         if map[node.0][node.1] & 1 == 1
//             && node.0 < map.len() - 1
//             && map[node.0 + 1][node.1] & 4 == 4
//             // && came_from
//             //     .get(&node)
//             //     .map(|x| *x != (node.0 + 1, node.1))
//             //     .unwrap_or(true)
//             && !prevs.contains(&(node.0 + 1, node.1))
//         {
//             neighbors.push((node.0 + 1, node.1));
//         }
//         if map[node.0][node.1] & 2 == 2
//             && node.1 < map[0].len() - 1
//             && map[node.0][node.1 + 1] & 8 == 8
//             // && came_from
//             //     .get(&node)
//             //     .map(|x| *x != (node.0, node.1 + 1))
//             //     .unwrap_or(true)
//             && !prevs.contains(&(node.0, node.1 + 1))
//         {
//             neighbors.push((node.0, node.1 + 1));
//         }
//         if map[node.0][node.1] & 4 == 4
//             && node.0 > 0
//             && map[node.0 - 1][node.1] & 1 == 1
//             // && came_from
//             //     .get(&node)
//             //     .map(|x| *x != (node.0 - 1, node.1))
//             //     .unwrap_or(true)
//             && !prevs.contains(&(node.0 - 1, node.1))
//         {
//             neighbors.push((node.0 - 1, node.1));
//         }
//         // if node.1 > 0 {
//         //     println!(
//         //         "{} {} {} {} {} {}",
//         //         map[node.0][node.1],
//         //         map[node.0][node.1] & 8,
//         //         map[node.0][node.1 - 1],
//         //         map[node.0][node.1 - 1] & 2,
//         //         came_from
//         //             .get(&node)
//         //             .map(|x| *x != (node.0, node.1 - 1))
//         //             .unwrap_or(true),
//         //         prevs.contains(&(node.0, node.1 - 1))
//         //     );
//         // }
//         if map[node.0][node.1] & 8 == 8
//             && node.1 > 0
//             && map[node.0][node.1 - 1] & 2 == 2
//             // && came_from
//             //     .get(&node)
//             //     .map(|x| *x != (node.0, node.1 - 1))
//             //     .unwrap_or(true)
//             && !prevs.contains(&(node.0, node.1 - 1))
//         {
//             neighbors.push((node.0, node.1 - 1));
//         }

//         // if bad_nexts.contains_key(&neighbor_prev_nodes) {
//         //     let bad = &bad_nexts[&neighbor_prev_nodes];
//         //     neighbors.retain(|x| !bad.contains(x));
//         // }
//         // println!("\tneighbors: ");
//         // neighbors.iter().for_each(|x| print!("{x:?} "));
//         // println!();
//         if neighbors.is_empty() {
//             // let mut final_path = vec![node];
//             // let mut n = node;
//             // while let Some(prev) = came_from.get(&n) {
//             //     n = *prev;
//             //     final_path.push(n);
//             // }
//             // final_path.reverse();

//             // for i in 0..map.len() {
//             //     for j in 0..map[i].len() {
//             //         if prevs.contains(&(i, j)) {
//             //             print!(
//             //                 "{}",
//             //                 ('A'..='Z')
//             //                     .chain('a'..='z')
//             //                     .chain('0'..='9')
//             //                     .chain(['/', '-'])
//             //                     .nth(prevs.iter().position(|x| x == &(i, j)).unwrap())
//             //                     .unwrap()
//             //             );
//             //         } else if node == (i, j) {
//             //             print!("*");
//             //         } else {
//             //             print!(
//             //                 "{}",
//             //                 match map[i][j] {
//             //                     0 => '#',
//             //                     15 => '.',
//             //                     5 => '|',
//             //                     10 => '-',
//             //                     3 => 'F',
//             //                     9 => '7',
//             //                     6 => 'L',
//             //                     12 => 'J',
//             //                     _ => unreachable!(),
//             //                 }
//             //             )
//             //         }
//             //     }
//             //     println!()
//             // }
//             // pause();

//             // n = node;
//             // while let Some(prev) = came_from.get(&n) {
//             //     _ = gscore.remove(&final_path.pop().unwrap());
//             //     n = *prev;
//             // }
//             continue;
//         }
//         for neighbor in neighbors {
//             let mut neighbor_prev_nodes = prevs.clone();
//             if node != start {
//                 neighbor_prev_nodes.push(node);
//             }
//             let score = neighbor_prev_nodes.len();
//             // println!(
//             //     "\t\t{neighbor:?}: prev:{} new:{score}",
//             //     gscore
//             //         .get(&(neighbor, neighbor_prev_nodes.clone()))
//             //         .copied()
//             //         .unwrap_or(0)
//             // );
//             if gscore
//                 .get(&(neighbor, neighbor_prev_nodes.clone()))
//                 .map(|x| *x >= score)
//                 .unwrap_or_default()
//             {
//                 // println!("\t\tno");
//                 continue;
//             }
//             // println!("\t\tyes");
//             // pause();

//             came_from.insert(neighbor, node);
//             gscore.insert(
//                 (neighbor, neighbor_prev_nodes.clone()),
//                 neighbor_prev_nodes.len(),
//             );
//             // if let Some(x) = explore.iter().find(|x| x.0 == neighbor) {
//             //     if x.2 < score {
//             //         explore.retain(|x| x.0 != neighbor);
//             //         explore.push(Node(neighbor, neighbor_prev_nodes, score));
//             //     }
//             // } else {
//             explore.push(Node(neighbor, neighbor_prev_nodes, score));
//             // }
//         }
//     }

//     None
// }

fn check_two_points_connected(map: &[Vec<u8>], a: (usize, usize), b: (usize, usize)) -> bool {
    let delta = (a.0 as isize - b.0 as isize, a.1 as isize - b.1 as isize);
    if delta.0.abs() != 1 && delta.1.abs() != 1 || delta.0.abs() == 1 && delta.1.abs() == 1 {
        return false;
    }

    if delta.0 == 1 {
        map[a.0][a.1] & 4 == 4 && map[b.0][b.1] & 1 == 1
    } else if delta.0 == -1 {
        map[a.0][a.1] & 1 == 1 && map[b.0][b.1] & 4 == 4
    } else if delta.1 == 1 {
        map[a.0][a.1] & 8 == 8 && map[b.0][b.1] & 2 == 2
    } else if delta.1 == -1 {
        map[a.0][a.1] & 2 == 2 && map[b.0][b.1] & 8 == 8
    } else {
        false
    }
}
fn hamiltonian_path(map: &[Vec<u8>], points: &[(usize, usize)]) -> Option<Vec<(usize, usize)>> {
    let n = points.len();
    let mut path = vec![(0, 0); n];
    let mut visited = vec![false; n];
    path[0] = points[0];
    visited[0] = true;
    let mut max_pos = 0;

    fn solve(
        pos: usize,
        map: &[Vec<u8>],
        points: &[(usize, usize)],
        path: &mut Vec<(usize, usize)>,
        visited: &mut Vec<bool>,
        max_pos: &mut usize,
    ) -> bool {
        let n = points.len();
        if pos > *max_pos {
            *max_pos = pos;
            println!("{pos}/{n}");
        }

        if pos == n {
            return true;
        }
        for delta in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let v = (
                path[pos - 1].0 as isize + delta.0,
                path[pos - 1].1 as isize + delta.1,
            );
            if v.0 < 0
                || v.0 >= map.len() as isize
                || v.1 < 0
                || v.1 >= map[0].len() as isize
                || !points.contains(&(v.0 as usize, v.1 as usize))
            {
                continue;
            }
            let v = (v.0 as usize, v.1 as usize);
            let v_id = points.iter().position(|x| *x == v).unwrap();
            if !visited[v_id] && check_two_points_connected(map, path[pos - 1], v) {
                path[pos] = v;
                visited[v_id] = true;
                if solve(pos + 1, map, points, path, visited, max_pos) {
                    return true;
                }
                visited[v_id] = false;
            }
        }
        false
    }

    if solve(1, map, points, &mut path, &mut visited, &mut max_pos) {
        Some(path)
    } else {
        None
    }
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();

    let mut map: Vec<Vec<u8>> = input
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

        println!("=");
        let mut possibilities = 1;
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
                for i in 0..16u8 {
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
                println!("{}", possible.len());
                possibilities *= possible.len();
                if possible.len() == 1 {
                    map[i][j] = possible.pop().unwrap();
                    // println!("{}", map[i][j]);
                    exit = false;
                }
            }
        }

        if exit {
            println!("{possibilities}");
            panic!("{possibilities}");
            break;
        }
    }
    // let to_char = |i: u8| -> char {
    //     match i {
    //         0 => '#',
    //         15 => '.',
    //         5 => '|',
    //         10 => '-',
    //         3 => 'F',
    //         9 => '7',
    //         6 => 'L',
    //         12 => 'J',
    //         _ => unreachable!(),
    //     }
    // };
    // map.iter().for_each(|x| {
    //     x.iter().for_each(|y| print!("{}", to_char(*y)));
    //     println!()
    // });

    // let path = a_star(&map, (0, 0)).unwrap();
    // for i in 0..path.len() {
    //     let prev = if i == 0 { path.len() - 1 } else { i - 1 };
    //     let next = if i == path.len() - 1 { 0 } else { i + 1 };
    //     let prev_delta = (
    //         path[i].0 as isize - path[prev].0 as isize,
    //         path[i].1 as isize - path[prev].1 as isize,
    //     );
    //     let next_delta = (
    //         path[next].0 as isize - path[i].0 as isize,
    //         path[next].1 as isize - path[i].1 as isize,
    //     );

    //     let mut mask = 0;
    //     if prev_delta.0 == 1 {
    //         mask |= 4;
    //     } else if prev_delta.0 == -1 {
    //         mask |= 1;
    //     } else if prev_delta.1 == 1 {
    //         mask |= 8;
    //     } else if prev_delta.1 == -1 {
    //         mask |= 2;
    //     }
    //     if next_delta.0 == 1 {
    //         mask |= 1;
    //     } else if next_delta.0 == -1 {
    //         mask |= 4;
    //     } else if next_delta.1 == 1 {
    //         mask |= 2;
    //     } else if next_delta.1 == -1 {
    //         mask |= 8;
    //     }

    //     map[path[i].0][path[i].1] = mask;
    // }
    // println!();
    let path = hamiltonian_path(
        &map,
        map.iter()
            .enumerate()
            .flat_map(|(i, x)| {
                x.iter()
                    .enumerate()
                    .filter_map(|(j, y)| if *y != 0 { Some((i, j)) } else { None })
                    .collect_vec()
            })
            .collect_vec()
            .as_slice(),
    )
    .unwrap();
    for c in 0..path.len() {
        let prev = if c == 0 { path.len() - 1 } else { c - 1 };
        let next = if c == path.len() - 1 { 0 } else { c + 1 };

        // let prev_delta = (i as isize - prev_i as isize, j as isize - prev_j as isize);
        // let next_delta = (next_i as isize - i as isize, next_j as isize - j as isize);
        let prev_delta = (
            path[c].0 as isize - path[prev].0 as isize,
            path[c].1 as isize - path[prev].1 as isize,
        );
        let next_delta = (
            path[next].0 as isize - path[c].0 as isize,
            path[next].1 as isize - path[c].1 as isize,
        );

        let mut mask = 0;
        if prev_delta.0 == 1 {
            mask |= 4;
        } else if prev_delta.0 == -1 {
            mask |= 1;
        } else if prev_delta.1 == 1 {
            mask |= 8;
        } else if prev_delta.1 == -1 {
            mask |= 2;
        }
        if next_delta.0 == 1 {
            mask |= 1;
        } else if next_delta.0 == -1 {
            mask |= 4;
        } else if next_delta.1 == 1 {
            mask |= 2;
        } else if next_delta.1 == -1 {
            mask |= 8;
        }

        map[path[c].0][path[c].1] = mask;
    }

    let i32_to_char = |i: u8| -> char {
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
    let trace_price = |i: u8| -> usize {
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
