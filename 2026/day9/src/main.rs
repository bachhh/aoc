use std::collections::HashMap;
#[allow(unused)]
use std::{fmt::Display, fs};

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

    let mut new = false;
    let (row, col) = (grid.len(), grid[0].len());
    for i in 0..row {
        for j in 0..col {}
    }

    // TODO
    print_grid(&grid);
    score(&grid)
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

    let up = if i > 0 && !matches!(new_grid[i - 1][j], '#' | 'L' | '-' | 'J') {
        Some(new_grid[i - 1][j])
    } else {
        None
    };
    let down = if i + 1 < row && !matches!(new_grid[i + 1][j], '#' | 'F' | '-' | '7') {
        Some(new_grid[i + 1][j])
    } else {
        None
    };
    let left = if j > 0 && !matches!(new_grid[i][j - 1], '#' | '7' | 'J' | '|') {
        Some(new_grid[i][j - 1])
    } else {
        None
    };
    let right = if j + 1 < col && !matches!(new_grid[i][j + 1], '#' | 'F' | 'L' | '|') {
        Some(new_grid[i][j + 1])
    } else {
        None
    };

    // neighbour is a pipe pointing into this cell
    let up_in = matches!(up, Some('|' | 'F' | '7'));
    let down_in = matches!(down, Some('|' | 'L' | 'J'));
    let left_in = matches!(left, Some('-' | 'F' | 'L'));
    let right_in = matches!(right, Some('-' | '7' | 'J'));

    if up.is_some() {
        for candidate in ['L', 'J', '|'] {
            match candidate {
                '|' => {
                    // out of bound or blocked,
                    // or left/right neighbour points into this cell
                    if down.is_none() || left_in || right_in {
                        continue;
                    }
                    result.insert((i, j), '|');
                    // finale, no need to search further
                    if down_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i + 1, j, grid, &result) {
                        // combine result and child_result and return it
                        result.extend(child_result);
                        return Some(result);
                    } else {
                        // recurse found invalid configuration, nullify the result
                        return None;
                    }
                }
                'L' => {
                    if right.is_none() || down_in || left_in {
                        continue;
                    }
                    result.insert((i, j), 'L');
                    if right_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j + 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                'J' => {
                    if left.is_none() || down_in || right_in {
                        continue;
                    }
                    result.insert((i, j), 'J');
                    if left_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j - 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                _ => unreachable!(),
            }
        }
    } else if down.is_some() {
        for candidate in ['F', '7', '|'] {
            match candidate {
                'F' => {
                    if right.is_none() || up_in || left_in {
                        continue;
                    }
                    result.insert((i, j), 'F');
                    if right_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j + 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                '7' => {
                    if left.is_none() || up_in || right_in {
                        continue;
                    }
                    result.insert((i, j), '7');
                    if left_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j - 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                '|' => {
                    if up.is_none() || left_in || right_in {
                        continue;
                    }
                    result.insert((i, j), '|');
                    if up_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i - 1, j, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                _ => unreachable!(),
            }
        }
    } else if left.is_some() {
        for candidate in ['-', '7', 'J'] {
            match candidate {
                '-' => {
                    if right.is_none() || up_in || down_in {
                        continue;
                    }
                    result.insert((i, j), '-');
                    if right_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j + 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                '7' => {
                    if down.is_none() || up_in || right_in {
                        continue;
                    }
                    result.insert((i, j), '7');
                    if down_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i + 1, j, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                'J' => {
                    if up.is_none() || down_in || right_in {
                        continue;
                    }
                    result.insert((i, j), 'J');
                    if up_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i - 1, j, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                _ => unreachable!(),
            }
        }
    } else if right.is_some() {
        for candidate in ['-', 'F', 'L'] {
            match candidate {
                '-' => {
                    if left.is_none() || up_in || down_in {
                        continue;
                    }
                    result.insert((i, j), '-');
                    if left_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i, j - 1, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                'F' => {
                    if down.is_none() || up_in || left_in {
                        continue;
                    }
                    result.insert((i, j), 'F');
                    if down_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i + 1, j, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                'L' => {
                    if up.is_none() || down_in || left_in {
                        continue;
                    }
                    result.insert((i, j), 'L');
                    if up_in {
                        return Some(result);
                    }
                    if let Some(child_result) = visit(i - 1, j, grid, &result) {
                        result.extend(child_result);
                        return Some(result);
                    }
                }
                _ => unreachable!(),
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
