use std::collections::BTreeSet;

advent_of_code::solution!(5);

#[derive(Clone, Copy, Debug)]
enum MicrowaveButton {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl MicrowaveButton {
    fn parse(button: &str) -> Self {
        let mut chars = button.chars().peekable();
        assert_eq!(chars.next(), Some('['));
        let button = match chars.next() {
            Some('o') => {
                assert_eq!(chars.next(), Some('c'));
                assert_eq!(chars.next(), Some('t'));
                Self::Octal
            }
            Some('b') => {
                assert_eq!(chars.next(), Some('k'));
                assert_eq!(chars.next(), Some('s'));
                assert_eq!(chars.next(), Some('p'));
                Self::Backspace
            }
            Some('*') => {
                let digit = chars.next().unwrap().to_digit(10).unwrap();
                Self::Multiply(digit as u8)
            }
            Some('/') => {
                let digit = chars.next().unwrap().to_digit(10).unwrap();
                Self::Divide(digit as u8)
            }
            Some(c) if c.is_ascii_digit() => {
                let digit = c.to_digit(10).unwrap();
                if chars.peek() == Some(&']') {
                    Self::Append(digit as u8)
                } else {
                    assert_eq!(chars.next(), Some('-'));
                    assert_eq!(chars.next(), Some('>'));
                    let other_digit = chars.next().unwrap().to_digit(10).unwrap();
                    Self::Replace(digit as u8, other_digit as u8)
                }
            }
            _ => unreachable!(),
        };
        assert_eq!(chars.next(), Some(']'));
        assert_eq!(chars.next(), None);
        button
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct MicrowaveState(u32);

impl MicrowaveState {
    fn new() -> Self {
        Self(0)
    }
    fn press(&mut self, button: MicrowaveButton) {
        let previous = self.0;
        match button {
            MicrowaveButton::Append(digit) => {
                self.0 *= 10;
                self.0 += digit as u32;
            }
            MicrowaveButton::Multiply(digit) => self.0 *= digit as u32,
            MicrowaveButton::Divide(digit) => self.0 /= digit as u32,
            MicrowaveButton::Replace(digit, other_digit) => {
                let digit = digit as u32;
                let other_digit = other_digit as u32;
                if self.0 == 0 && digit == 0 {
                    self.0 = other_digit
                } else {
                    let mut b = 1;
                    let mut q = self.0;
                    while q > 0 {
                        if q % 10 == digit {
                            self.0 -= b * digit;
                            self.0 += b * other_digit;
                        }
                        q /= 10;
                        b *= 10;
                    }
                }
            }
            MicrowaveButton::Octal => {
                let mut result = 0;
                let mut b = 1;
                while self.0 != 0 {
                    result += self.0 % 8 * b;
                    self.0 /= 8;
                    b *= 10;
                }
                self.0 = result;
            }
            MicrowaveButton::Backspace => self.0 /= 10,
        }
        if self.0 > 9999 {
            self.0 = previous
        }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let buttons = input
        .split_whitespace()
        .map(MicrowaveButton::parse)
        .collect::<Vec<_>>();

    let mut reachable = BTreeSet::new();
    reachable.insert(MicrowaveState::new());

    let mut next_reachable = BTreeSet::new();
    for _ in 0..3 {
        for state in reachable.iter() {
            for button in buttons.iter() {
                let mut state = *state;
                state.press(*button);
                next_reachable.insert(state);
            }
        }
        reachable.append(&mut next_reachable);
    }

    Some(reachable.into_iter().map(|state| state.0).sum())
}

pub fn part_two(input: &str) -> Option<u32> {
    let buttons = input
        .split_whitespace()
        .map(MicrowaveButton::parse)
        .collect::<Vec<_>>();

    let mut reachable = BTreeSet::new();
    reachable.insert(MicrowaveState::new());

    let mut next_reachable = BTreeSet::new();
    loop {
        for state in reachable.iter() {
            for button in buttons.iter() {
                let mut state = *state;
                state.press(*button);
                next_reachable.insert(state);
            }
        }
        let num_prev_reachable = reachable.len();
        reachable.append(&mut next_reachable);
        if num_prev_reachable == reachable.len() {
            break;
        }
    }

    Some(reachable.into_iter().map(|state| state.0).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
