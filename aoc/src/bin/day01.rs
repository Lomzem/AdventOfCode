use std::{cmp::Reverse, collections::BinaryHeap};

fn main() {
    let input = include_str!("../../inputs/day01.txt");
    dbg!(part1(input));
    dbg!(part2(input));
}

fn part1(input: &str) -> usize {
    let mut counts = [0usize; 1000];
    input.split_whitespace().for_each(|num| {
        let num = num.parse::<usize>().unwrap();
        counts[num] += 1;
    });

    let mut minheap = BinaryHeap::new();
    counts.iter().enumerate().for_each(|(i, count)| {
        minheap.push(Reverse((count, i)));
        if minheap.len() > 3 {
            minheap.pop();
        }
    });

    [
        minheap.pop().unwrap().0.1,
        minheap.pop().unwrap().0.1,
        minheap.pop().unwrap().0.1,
    ]
    .iter()
    .product()
}

fn part2(input: &str) -> usize {
    let mut counts = [0usize; 1000];
    input.split_whitespace().for_each(|num| {
        let num = num.parse::<usize>().unwrap();
        counts[num] += 1;
    });

    let mut maxheap = BinaryHeap::new();
    counts.iter().enumerate().for_each(|(i, count)| {
        if count == &0usize {
            return;
        }
        maxheap.push((count, i));
        if maxheap.len() > 3 {
            maxheap.pop();
        }
    });

    [
        maxheap.pop().unwrap().1,
        maxheap.pop().unwrap().1,
        maxheap.pop().unwrap().1,
    ]
    .iter()
    .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
