advent_of_code::solution!(2);

const PATTERN: &[u8] = b"roygbv";
const CYCLE: u64 = PATTERN.len() as u64;

fn colour_index(colour: u8) -> Option<u64> {
    PATTERN.iter().position(|&c| c == colour).map(|i| i as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut position = 0; // the robot starts at a red waypoint
    let mut total = 0;
    for colour in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = colour_index(colour)?;
        // Distance forward around the cycle; staying on the same colour is a full lap.
        let distance = (target + CYCLE - position) % CYCLE;
        total += if distance == 0 { CYCLE } else { distance };
        position = target;
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
    fn test_part_one_more_examples() {
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
