#[allow(unused)]
use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
    fs,
};

type Region = (Vec<Vec<char>>, Vec<(i32, i32)>, Vec<(i32, i32)>);

fn part1(input: &str) -> impl Display {
    let regions = parse(input);
    let mut ans: i128 = 1;
    for (grid, robot_pos, shelters) in regions {
        ans *= visit(grid, robot_pos, shelters) as i128;
    }
    ans
}

fn part2(input: &str) -> impl Display {
    let regions = parse(input);
    let mut ans: i128 = 1;
    for (grid, robot_pos, shelters) in regions {
        let result = broadcast(grid, robot_pos, shelters) as i128;
        println!("result: {}", result);
        ans *= result;
    }
    ans
}

struct State {
    pos: Vec<(i32, i32)>,
    depth: i32,
}

fn broadcast(grid: Vec<Vec<char>>, robot_pos: Vec<(i32, i32)>, shelters: Vec<(i32, i32)>) -> i32 {
    let shelter_set: HashSet<(i32, i32)> = shelters.into_iter().collect();
    let mut queue: VecDeque<State> = VecDeque::new();
    let mut visited: HashSet<Vec<(i32, i32)>> = HashSet::new();
    visited.insert(robot_pos.clone());

    let (max_x, max_y) = (grid.len() as i32, grid[0].len() as i32);
    queue.push_back(State {
        pos: robot_pos,
        depth: 0,
    });

    while let Some(cur_state) = queue.pop_front() {
        // if all robot already in shelter, return immediately
        if cur_state.pos.iter().all(|p| shelter_set.contains(p)) {
            return cur_state.depth;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next_bot_pos: Vec<(i32, i32)> = cur_state
                .pos
                .iter()
                .map(|(x, y)| {
                    if x + dx < 0 || x + dx >= max_x || y + dy < 0 || y + dy >= max_y {
                        return (*x, *y);
                    }

                    if grid[(x + dx) as usize][(y + dy) as usize] == '#' {
                        (*x, *y)
                    } else {
                        (x + dx, y + dy)
                    }
                })
                .collect();
            if !visited.insert(next_bot_pos.clone()) {
                continue;
            }
            queue.push_back(State {
                pos: next_bot_pos,
                depth: cur_state.depth + 1,
            });
        }
    }

    0
}

fn visit(grid: Vec<Vec<char>>, robot_pos: Vec<(i32, i32)>, shelters: Vec<(i32, i32)>) -> i32 {
    let rows = grid.len() as i32;
    let shelter_set: HashSet<(i32, i32)> = shelters.into_iter().collect();
    let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut total = 0;

    for (sr, sc) in robot_pos {
        let mut queue = VecDeque::new();
        let mut visited: Vec<Vec<bool>> = grid.iter().map(|row| vec![false; row.len()]).collect();
        queue.push_back((sr, sc, 0));
        visited[sr as usize][sc as usize] = true;

        while let Some((r, c, dist)) = queue.pop_front() {
            if shelter_set.contains(&(r, c)) {
                total += dist;
                break;
            }

            for (dr, dc) in dirs {
                let (nr, nc) = (r + dr, c + dc);
                if nr >= 0
                    && nr < rows
                    && nc >= 0
                    && nc < grid[nr as usize].len() as i32
                    && !visited[nr as usize][nc as usize]
                    && grid[nr as usize][nc as usize] != '#'
                {
                    visited[nr as usize][nc as usize] = true;
                    queue.push_back((nr, nc, dist + 1));
                }
            }
        }
    }

    total
}

fn parse(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();
    let mut grid: Vec<Vec<char>> = Vec::new();
    let mut robot_pos: Vec<(i32, i32)> = Vec::new();
    let mut shelters: Vec<(i32, i32)> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !grid.is_empty() {
                regions.push((
                    std::mem::take(&mut grid),
                    std::mem::take(&mut robot_pos),
                    std::mem::take(&mut shelters),
                ));
            }
            continue;
        }

        let r = grid.len() as i32;
        let row: Vec<char> = line
            .chars()
            .enumerate()
            .map(|(c, ch)| match ch {
                '@' => {
                    robot_pos.push((r, c as i32));
                    '.'
                }
                'S' => {
                    shelters.push((r, c as i32));
                    ch
                }
                _ => ch,
            })
            .collect();
        grid.push(row);
    }

    if !grid.is_empty() {
        regions.push((grid, robot_pos, shelters));
    }

    regions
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
