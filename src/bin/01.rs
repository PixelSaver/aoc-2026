advent_of_code::solution!(1);
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = HashMap::<u64, usize>::new();

    let ids: Vec<u64> = input
        .split_whitespace()
        .map(|value| value.parse::<u64>().expect("Invalid ID"))
        .collect();
    for id in ids {
        let count: &mut usize = counts.entry(id).or_default();
        *count += 1;
    }

    // traversal
    let mut top_counts: Vec<(u64, usize)> = Vec::with_capacity(3);

    for (id, count) in counts {
        if top_counts.len() < 3 {
            // when there's not enough candidates
            top_counts.push((id, count));
        } else {
            let least = top_counts.first().expect("No top count's first?").1;
            if count > least {
                top_counts[0] = (id, count);
            } else {
                continue;
            }
        }
        // sort after inserting or checking
        // top_counts.sort_by(|a, b| b.1.cmp(&a.1));
        top_counts.sort_by_key(|c| c.1);
    }

    dbg!("Best counts {:?}", &top_counts);
    Some(top_counts.iter().map(|c| c.0).product::<u64>())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = HashMap::<u64, usize>::new();

    let ids: Vec<u64> = input
        .split_whitespace()
        .map(|value| value.parse::<u64>().expect("Invalid ID"))
        .collect();
    for id in ids {
        let count: &mut usize = counts.entry(id).or_default();
        *count += 1;
    }

    // traversal
    let mut bottom_counts: Vec<(u64, usize)> = Vec::with_capacity(3);

    for (id, count) in counts {
        if bottom_counts.len() < 3 {
            // when there's not enough candidates
            bottom_counts.push((id, count));
        } else {
            let most = bottom_counts.last().expect("No bottom_count's last?").1;
            if count < most {
                bottom_counts[2] = (id, count);
            } else {
                continue;
            }
        }
        // sort after inserting or checking
        // bottom_counts.sort_by(|a, b| b.1.cmp(&a.1));
        bottom_counts.sort_by_key(|c| c.1);
    }

    dbg!("Best counts {:?}", &bottom_counts);
    Some(bottom_counts.iter().map(|c| c.0).product::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276))
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
