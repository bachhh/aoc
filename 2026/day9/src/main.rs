use std::collections::HashMap;
#[allow(unused)]
use std::{fmt::Display, fs};

use self::Kind::Free;

/// Grid of characters, `grid[row][col]`. Skips blank lines and trailing `\r`/spaces.
fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim_end().chars().collect())
        .collect()
}

fn print_grid(grid: &[Vec<char>]) {
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }
    println!();
}

fn score(grid: &[Vec<char>]) -> u64 {
    let mut total = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let base = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            total += base * ((y as u64 + 1) + x as u64 * 1000);
        }
    }
    total
}

fn part1(input: &str) -> impl Display {
    let mut grid = parse_grid(input);
    let (last_row, last_col) = (grid.len() - 1, grid[0].len() - 1);
    if grid[0][0] == '.' {
        grid[0][0] = 'F';
    }
    if grid[last_row][0] == '.' {
        grid[last_row][0] = 'L';
    }
    if grid[0][last_col] == '.' {
        grid[0][last_col] = '7';
    }
    if grid[last_row][last_col] == '.' {
        grid[last_row][last_col] = 'J';
    }

    deduce(&mut grid);

    print_grid(&grid);
    score(&grid)
}

fn deduce(grid: &mut [Vec<char>]) {
    loop {
        let mut new = false;
        let (row, col) = (grid.len(), grid[0].len());
        for i in 0..row {
            for j in 0..col {
                if !matches!(grid[i][j], '.') {
                    continue;
                }

                let up = if i > 0 { grid[i - 1][j] } else { '#' };
                let down = if i + 1 < row { grid[i + 1][j] } else { '#' };
                let left = if j > 0 { grid[i][j - 1] } else { '#' };
                let right = if j + 1 < col { grid[i][j + 1] } else { '#' };

                let confirmed = [
                    matches!(up, 'F' | '7' | '|'),
                    matches!(down, 'J' | 'L' | '|'),
                    matches!(left, 'F' | 'L' | '-'),
                    matches!(right, '7' | 'J' | '-'),
                ];

                let maybe = [
                    confirmed[0] || up == '.',
                    confirmed[1] || down == '.',
                    confirmed[2] || left == '.',
                    confirmed[3] || right == '.',
                ];

                let count = |d: [bool; 4]| d.iter().filter(|&&b| b).count();

                // cells are connected if 2 confirmed neighbors, or 1 confirmed + 1 maybe
                let dirs = if count(confirmed) == 2 {
                    confirmed
                } else if count(maybe) == 2 {
                    maybe
                } else {
                    continue;
                };

                // [up, down, left, right]
                let shape = match dirs {
                    [true, true, false, false] => '|',
                    [true, false, false, true] => 'L',
                    [true, false, true, false] => 'J',
                    [false, false, true, true] => '-',
                    [false, true, true, false] => '7',
                    [false, true, false, true] => 'F',
                    _ => continue,
                };

                grid[i][j] = shape;
                new = true;
            }
        }

        if !new {
            break;
        }
    }
}

fn part2(input: &str) -> impl Display {
    let mut grid = parse_grid(input);
    let (last_row, last_col) = (grid.len() - 1, grid[0].len() - 1);
    if grid[0][0] == '.' {
        grid[0][0] = 'F';
    }
    if grid[last_row][0] == '.' {
        grid[last_row][0] = 'L';
    }
    if grid[0][last_col] == '.' {
        grid[0][last_col] = '7';
    }
    if grid[last_row][last_col] == '.' {
        grid[last_row][last_col] = 'J';
    }
    deduce(&mut grid);

    let (row, col) = (grid.len(), grid[0].len());
    for i in 0..row {
        for j in 0..col {
            if grid[i][j] == '.'
                && let Some(result) = visit(i, j, &mut grid, &HashMap::new())
            {
                for ((r, c), ch) in result {
                    grid[r][c] = ch;
                }
            }
        }
    }

    print_grid(&grid);
    score(&grid)
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Connect,
    Block,
    Free,
}

