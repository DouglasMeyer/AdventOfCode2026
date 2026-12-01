use std::collections::HashMap;

fn id_frequency(ids: impl Iterator<Item=u32>) -> Vec<(u32, u32)> {
    let mut id_frequency = HashMap::new();
    ids.for_each(|id| {
        let frequency = id_frequency.entry(id).or_insert(0u32);
        *frequency = frequency.saturating_add(1);
    });
    let mut id_frequency: Vec<_> = id_frequency.into_iter().collect();
    id_frequency.sort_by_key(|(_,a)| *a);
    id_frequency
}

#[must_use]
pub fn part_one(input: &str) -> u32 {
    let ids = input
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok());
    id_frequency(ids)
        .last_chunk::<3>()
        .map_or_default(|chunk| chunk.map(|(n,_)| n))
        .iter()
        .product()
}

#[must_use]
pub fn part_two(input: &str) -> u32 {
    let ids = input
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok());
    id_frequency(ids)
        .first_chunk::<3>()
        .map_or_default(|chunk| chunk.map(|(n,_)| n))
        .iter()
        .product()
}

fn main() {
    let input = include_str!("../../inputs/01");
    println!("Part 1: {}", part_one(input));
    println!("Part 2: {}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), 193050);
    }
}
