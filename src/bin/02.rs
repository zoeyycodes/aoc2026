use std::collections::HashMap;

advent_of_code::solution!(2);

struct Robot<'a> {
    waypoints: [&'a str; 6],
    distance: usize,
}

impl<'a> Robot<'a> {
    fn new(waypoints: [&'a str; 6]) -> Robot<'a> {
        Robot {
            waypoints,
            distance: 0,
        }
    }

    fn traverse(&mut self, next_point: &str) {
        if next_point.is_empty() {
            return;
        }
        loop {
            self.distance += 1;

            if self.waypoints[self.distance % self.waypoints.len()] == next_point {
                break;
            }
        }
    }

    fn get_distance(&self) -> u64 {
        self.distance as u64
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut robot = Robot::new(["r", "o", "y", "g", "b", "v"]);

    input
        .trim()
        .chars()
        .for_each(|point| robot.traverse(&point.to_string()));

    Some(robot.get_distance())
}

pub fn part_two(input: &str) -> Option<u64> {
    let order = "rvbgyo";

    let mut map: HashMap<char, usize> = HashMap::new();
    input.trim().chars().for_each(|instruction| {
        let val = *map.get(&instruction).get_or_insert(&0);
        map.insert(instruction, val + 1);
    });

    let program = order
        .chars()
        .flat_map(|instruction| {
            let amount = map.get(&instruction).unwrap_or(&0);
            let v = vec![instruction; *amount];
            v
        })
        .collect::<String>();

    let mut robot = Robot::new(["r", "o", "y", "g", "b", "v"]);

    program
        .trim()
        .chars()
        .for_each(|point| robot.traverse(&point.to_string()));

    Some(robot.get_distance())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));

        let result = part_one("roygbv");
        assert_eq!(result, Some(11));

        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));

        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));

        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));

        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));

        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
