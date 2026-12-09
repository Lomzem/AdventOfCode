fn main() {
    let input = include_str!("../../inputs/day02.txt");
    dbg!(part1(input));
    // dbg!(part2(input));
}

fn part1(input: &str) -> usize {
    let waypoints = "roygbv";
    let mut iter = waypoints.chars().cycle().peekable();
    let mut distance = 0usize;
    input.chars().for_each(|c| {
        if c == *iter.peek().unwrap() {
            _ = iter.by_ref().skip(waypoints.len());
            distance += waypoints.len();
            return;
        }
        while c != *iter.peek().unwrap() {
            iter.next();
            distance += 1;
        }
    });
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(part1("vvvvvv"), 35);
    }
}
