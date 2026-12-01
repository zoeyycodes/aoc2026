use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut id_map: HashMap<&str, u64> = HashMap::new();

    input.lines().for_each(|l| {
        let count = *id_map.get(l).get_or_insert(&0) + 1;
        id_map.insert(l, count);
    });

    let mut new_map = id_map.iter().collect::<Vec<_>>();

    new_map.sort_by(|a, b| b.1.cmp(a.1));

    Some(
        new_map
            .iter()
            .take(3)
            .map(|(value, _)| value.parse::<u64>().unwrap())
            .product::<u64>(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut id_map: HashMap<&str, u64> = HashMap::new();

    input.lines().for_each(|l| {
        let count = *id_map.get(l).get_or_insert(&0) + 1;
        id_map.insert(l, count);
    });

    let mut new_map = id_map.iter().collect::<Vec<_>>();

    new_map.sort_by(|a, b| a.1.cmp(b.1));

    Some(
        new_map
            .iter()
            .take(3)
            .map(|(value, _)| value.parse::<u64>().unwrap())
            .product::<u64>(),
    )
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
        assert_eq!(result, Some(193050));
    }
}
