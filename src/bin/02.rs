const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[must_use]
pub fn part_one(input: &str) -> u32 {
    let waypoint_length = WAYPOINTS.len().try_into().unwrap_or_default();
    let mut position: u32 = 0;
    for char in input.trim().chars() {
        let index = WAYPOINTS
            .iter()
            .position(|&x| x == char)
            .unwrap_or_default();
        let index: u32 = index.try_into().unwrap_or_default();
        let robot_index = position.checked_rem(waypoint_length).unwrap_or_default();
        let steps = if index <= robot_index {
            waypoint_length
                .saturating_add(index)
                .saturating_sub(robot_index)
        } else {
            index.saturating_sub(robot_index)
        };
        position = position.saturating_add(steps);
    }
    position
}

#[must_use]
pub fn part_two(input: &str) -> u32 {
    let mut waypoint_order = WAYPOINTS.clone();
    waypoint_order.rotate_left(1);
    waypoint_order.reverse();
    let chars = input.trim().chars();
    let mut chars: Vec<char> = chars.into_iter().collect();
    chars.sort_by(|a, b| {
        waypoint_order
            .iter()
            .position(|x| x == a)
            .unwrap_or_default()
            .cmp(
                &waypoint_order
                    .iter()
                    .position(|x| x == b)
                    .unwrap_or_default(),
            )
    });
    let input: String = chars.iter().collect();
    part_one(&input)
}

fn main() {
    let input = include_str!("../../inputs/02");
    println!("Part 1: {}", part_one(input));
    println!("Part 2: {}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}
