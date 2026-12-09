fn main() {
    let input = include_str!("../../inputs/day03.txt");
    dbg!(part1(input));
    // dbg!(part2(input));
}

fn part1(input: &str) -> usize {
    let lines: Vec<&str> = input.trim().lines().collect();
    let rowcount = lines.len();
    let colcount = lines.first().unwrap().len();

    let mut count = 0usize;

    for row in 0..rowcount {
        for col in 0..colcount {}
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let ex = "
#.#.#
.....
#.#.#
.....
#.#.#
            ";
        assert_eq!(5, part1(ex));
    }
}
