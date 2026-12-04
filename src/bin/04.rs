use std::collections::BTreeMap;

advent_of_code::solution!(4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarcodePart {
    Some(Color),
    Illegible(usize),
}

impl BarcodePart {
    fn is_illegible(&self) -> bool {
        matches!(self, Self::Illegible(_))
    }
}

#[derive(Debug)]
struct Barcode {
    parts: Vec<BarcodePart>,
}

impl Barcode {
    fn parse(line: &str) -> Self {
        let mut illegible_count = 0;
        let parts = line
            .chars()
            .map(|char| match char {
                'r' => BarcodePart::Some(Color::Red),
                'o' => BarcodePart::Some(Color::Orange),
                'y' => BarcodePart::Some(Color::Yellow),
                'g' => BarcodePart::Some(Color::Green),
                'b' => BarcodePart::Some(Color::Blue),
                'v' => BarcodePart::Some(Color::Violet),

                '?' => {
                    let illegible = BarcodePart::Illegible(illegible_count);
                    illegible_count += 1;
                    illegible
                }

                _ => panic!("unexpected char"),
            })
            .collect();

        Self { parts }
    }

    fn required_print_instructions(&self) -> u64 {
        for i in 1..self.parts.len() {
            if self.test_print_instruction(&self.parts[0..i]) {
                return i as u64;
            }
        }
        self.parts.len() as u64
    }
    fn test_print_instruction(&self, instructions: &[BarcodePart]) -> bool {
        (0..instructions.len()).any(|offset| {
            let mut illegible_parts = BTreeMap::new();
            self.parts
                .iter()
                .zip(instructions.iter().cycle().skip(offset))
                .all(|(part, instruction)| {
                    if part.is_illegible() {
                        true
                    } else if let BarcodePart::Illegible(id) = instruction {
                        if let Some(illegible_part) = illegible_parts.get(id) {
                            part == illegible_part
                        } else {
                            illegible_parts.insert(id, *part);
                            true
                        }
                    } else {
                        part == instruction
                    }
                })
        })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let solution = input
        .lines()
        .map(Barcode::parse)
        .map(|b| b.required_print_instructions())
        .sum();
    Some(solution)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = Barcode::parse(&input.lines().collect::<String>());
    Some(barcode.required_print_instructions())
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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
