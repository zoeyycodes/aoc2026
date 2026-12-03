advent_of_code::solution!(3);

struct Forest {
    area: Vec<Vec<bool>>,
}

impl Forest {
    fn new(area: Vec<Vec<bool>>) -> Self {
        Self { area }
    }

    fn scan(&self) -> u64 {
        let mut count = 0;
        let max = self.area.len();

        for (row_idx, row) in self.area.iter().enumerate() {
            for (col_idx, _) in row.iter().enumerate() {
                let mut size = 1;
                loop {
                    if col_idx + size > max || row_idx + size > max {
                        break;
                    }

                    if self.check_square((row_idx, col_idx), size) {
                        count += 1;
                    }
                    size += 1;
                }
            }
        }

        count
    }

    fn scan_two(&self) -> u64 {
        let mut count = 0;
        let max = self.area.len();

        for (row_idx, row) in self.area.iter().enumerate() {
            for (col_idx, _) in row.iter().enumerate() {
                let mut size = 1;
                loop {
                    if col_idx + size > max || row_idx + size > max {
                        break;
                    }

                    if size == 1 {
                        if self.check_square((row_idx, col_idx), size) {
                            count += 1;
                        }
                    } else {
                        for rotation in 0..size {
                            if self.check_square_part2((row_idx, col_idx), size, rotation) {
                                count += 1;
                            }
                        }
                    }

                    size += 1;
                }
            }
        }

        count
    }

    fn check_square(&self, tl: (usize, usize), size: usize) -> bool {
        let top_left = (tl.0, tl.1);
        let top_right = (tl.0, (tl.1 + size));
        let bottom_left = ((tl.0 + size), (tl.1));
        let bottom_right = ((tl.0 + size), (tl.1 + size));

        matches!(
            (
                self.get_coord(top_left),
                self.get_coord(top_right),
                self.get_coord(bottom_left),
                self.get_coord(bottom_right),
            ),
            (Some(true), Some(true), Some(true), Some(true))
        )
    }

    fn check_square_part2(&self, tl: (usize, usize), size: usize, rotation: usize) -> bool {
        let top_left = (tl.0, tl.1 + rotation);
        let top_right = (tl.0 + rotation, tl.1 + size);
        let bottom_left = ((tl.0 + size) - rotation, tl.1);
        let bottom_right = ((tl.0 + size), (tl.1 + size) - rotation);

        matches!(
            (
                self.get_coord(top_left),
                self.get_coord(top_right),
                self.get_coord(bottom_left),
                self.get_coord(bottom_right),
            ),
            (Some(true), Some(true), Some(true), Some(true))
        )
    }

    fn get_coord(&self, coord: (usize, usize)) -> Option<&bool> {
        self.area.get(coord.0).and_then(|row| row.get(coord.1))
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let forest = Forest::new(
        input
            .lines()
            .map(|row| row.chars().map(|c| c == '#').collect::<Vec<_>>())
            .collect(),
    );

    Some(forest.scan())
}

pub fn part_two(input: &str) -> Option<u64> {
    let forest = Forest::new(
        input
            .lines()
            .map(|row| row.chars().map(|c| c == '#').collect::<Vec<_>>())
            .collect(),
    );

    Some(forest.scan_two())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example_1() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_one_example_2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_one_example_5() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn part_one_example_6() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn part_one_example_7() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn part_one_example_8() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn part_one_example_9() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn part_one_example_10() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 10,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn part_two_example_1() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 11,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_two_example_2() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 12,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_two_example_3() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 13,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_two_example_4() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 14,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn part_two_example_5() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 15,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn part_two_example_6() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 16,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn part_two_example_7() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 17,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn part_two_example_8() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 18,
        ));
        assert_eq!(result, Some(196));
    }
}
