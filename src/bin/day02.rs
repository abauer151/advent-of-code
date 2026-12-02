const DAY: u8 = 2;

fn part1(input: &str) -> usize {
    let waypointList: Vec<char> = input.chars().collect();
    let colorList: Vec<char> = "roygbv".chars().collect();

    let mut prevColorIndex: usize = 0;
    let mut distance: usize = 0;

    for waypointIndex in 0..waypointList.len() {
        let currWaypoint = waypointList[waypointIndex];
        
        while true {
            let mut found = false;
            for colorIndex in prevColorIndex..colorList.len() {

                if currWaypoint == colorList[colorIndex] {
                    found = true;
                    prevColorIndex = colorIndex + 1;
                    distance += 1;
                    break;
                }
                distance += 1;
            }

            if found {
                break;
            }
            prevColorIndex = 0;
        }
    }
    distance - 1
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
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
