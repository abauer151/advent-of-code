use std::collections::HashMap;

const DAY: u8 = 1;

fn part1(input: &str) -> i64 {
    let nums: Vec<i64> = input.lines()
                        .map(|l| l.parse().unwrap())
                        .collect();

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &n in &nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, i64)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let product: i64 = entries[0].0 * entries[1].0 * entries[2].0;
    product
}

fn part2(input: &str) -> i64 {
        let nums: Vec<i64> = input.lines()
                        .map(|l| l.parse().unwrap())
                        .collect();

    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &n in &nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, i64)> = counts.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let product: i64 = entries[0].0 * entries[1].0 * entries[2].0;
    product
}

fn main() {
    let input = aoc::input(DAY);
    aoc::run("Part 1", || part1(&input));
    aoc::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
