use std::{collections::HashMap, fs, path, process::id};

use itertools::{Either, Itertools};

pub fn dijkstra(
    map: &[Vec<bool>],
    start: (usize, usize),
    target: (usize, usize),
) -> Option<Vec<(usize, usize)>> {
    let mut dist = HashMap::new();
    let mut prev = HashMap::new();
    let mut q = vec![start];
    for v in map
        .iter()
        .enumerate()
        .flat_map(|(i, x)| {
            x.iter()
                .enumerate()
                .filter_map(move |(j, y)| if *y { Some((i, j)) } else { None })
        })
        .collect_vec()
    {
        dist.insert(v, usize::MAX);
    }
    dist.insert(start, 0);

    while !q.is_empty() {
        let (i, _) = q.iter().enumerate().min_by_key(|(_, x)| dist[*x]).unwrap();
        let u = q.remove(i);
        if u == target {
            break;
        }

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
                q.push(v);
            }
        }
    }

    let mut u = target;
    let mut path = vec![u];
    while let Some(prev) = prev.get(&u) {
        u = *prev;
        path.push(u);
    }

    if *path.last().unwrap() == start {
        Some(path)
    } else {
        None
    }
}

pub fn recurse_dijkstra(
    map: &[Vec<char>],
    depth: usize,
    connections: &HashMap<(char, usize), HashMap<(usize, usize), Option<usize>>>,
    starts: Vec<((usize, usize), usize)>,
    target: ((usize, usize), usize),
) -> Option<usize> {
    let mut dist: HashMap<((usize, usize), usize), usize> = HashMap::new();
    let mut prev: HashMap<((usize, usize), usize), ((usize, usize), usize)> = HashMap::new();
    let mut q = starts.clone();
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            for d in 0..4 {
                dist.insert(((i, j), d), usize::MAX);
            }
        }
    }
    dist.extend(starts.into_iter().map(|x| (x, 0)));

    let mut end = None;
    while !q.is_empty() {
        let (i, _) = q.iter().enumerate().min_by_key(|(_, x)| dist[*x]).unwrap();
        let (u, dir) = q.remove(i);
        if ((target.0.0 != usize::MAX && u.0 == target.0.0)
            || (target.0.1 != usize::MAX && u.1 == target.0.1))
            && dir == target.1
        {
            end = Some((u, dir));
            break;
        }
        // if u.1 == map[0].len() - 1 && dir == 1 {
        // }

        let opposite = |i| match i {
            0 => 2,
            1 => 3,
            2 => 0,
            3 => 1,
            _ => unreachable!(),
        };

        let room = map[u.0][u.1];
        let connections = &connections[&(room, depth)];
        // let prev_dir = if let Some((u, d)) = prev.get(&(u, dir)) {
        //     opposite(*d)
        // } else {
        //     1
        // };
        let mut neighbors = vec![];
        let conn = (0, dir);
        if dir != 0 && connections.contains_key(&conn) && connections[&conn].is_some() {
            if u.0 < map.len() - 1 {
                neighbors.push(((u.0 + 1, u.1), Either::Left(opposite(0))));
            } else {
                neighbors.push(((u.0, u.1), Either::Right(0)));
            }
        }
        let conn = [1, dir].into_iter().sorted().collect_tuple().unwrap();
        if dir != 1 && connections.contains_key(&conn) && connections[&conn].is_some() {
            if u.1 < map[0].len() - 1 {
                neighbors.push(((u.0, u.1 + 1), Either::Left(opposite(1))));
            } else {
                neighbors.push(((u.0, u.1), Either::Right(1)));
            }
        }
        let conn = [dir, 2].into_iter().sorted().collect_tuple().unwrap();
        if dir != 2 && connections.contains_key(&conn) && connections[&conn].is_some() {
            if u.0 > 0 {
                neighbors.push(((u.0 - 1, u.1), Either::Left(opposite(2))));
            } else {
                neighbors.push(((u.0, u.1), Either::Right(2)));
            }
        }
        let conn = (dir, 3);
        if dir != 3 && connections.contains_key(&conn) && connections[&conn].is_some() {
            if u.1 > 0 {
                neighbors.push(((u.0, u.1 - 1), Either::Left(opposite(3))));
            } else {
                neighbors.push(((u.0, u.1), Either::Right(3)));
            }
        }

        for v in neighbors {
            let next_dir = match v.1 {
                Either::Left(n) => opposite(n),
                Either::Right(n) => n,
            };
            let alt = dist[&(u, dir)]
                + connections[&([dir, next_dir]
                    .into_iter()
                    .sorted()
                    .collect_tuple()
                    .unwrap())]
                    .unwrap();

            let v = (
                v.0,
                match v.1 {
                    Either::Left(n) | Either::Right(n) => n,
                },
            );
            if alt < dist[&v] {
                dist.insert(v, alt);
                prev.insert(v, (u, dir));
                q.push(v);
            }
        }
    }

    end.map(|x| dist[&x])
    // if let Some(u) = end {
    //     // let mut path = vec![u];
    //     // while let Some(prev) = prev.get(&u) {
    //     //     u = *prev;
    //     //     path.push(u);
    //     // }

    //     // Some(path)
    //     Some(dist[&u])
    // } else {
    //     None
    // }
}

