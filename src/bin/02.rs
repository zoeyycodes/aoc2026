use std::collections::HashMap;

advent_of_code::solution!(2);

struct Robot<'a> {
    waypoints: [&'a str; 6],
    position: usize,
    distance: u64,
}

impl<'a> Robot<'a> {
    fn new(waypoints: [&'a str; 6]) -> Robot<'a> {
        Robot {
            waypoints,
            position: 0,
            distance: 0,
        }
    }

    fn traverse(&mut self, next_point: &str) {
        if next_point.is_empty() {
            return;
        }
        loop {
            self.distance += 1;

            if self.position == (self.waypoints.len() - 1) {
                self.position = 0;
            } else {
                self.position += 1;
            }

            if self.waypoints[self.position] == next_point {
                break;
            }
        }
    }

    fn get_distance(&self) -> u64 {
        self.distance
    }
}

struct Robot2<'a> {
    instruction_map: HashMap<char, usize>,

    waypoints: [&'a str; 6],
    position: usize,
    distance: u64,
}

impl<'a> Robot2<'a> {
    fn new(input: &str, waypoints: [&'a str; 6]) -> Self {
        let mut map = HashMap::new();
        input.chars().for_each(|instruction| {
            let val = *map.get(&instruction).get_or_insert(&0);
            map.insert(instruction, val + 1);
        });

        Self {
            instruction_map: map,
            waypoints,
            position: 0,
            distance: 0,
        }
    }

    fn do_traversal(&mut self) {
        loop {
            let mut instructions = self
                .instruction_map
                .iter()
                .filter(|(_, value)| **value > 0)
                .map(|(instruction, value)| {
                    (
                        instruction,
                        value,
                        self.calculate_distance(&instruction.to_string()),
                    )
                })
                .collect::<Vec<_>>();

            if instructions.is_empty() {
                break;
            }

            instructions.sort_by_key(|a| std::cmp::Reverse(a.2));
            let (instruction, amount, instruction_distance) = *instructions.first().unwrap();

            self.instruction_map.insert(*instruction, *amount - 1);
            self.distance += instruction_distance as u64;
            self.position = (self.position + instruction_distance) % self.waypoints.len();
        }
    }

    fn calculate_distance(&self, next_point: &str) -> usize {
        let mut temp_pos = self.position;
        let mut temp_distance = 0;

        loop {
            temp_distance += 1;

            if temp_pos == (self.waypoints.len() - 1) {
                temp_pos = 0;
            } else {
                temp_pos += 1;
            }

            if self.waypoints[temp_pos] == next_point {
                break;
            }
        }

        temp_distance
    }

    fn get_distance(&self) -> u64 {
        self.distance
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
    let mut robot = Robot2::new(input.trim(), ["r", "o", "y", "g", "b", "v"]);

    robot.do_traversal();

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
