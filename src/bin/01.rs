use std::cmp::Reverse;
use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id = line.trim().parse().ok()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| Reverse(count));

    if by_count.len() < 3 {
        return None;
    }
    Some(by_count[..3].iter().map(|&(id, _)| id).product())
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
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
