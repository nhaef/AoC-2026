use std::collections::BTreeMap;

advent_of_code::solution!(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Instruction(u64);

impl From<char> for Instruction {
    fn from(value: char) -> Self {
        Self(match value {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unexpected char"),
        })
    }
}

impl Instruction {
    fn go(self, next: Self) -> u64 {
        if next.0 > self.0 {
            next.0 - self.0
        } else {
            (next.0 + 6) - self.0
        }
    }

    fn go_many(self, next: Self, count: u64) -> u64 {
        self.go(next) + (count - 1) * 6
    }
}

pub fn part_one(program: &str) -> Option<u64> {
    let solution = program
        .chars()
        .map(Instruction::from)
        .fold((0, Instruction::from('r')), |(distance, current), next| {
            (distance + current.go(next), next)
        })
        .0;
    Some(solution)
}

pub fn part_two(program: &str) -> Option<u64> {
    let mut instruction_counts = program
        .chars()
        .map(Instruction::from)
        .fold(BTreeMap::new(), |mut counts, next| {
            if let Some(count) = counts.get_mut(&next) {
                *count += 1;
            } else {
                counts.insert(next, 1);
            }
            counts
        })
        .into_iter()
        .collect::<Vec<_>>();

    let mut current = Instruction::from('r');
    let mut solution = 0;
    for i in 0..instruction_counts.len() {
        // For each iteration, greedily choose the instruction that yields the farthest travel
        // distance. Note that the count for any given instruction does not affect this choice,
        // because chaining multiple instructions of the same kind is already optimal (farthest
        // possible distance).
        let (best_idx, _) = instruction_counts
            .iter()
            .enumerate()
            .skip(i)
            .map(|(idx, (next, _))| (idx, current.go(*next)))
            .max_by_key(|(_, distance)| *distance)
            .unwrap();
        let (next, count) = instruction_counts[best_idx];
        instruction_counts.swap(best_idx, i);
        solution += current.go_many(next, count);
        current = next;
    }

    Some(solution)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
