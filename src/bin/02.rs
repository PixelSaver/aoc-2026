advent_of_code::solution!(2);
use std::collections::HashMap;

fn color_to_number(input: &char) -> u64 {
    match input {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 6,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut last = 0;
    let mut total: u64 = 0;
    for c in input.trim_ascii().chars() {
        let num = color_to_number(&c);
        assert!(
            num < 6,
            "Color to number failed to convert roygbv to [0-5]."
        );
        if num == last {
            total += 6;
        } else if num > last {
            total += num - last
        } else {
            // 6-last doesn't underflow
            total += 6 - last + num;
        }
        last = num;
    }
    Some(total)
}

fn char_distance(start_c: &char, end_c: &char) -> u64 {
    let start = color_to_number(start_c);
    let end = color_to_number(end_c);
    assert!(
        start < 6,
        "Color to number failed to convert roygbv to [0-5]."
    );
    assert!(
        end < 6,
        "Color to number failed to convert roygbv to [0-5]."
    );
    if start == end {
        return 0;
    } else if start > end {
        return start - end;
    } else {
        // 6-end doesn't underflow
        return 6 - end + start;
    }
}
pub fn part_two(input: &str) -> Option<u64> {
    let mut total: u64 = 0;
    let color_string: &str = "rvbgyo";
    let mut counts = HashMap::<char, u64>::new();
    for char in input.chars() {
        *counts.entry(char).or_default() += 1;
    }
    let mut i = 0;
    let mut last: char = 'r';
    while i < color_string.len() {
        let c: char = color_string.chars().nth(i).unwrap_or_default();
        let count = *counts.entry(c).or_default();
        if count == 0 {
            i += 1;
        } else {
            total += 6 * count - char_distance(&last, &c);
            last = c;
            i += 1;
        }
    }

    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        for (input, expected) in [
            // ("ob", 4),
            // ("bo", 3),
            // ("gg", 6),
            // ("vr", 1),
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(part_one(input), Some(expected), "input: {input:?}");
        }
    }

    #[test]
    fn test_part_two() {
        for (input, expected) in [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(part_two(input), Some(expected), "input: {input:?}");
        }
    }
}
