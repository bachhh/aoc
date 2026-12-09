use std::collections::{HashMap, HashSet, VecDeque, hash_set};
use std::fmt::format;
use std::hash::Hash;
#[allow(unused)]
use std::{fmt::Display, fs};

fn part1(input: &str) -> impl Display {
    let mut edge: HashMap<i32, HashSet<i32>> = HashMap::new();
    for l in input.lines() {
        let conns = parse_input(l);
        for (from, to) in conns {
            edge.entry(from).or_default().insert(to);
            edge.entry(to).or_default().insert(from);
        }
    }

    let mut bfs_result: HashMap<i32, i32> = HashMap::new();
    for (node, _) in edge.iter() {
        bfs_result.insert(*node, 99999);
    }

    let corners: Vec<i32> = edge
        .iter()
        .filter(|(_, edge)| edge.len() == 2)
        .map(|(node, _)| *node)
        .collect();

    for node in corners {
        bfs(node, &mut bfs_result, &edge);
    }

    let max_node = bfs_result
        .iter()
        .max_by(|(_, dist1), (_, dist2)| dist1.cmp(dist2))
        .unwrap();

    *max_node.0
}

fn bfs(start: i32, bfs_result: &mut HashMap<i32, i32>, edge: &HashMap<i32, HashSet<i32>>) {
    let mut queue = VecDeque::<i32>::new();
    queue.push_back(start);
    *bfs_result.get_mut(&start).unwrap() = 0;
    while let Some(current) = queue.pop_front() {
        let current_dist = *bfs_result.get(&current).unwrap();
        let neighbors = edge.get(&current).unwrap();
        for &neighbor in neighbors {
            let next_dist = current_dist + 1;

            match bfs_result.get_mut(&neighbor) {
                Some(existing_dist) => {
                    if *existing_dist > next_dist {
                        *existing_dist = next_dist;
                        queue.push_back(neighbor);
                    }
                }
                None => {
                    bfs_result.insert(neighbor, next_dist);
                    queue.push_back(neighbor);
                }
            }
        }
    }
}

fn part2(input: &str, target: i32, anchors: [(i32, i32, i32); 3]) -> impl Display {
    let mut edge: HashMap<i32, HashSet<i32>> = HashMap::new();
    for l in input.lines() {
        let conns = parse_input(l);
        for (from, to) in conns {
            edge.entry(from).or_default().insert(to);
            edge.entry(to).or_default().insert(from);
        }
    }

    let corners: Vec<i32> = edge
        .iter()
        .filter(|(_, edge)| edge.len() == 2)
        .map(|(node, _)| *node)
        .collect();

    let a = corners[0];
    let b = corners[1];
    let c = corners[2];
    let d = corners[3];

    let mut possible_corners: Vec<Vec<(i32, i32, i32)>> = Vec::new();
    for node in corners.iter() {
        let possible_pos = anchors
            .map(|anchor| possible_positions_from_anchor(*node, anchor, &edge))
            .into_iter()
            .reduce(|mut acc, set| {
                acc.retain(|item| set.contains(item));
                acc
            })
            .unwrap();

        // println!("{}: {:?}", node, possible_pos);
        possible_corners.push(possible_pos.iter().map(|(x, y)| (*node, *x, *y)).collect());
    }
    // let zip =
    let a_pos: Vec<(i32, i32, i32)> = anchors
        .map(|anchor| possible_positions_from_anchor(a, anchor, &edge))
        .into_iter()
        .reduce(|mut acc, set| {
            acc.retain(|item| set.contains(item));
            acc
        })
        .unwrap()
        .into_iter()
        .map(|(x, y)| (a, x, y))
        .collect();

    let b_pos: Vec<(i32, i32, i32)> = anchors
        .map(|anchor| possible_positions_from_anchor(b, anchor, &edge))
        .into_iter()
        .reduce(|mut acc, set| {
            acc.retain(|item| set.contains(item));
            acc
        })
        .unwrap()
        .into_iter()
        .map(|(x, y)| (b, x, y))
        .collect();

    let c_pos: Vec<(i32, i32, i32)> = anchors
        .map(|anchor| possible_positions_from_anchor(c, anchor, &edge))
        .into_iter()
        .reduce(|mut acc, set| {
            acc.retain(|item| set.contains(item));
            acc
        })
        .unwrap()
        .into_iter()
        .map(|(x, y)| (c, x, y))
        .collect();

    let d_pos: Vec<(i32, i32, i32)> = anchors
        .map(|anchor| possible_positions_from_anchor(d, anchor, &edge))
        .into_iter()
        .reduce(|mut acc, set| {
            acc.retain(|item| set.contains(item));
            acc
        })
        .unwrap()
        .into_iter()
        .map(|(x, y)| (d, x, y))
        .collect();

    for a_p in a_pos.iter() {
        for b_p in b_pos.iter() {
            for c_p in c_pos.iter() {
                for d_p in d_pos.iter() {
                    let a_ring = manhattan_ring(a_p.1, a_p.2, dist_to(target, a_p.0, &edge));
                    let b_ring = manhattan_ring(b_p.1, b_p.2, dist_to(target, b_p.0, &edge));
                    let c_ring = manhattan_ring(c_p.1, c_p.2, dist_to(target, c_p.0, &edge));
                    let d_ring = manhattan_ring(d_p.1, d_p.2, dist_to(target, d_p.0, &edge));

                    let common: Vec<(i32, i32)> = a_ring
                        .into_iter()
                        .filter(|x| b_ring.contains(x) && c_ring.contains(x) && d_ring.contains(x))
                        .collect();
                    if !common.is_empty() {
                        println!("{:?}", common);
                        break;
                    }
                }
            }
        }
    }

    "not found".to_string()
}