#[derive(Debug, Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

fn visit(
    i: usize,
    j: usize,
    grid: &mut [Vec<char>],
    result: &HashMap<(usize, usize), char>,
) -> Option<HashMap<(usize, usize), char>> {
    let mut result = result.clone();
    let (row, col) = (grid.len(), grid[0].len());
    let mut new_grid = grid.to_vec();
    for (&(r, c), &ch) in &result {
        new_grid[r][c] = ch;
    }

    let up_neighbor = (
        Dir::Up,
        if i > 0 {
            match new_grid[i - 1][j] {
                '.' => Kind::Free,
                'L' | 'J' | '-' | '#' => Kind::Block,
                'F' | '7' | '|' => Kind::Connect,
                _ => unreachable!(),
            }
        } else {
            Kind::Block
        },
    );

    let right_neighbor = (
        Dir::Right,
        if j + 1 < col {
            match new_grid[i][j + 1] {
                '.' => Kind::Free,
                'F' | 'L' | '|' | '#' => Kind::Block,
                '7' | 'J' | '-' => Kind::Connect,
                _ => unreachable!(),
            }
        } else {
            Kind::Block
        },
    );

    let down_neighbor = (
        Dir::Down,
        if i + 1 < row {
            match new_grid[i + 1][j] {
                '.' => Kind::Free,
                'F' | '7' | '-' | '#' => Kind::Block,
                'J' | 'L' | '|' => Kind::Connect,
                _ => unreachable!(),
            }
        } else {
            Kind::Block
        },
    );

    let left_neighbor = (
        Dir::Left,
        if j > 0 {
            match new_grid[i][j - 1] {
                '.' => Kind::Free,
                '7' | 'J' | '|' | '#' => Kind::Block,
                'F' | 'L' | '-' => Kind::Connect,
                _ => unreachable!(),
            }
        } else {
            Kind::Block
        },
    );
    let neighbors = [up_neighbor, down_neighbor, left_neighbor, right_neighbor];

    let count_connect = neighbors
        .iter()
        .filter(|(_, kind)| matches!(kind, Kind::Connect))
        .count();

    // weed out invalid case:
    // more than 2 connect -> invalid
    if count_connect > 2 {
        return None;
    }

    let count_block = neighbors
        .iter()
        .filter(|(_, kind)| matches!(kind, Kind::Block))
        .count();
    if count_block > 2 {
        //  more than 3 side blocked -> cannot continue
        return None;
    }

    if count_connect == 2 {
        let connectors: Vec<&(Dir, Kind)> = neighbors
            .iter()
            .filter(|(_, kind)| matches!(kind, Kind::Connect))
            .collect();
        let shape = match (connectors[0].0, connectors[1].0) {
            (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => '|',
            (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => 'J',
            (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => 'L',
            (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => '7',
            (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => 'F',
            (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => '-',
            _ => panic!(
                "impossible position in {:?} out {:?}",
                connectors[0].0, connectors[1].0
            ),
        };

        result.insert((i, j), shape);
        new_grid[i][j] = shape;

        let total_pipes = new_grid.iter().flatten().filter(|&&c| c != '#').count();

        let (mut cur_r, mut cur_c) = (i, j);
        let mut dir = connectors[0].0;
        let mut steps = 0;

        loop {
            match dir {
                Dir::Up => {
                    if cur_r == 0 {
                        return None;
                    }
                    cur_r -= 1;
                }
                Dir::Down => {
                    if cur_r + 1 == row {
                        return None;
                    }
                    cur_r += 1;
                }
                Dir::Left => {
                    if cur_c == 0 {
                        return None;
                    }
                    cur_c -= 1;
                }
                Dir::Right => {
                    if cur_c + 1 == col {
                        return None;
                    }
                    cur_c += 1;
                }
            }
            steps += 1;

            if (cur_r, cur_c) == (i, j) {
                return if steps == total_pipes {
                    Some(result)
                } else {
                    None
                };
            }

            let ch = new_grid[cur_r][cur_c];
            if ch == '.' {
                return visit(cur_r, cur_c, grid, &result);
            }

            dir = match (dir, ch) {
                (Dir::Up, '|') | (Dir::Left, 'L') | (Dir::Right, 'J') => Dir::Up,
                (Dir::Down, '|') | (Dir::Left, 'F') | (Dir::Right, '7') => Dir::Down,
                (Dir::Left, '-') | (Dir::Up, '7') | (Dir::Down, 'J') => Dir::Left,
                (Dir::Right, '-') | (Dir::Up, 'F') | (Dir::Down, 'L') => Dir::Right,
                _ => return None,
            };
        }
    } else if count_connect == 1 {
        let inflow = neighbors
            .iter()
            .find(|(_, kind)| matches!(kind, Kind::Connect))
            .unwrap();

        for outflow in neighbors
            .iter()
            .filter(|(_, kind)| matches!(kind, Kind::Free))
        {
            let shape = match (inflow.0, outflow.0) {
                (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => '|',
                (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => 'J',
                (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => 'L',
                (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => '7',
                (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => 'F',
                (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => '-',
                _ => panic!("impossible position in {:?} out {:?}", inflow.0, outflow.0),
            };

            let (next_i, next_j) = match outflow.0 {
                Dir::Up => (i - 1, j),
                Dir::Down => (i + 1, j),
                Dir::Left => (i, j - 1),
                Dir::Right => (i, j + 1),
            };

            result.insert((i, j), shape);
            if let Some(next_result) = visit(next_i, next_j, grid, &result) {
                // we can return right here, because a cell only connect 2 neighbors
                return Some(next_result);
            }
        }
    } else if count_connect == 0 {
        // 4 or 3 side free, without anything connect neighbor:
        // iterate through pair of 2 neighbors and recurse and return if we get Some() match
        let free_neighbor = neighbors
            .iter()
            .filter(|(_, kind)| matches!(kind, Kind::Free))
            .map(|&(dir, _)| dir)
            .collect::<Vec<Dir>>();

        for (idx, &node1) in free_neighbor.iter().enumerate() {
            for &node2 in &free_neighbor[idx + 1..] {
                let shape = match (node1, node2) {
                    (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => '|',
                    (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => 'J',
                    (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => 'L',
                    (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => '7',
                    (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => 'F',
                    (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => '-',
                    _ => panic!("impossible position in {:?} out {:?}", node1, node2),
                };

                let (ax, ay) = match node1 {
                    Dir::Up => (i - 1, j),
                    Dir::Down => (i + 1, j),
                    Dir::Left => (i, j - 1),
                    Dir::Right => (i, j + 1),
                };
                let (bx, by) = match node2 {
                    Dir::Up => (i - 1, j),
                    Dir::Down => (i + 1, j),
                    Dir::Left => (i, j - 1),
                    Dir::Right => (i, j + 1),
                };

                result.insert((i, j), shape);
                if let Some(next_result) = visit(ax, ay, grid, &result) {
                    if next_result.contains_key(&(bx, by)) {
                        return Some(next_result);
                    }
                    if let Some(final_result) = visit(bx, by, grid, &next_result) {
                        return Some(final_result);
                    }
                }
            }
        }
    }

    None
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

    #[test]
    fn score_small_loop() {
        let grid = parse_grid("F-7\n|#|\nL-J\n");
        assert_eq!(score(&grid), 50104);
    }

    // If part 2 has its own example, save it as example2.txt; otherwise example.txt is used.
    #[test]
    fn example2() {
        let input =
            read_input(PART2_EXAMPLE).expect("example2.txt and example.txt missing or empty");
        assert_eq!(part2(&input).to_string(), EXAMPLE2);
    }
}
