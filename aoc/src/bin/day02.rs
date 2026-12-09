fn main() {
    let input = include_str!("../../inputs/day02.txt");
    dbg!(part1(input));
    dbg!(part2(input));
}

fn part1(input: &str) -> usize {
    let input = input.trim();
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

fn part2(input: &str) -> usize {
    let input = input.trim();

    let mut counts = [0usize; 128];
    input.chars().for_each(|c| {
        counts[c as usize] += 1;
    });

    let mut distance = 0usize;
    let colors = "roygbv";
    let mut iter = colors.chars().rev().cycle().peekable();
    while *iter.peek().unwrap() != 'r' {
        iter.next();
    }

    let mut left = input.len();
    while left > 0 {
        left -= 1;
        let next = *iter.peek().unwrap() as usize;
        distance += colors.len();
        if counts[next] > 0 {
            counts[next] -= 1;
            continue;
        }
        while counts[*iter.peek().unwrap() as usize] == 0 {
            iter.next();
            distance -= 1;
        }
        counts[*iter.peek().unwrap() as usize] -= 1;
    }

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

    #[test]
    fn test_part2_1() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn test_part2_3() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