fn recurse(
    depth: usize,
    room: char,
    rooms: &HashMap<char, (Vec<Vec<char>>, Vec<Vec<bool>>)>,
    rooms_connections: &mut HashMap<(char, usize), HashMap<(usize, usize), Option<usize>>>,
) {
    if rooms_connections.contains_key(&(room, depth)) {
        return;
    }

    let map = &rooms[&room].0;
    for room in map.iter().flatten().sorted().dedup() {
        recurse(depth - 1, *room, rooms, rooms_connections);
    }

    rooms_connections.insert((room, depth), HashMap::new());
    for (start, end) in (0..4)
        .combinations(2)
        .map(|x| x.into_iter().collect_tuple().unwrap())
    {
        let starts = match start {
            0 => (0..map[0].len())
                .map(|x| ((map.len() - 1, x), 0))
                .collect_vec(),
            1 => (0..map[0].len())
                .map(|x| ((x, map[0].len() - 1), 1))
                .collect_vec(),
            2 => (0..map[0].len()).map(|x| ((0, x), 2)).collect_vec(),
            3 => (0..map[0].len()).map(|x| ((x, 0), 3)).collect_vec(),
            _ => unreachable!(),
        };
        let target = match end {
            0 => ((map.len() - 1, usize::MAX), 0),
            1 => ((usize::MAX, map[0].len() - 1), 1),
            2 => ((0, usize::MAX), 2),
            3 => ((usize::MAX, 0), 3),
            _ => unreachable!(),
        };
        let value = recurse_dijkstra(
            &rooms[&room].0,
            depth - 1,
            rooms_connections,
            starts,
            target,
        );
        rooms_connections
            .get_mut(&(room, depth))
            .unwrap()
            .insert((start, end), value);
    }
}

pub fn part_one() {
    let input = fs::read_to_string("./src/input").unwrap();
    let mut rooms: HashMap<char, (Vec<Vec<char>>, Vec<Vec<bool>>)> = HashMap::new();
    let mut rooms_connections: HashMap<(char, usize), HashMap<(usize, usize), Option<usize>>> =
        HashMap::new();
    for room in input.split("Room ").skip(1) {
        let mut parts = room.split("\n\n");
        let ident = parts
            .next()
            .unwrap()
            .strip_circumfix("\"", "\":")
            .unwrap()
            .chars()
            .next()
            .unwrap();

        let rec = parts
            .next()
            .unwrap()
            .lines()
            .map(|x| x.chars().collect_vec())
            .collect_vec();
        let mund = parts
            .next()
            .unwrap()
            .lines()
            .map(|x| x.chars().map(|y| y != '#').collect_vec())
            .collect_vec();

        let left_entrance = mund
            .iter()
            .enumerate()
            .find_map(|(i, x)| {
                if x.starts_with(&[true]) {
                    Some((i, 0))
                } else {
                    None
                }
            })
            .unwrap();
        let right_entrance = mund
            .iter()
            .enumerate()
            .find_map(|(i, x)| {
                if x.ends_with(&[true]) {
                    Some((i, mund[0].len() - 1))
                } else {
                    None
                }
            })
            .unwrap();
        let top_entrance = mund[0]
            .iter()
            .enumerate()
            .find_map(|(j, x)| if *x { Some((0, j)) } else { None })
            .unwrap();
        let bottom_entrance = mund[mund.len() - 1]
            .iter()
            .enumerate()
            .find_map(|(j, x)| if *x { Some((mund.len() - 1, j)) } else { None })
            .unwrap();
        let entrances = [bottom_entrance, right_entrance, top_entrance, left_entrance];

        let mut paths = HashMap::new();
        for (start, target) in (0..4)
            .combinations(2)
            .map(|x| x.into_iter().collect_tuple().unwrap())
        {
            paths.insert(
                (start, target),
                dijkstra(&mund, entrances[start], entrances[target]).map(|x| x.len()),
            );
        }

        rooms.insert(ident, (rec, mund));
        rooms_connections.insert((ident, 0), paths);
    }

    // for room in rooms.keys() {
    //     println!("{room:?}\n");
    //     rooms[room].0.iter().for_each(|x| {
    //         x.iter().for_each(|y| print!("{y}"));
    //         println!()
    //     });
    //     println!();
    //     rooms[room].1.iter().for_each(|x| {
    //         x.iter()
    //             .for_each(|y| print!("{}", if *y { '.' } else { '#' }));
    //         println!()
    //     });
    //     println!();
    //     for path in rooms_connections[&(*room, 0)].keys() {
    //         println!("{path:?}: {:?}", rooms_connections[&(*room, 0)][path])
    //     }
    //     println!("==")
    // }
    recurse(9, 'T', &rooms, &mut rooms_connections);
    println!(
        "{:?}",
        rooms_connections[&('T', 9)]
            .get(&(1, 3))
            .map(|x| x.map(|y| y - 1))
    )
}

pub fn part_two() {
    let input = fs::read_to_string("./src/input").unwrap();
}
