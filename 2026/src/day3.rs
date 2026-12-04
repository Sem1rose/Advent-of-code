use std::{collections::HashSet, fs};

use itertools::Itertools;

pub fn part_one() {
    let map = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| x.chars().map(|y| y == '#').collect_vec())
        .collect_vec();
    let tree_indices = map
        .iter()
        .map(|x| {
            x.iter()
                .enumerate()
                .filter_map(|(i, &y)| if y { Some(i) } else { None })
                .collect_vec()
        })
        .collect_vec();

    let mut num_squares = 0;
    for i in 0..(map.len() - 1) {
        for j in 0..tree_indices[i].len() {
            if tree_indices[i][j] == map[i].len() - 1 {
                continue;
            }
            for k in (j + 1)..tree_indices[i].len() {
                let side_length = tree_indices[i][k] - tree_indices[i][j];
                if i + side_length >= map.len() {
                    break;
                }
                if map[i + side_length][tree_indices[i][j]]
                    && map[i + side_length][tree_indices[i][k]]
                {
                    num_squares += 1;
                }
            }
        }
    }

    println!("{num_squares}");
}

pub fn part_two() {
    let map = fs::read_to_string("./src/input")
        .unwrap()
        .lines()
        .map(|x| x.chars().map(|y| y == '#').collect_vec())
        .collect_vec();
    let tree_indices = map
        .iter()
        .map(|x| {
            x.iter()
                .enumerate()
                .filter_map(|(i, &y)| if y { Some(i) } else { None })
                .collect_vec()
        })
        .collect_vec();

    // resorted to using a hashset because i ain't that smart to filter out duplicates
    let mut hash_set = HashSet::new();
    for i in 0..(map.len() - 1) {
        for j in 0..tree_indices[i].len() {
            for angle in ((map[i].len() as isize / -2)..(map[i].len() as isize / 2)).rev() {
                let abs_angle = angle.unsigned_abs();
                if tree_indices[i][j] == map[i].len() - 1
                    || (angle > 0 && (i >= map.len() - abs_angle || tree_indices[i][j] < abs_angle))
                    || (angle < 0 && i < abs_angle)
                {
                    continue;
                }
                let rotated_row = (i as isize + angle).unsigned_abs();
                for k in 0..tree_indices[rotated_row].len() {
                    if tree_indices[rotated_row][k] <= tree_indices[i][j] {
                        continue;
                    }
                    let side_length = tree_indices[rotated_row][k] - tree_indices[i][j];
                    if i + side_length >= map.len() - angle.max(0) as usize
                        || (angle < 0
                            && tree_indices[i][j] + side_length
                                >= map[0].len() - angle.unsigned_abs())
                    {
                        break;
                    }
                    if map[i + side_length][(tree_indices[i][j] as isize - angle) as usize]
                        && map[rotated_row + side_length]
                            [(tree_indices[rotated_row][k] as isize - angle) as usize]
                    {
                        // may god forgive me
                        hash_set.insert(
                            [
                                (i, tree_indices[i][j]),
                                (rotated_row, tree_indices[rotated_row][k]),
                                (
                                    i + side_length,
                                    (tree_indices[i][j] as isize - angle) as usize,
                                ),
                                (
                                    rotated_row + side_length,
                                    (tree_indices[rotated_row][k] as isize - angle) as usize,
                                ),
                            ]
                            .into_iter()
                            .sorted_by_key(|x| x.0 * map[0].len() + x.1)
                            .collect_vec(),
                        );
                    }
                }
            }
        }
    }

    println!("{}", hash_set.len());
}
