advent_of_code::solution!(4);

fn parse_input(input: &str) -> Vec<&[u8]> {
    let mut out: Vec<&[u8]> = Vec::new();
    for line in input.trim_ascii().lines() {
        out.push(line.trim_ascii().as_bytes())
    }
    out
}

fn find_shortest_pattern(barcode: &[u8]) -> u64 {
    let known_colors: Vec<_> = barcode
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, color)| color != b'?')
        .collect();
    let mut candidate_length = 1;
    'candidate: while candidate_length < barcode.len() {
        let mut repeating_chars: Vec<Option<u8>> = vec![None; candidate_length];
        for &(i, color) in &known_colors {
            let mod_i = i % candidate_length;
            if let Some(c) = repeating_chars[mod_i]
                && c != color
            {
                // if the repeating chars holds a conflict, try the next one
                candidate_length += 1;
                continue 'candidate;
            }
            repeating_chars[mod_i] = Some(color);
        }
        // if we get through candidate_length without conflict, add the length
        // to total and move on; Success!
        break;
    }
    candidate_length as u64
    // this is if the candidate_length == barcode.len(), we know
    // for sure it will work since each char is arbitrary.
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total: u64 = 0;
    let barcodes = parse_input(input);
    for barcode in barcodes {
        total += find_shortest_pattern(barcode);
        // this is if the candidate_length == barcode.len(), we know
        // for sure it will work since each char is arbitrary.
    }
    Some(total)
}

fn parse_input_two(input: &str) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];
    for line in input.trim_ascii().lines() {
        out.extend_from_slice(line.trim_ascii().as_bytes())
    }
    out
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = parse_input_two(input);
    Some(find_shortest_pattern(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
