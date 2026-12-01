use std::{cmp::Reverse, collections::BTreeMap};

advent_of_code::solution!(1);

#[derive(Debug)]
struct Inventory(Vec<InventoryRecord>);

#[derive(Debug)]
struct InventoryRecord {
    id: u64,
    count: u64,
}

impl Inventory {
    pub fn parse(input: &str) -> Self {
        input
            .lines()
            .map(|v| v.parse().unwrap())
            .fold(BTreeMap::<u64, u64>::new(), |mut counts, id| {
                if let Some(count) = counts.get_mut(&id) {
                    *count += 1;
                } else {
                    counts.insert(id, 1);
                }
                counts
            })
            .into_iter()
            .map(|(id, count)| InventoryRecord { id, count })
            .collect()
    }
    pub fn sort_by_count_desc(&mut self) {
        self.0.sort_by_key(|r| Reverse(r.count));
    }
    pub fn sort_by_count_asc(&mut self) {
        self.0.sort_by_key(|r| r.count);
    }
}

impl FromIterator<InventoryRecord> for Inventory {
    fn from_iter<I: IntoIterator<Item = InventoryRecord>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut inventory = Inventory::parse(input);
    inventory.sort_by_count_desc();
    Some(inventory.0.iter().map(|r| r.id).take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut inventory = Inventory::parse(input);
    inventory.sort_by_count_asc();
    Some(inventory.0.iter().map(|r| r.id).take(3).product())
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
