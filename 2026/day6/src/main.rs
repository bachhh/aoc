use std::collections::{HashMap, HashSet, VecDeque};
use std::default;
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
    let corners: Vec<i32> = edge
        .iter()
        .filter(|(_, edge)| edge.len() == 2)
        .map(|(node, _)| *node)
        .collect();

    corners.iter().for_each(|node| {
        bfs_result.insert(*node, 0);
    });
    for node in corners {
        bfs(node, &mut bfs_result, &edge);
    }

    let max_node = bfs_result
        .iter()
        .max_by(|(_, dist1), (_, dist2)| dist1.cmp(dist2))
        .unwrap();
    println!("{:?}", max_node);
    0
}

fn bfs(node: i32, bfs_result: &mut HashMap<i32, i32>, edge: &HashMap<i32, HashSet<i32>>) {
    let mut queue = VecDeque::<i32>::new();
    queue.push_back(node);
    while let Some(current) = queue.pop_front() {
        let current_dist = *bfs_result.get(&current).unwrap_or(&99999);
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

fn part2(input: &str) -> impl Display {
    let _ = input;
    0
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
    show("part2 example", PART2_EXAMPLE, |s| part2(s).to_string());
    show("part2 output", PART2_INPUT, |s| part2(s).to_string());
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

    // If part 2 has its own example, save it as example2.txt; otherwise example.txt is used.
    #[test]
    fn example2() {
        let input =
            read_input(PART2_EXAMPLE).expect("example2.txt and example.txt missing or empty");
        assert_eq!(part2(&input).to_string(), EXAMPLE2);
    }
}
