advent_of_code::solution!(3);

#[derive(Clone, Copy, Debug)]
enum ForestTile {
    Tree,
    Ground,
}

impl From<char> for ForestTile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Tree,
            '.' => Self::Ground,
            _ => panic!("unexpected char"),
        }
    }
}

impl ForestTile {
    fn is_tree(&self) -> bool {
        matches!(self, Self::Tree)
    }
}

struct ForestGrid {
    width: usize,
    height: usize,
    data: Vec<ForestTile>,
}

impl ForestGrid {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().expect("empty input").chars().count();
        let height = input.lines().count();
        let data = input
            .lines()
            .flat_map(|line| line.chars().map(ForestTile::from))
            .collect();
        Self {
            width,
            height,
            data,
        }
    }

    fn get(&self, y: usize, x: usize) -> Option<ForestTile> {
        if y < self.height && x < self.width {
            self.data.get(y * self.width + x).copied()
        } else {
            None
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = ForestGrid::parse(input);

    let mut squares = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(y, x).unwrap().is_tree() {
                let mut d = 1;
                while let Some(tile) = grid.get(y + d, x + d) {
                    if tile.is_tree()
                        && grid.get(y + d, x).unwrap().is_tree()
                        && grid.get(y, x + d).unwrap().is_tree()
                    {
                        squares += 1;
                    }
                    d += 1;
                }
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = ForestGrid::parse(input);

    let mut squares = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            let mut d = 1;
            while y + d < grid.height && x + d < grid.width {
                for rot in 0..d {
                    if grid.get(y, x + rot).unwrap().is_tree()
                        && grid.get(y + rot, x + d).unwrap().is_tree()
                        && grid.get(y + d, x + d - rot).unwrap().is_tree()
                        && grid.get(y + d - rot, x).unwrap().is_tree()
                    {
                        squares += 1;
                    }
                }
                d += 1;
            }
        }
    }

    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }
}
