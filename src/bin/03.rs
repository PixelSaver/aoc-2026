advent_of_code::solution!(3);

pub fn parse_input(input: &str) -> Vec<&[u8]> {
    // passing function is shorthand for (|s| s.as_bytes())
    input.lines().map(str::as_bytes).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    let grid = parse_input(input);
    let grid_height = grid.len();

    // start with top right corner, skip first col
    // iter turns to for, enumerate makes tuple with index, skip means skip col 0
    for (i, row) in grid.iter().enumerate().take(grid.len().saturating_sub(1)) {
        // Now we wanna go down and find bottom right corner
        // Take means limit iter length to given num
        for (x, &cell) in row.iter().enumerate().skip(1) {
            // b'#' is turning it into bytes instead of a char
            if cell != b'#' {
                continue;
            }
            let max_side_length = x.min(grid_height - i - 1);

            // loop down the column, searching for squares
            // [i+1, grid.len()) ..= if u want inclusive
            for side in 1..=max_side_length {
                let j = i + side;
                let left_x = x - side;

                if grid[j][x] != b'#' || grid[i][left_x] != b'#' || grid[j][left_x] != b'#' {
                    continue;
                }
                total += 1;
                println!("Square: ({left_x}, {i}), ({left_x}, {j}), ({x}, {i}), ({x}, {j})");
            }
        }
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::template::{read_file, read_file_part};

    #[test]
    fn test_part_one() {
        let input = read_file("examples", DAY);
        assert_eq!(part_one(&input), Some(1), "example 1");

        for (example, expected) in (2..=10).zip([1, 1, 1, 2, 2, 2, 2, 5, 30]) {
            let input = read_file_part("examples", DAY, example);
            assert_eq!(part_one(&input), Some(expected), "example {example}");
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