fn dist_to(from: i32, to: i32, edge: &HashMap<i32, HashSet<i32>>) -> i32 {
    let mut weight: HashMap<i32, i32> = edge.keys().map(|k| (*k, 99999)).collect();
    bfs(from, &mut weight, edge);
    weight[&to]
}

fn possible_positions_from_anchor(
    target: i32,
    anchor: (i32, i32, i32), // id, x, y
    edge: &HashMap<i32, HashSet<i32>>,
) -> HashSet<(i32, i32)> {
    // bfs from target, get distance d to all anchor point.
    // from each anchor point, draw a manhattan circle (romboid) with distance d, we have a list of
    // candidates point for each anchor
    let (id, x, y) = anchor;
    let dist_to_anchor = dist_to(target, id, edge);
    let possible: HashSet<(i32, i32)> = HashSet::from_iter(manhattan_ring(x, y, dist_to_anchor));
    possible
}

fn manhattan_ring(x: i32, y: i32, d: i32) -> Vec<(i32, i32)> {
    if d == 0 {
        return vec![(x, y)];
    }
    let mut out = Vec::with_capacity((4 * d) as usize);
    for dx in -d..=d {
        let dy = d - dx.abs();
        out.push((x + dx, y + dy));
        if dy != 0 {
            out.push((x + dx, y - dy));
        }
    }
    out
}

fn parse_input(ins: &str) -> Vec<(i32, i32)> {
    let mut result: Vec<(i32, i32)> = vec![];
    if let Some((from, tos)) = ins.split_once("-") {
        for to in tos.split(",") {
            result.push((from.parse().unwrap(), to.parse().unwrap()));
        }
    }
    result
}

// Input files for each part, first one that exists and isn't empty wins:
// part 2 falls back to part 1's files when it has no example or input of its own.
const PART1_EXAMPLE: &[&str] = &["example.txt"];
const PART1_INPUT: &[&str] = &["input1.txt"];
const PART2_EXAMPLE: &[&str] = &["example2.txt", "example.txt"];
const PART2_INPUT: &[&str] = &["input2.txt", "input1.txt"];

/// Contents of the first of `files` (in this day's folder) that exists and isn't blank.
fn read_input(files: &[&str]) -> Option<String> {
    files.iter().find_map(|name| {
        let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
        fs::read_to_string(path)
            .ok()
            .filter(|s| !s.trim().is_empty())
    })
}

fn show(label: &str, files: &[&str], solve: impl Fn(&str) -> String) {
    match read_input(files) {
        Some(input) => println!("{label}: {}", solve(&input)),
        None => println!("{label}: skipped ({} missing or empty)", files.join(", ")),
    }
}

fn main() {
    show("part1 example", PART1_EXAMPLE, |s| part1(s).to_string());
    show("part1 output", PART1_INPUT, |s| part1(s).to_string());
    show("part2 example", PART2_EXAMPLE, |s| {
        part2(s, 7, [(1, 11, 20), (2, 10, 22), (3, 12, 20)]).to_string()
    });
    show("part2 output", PART2_INPUT, |s| {
        part2(s, 2026, [(1, 47, 30), (2, 29, 59), (3, 56, 35)]).to_string()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected answers for the example in the puzzle text (fill in from the puzzle).
    const EXAMPLE1: &str = "0";
    const EXAMPLE2: &str = "0";

    #[test]
    fn example1() {
        let input = read_input(PART1_EXAMPLE).expect("example.txt missing or empty");
        assert_eq!(part1(&input).to_string(), EXAMPLE1);
    }
}
