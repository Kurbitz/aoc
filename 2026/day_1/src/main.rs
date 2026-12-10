use std::{cmp::Reverse, collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}

fn part_1(input: &str) -> i64 {
    three_most_product(input, true)
}

fn part_2(input: &str) -> i64 {
    three_most_product(input, false)
}

fn three_most_product(input: &str, descending: bool) -> i64 {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for x in input.lines().map(|l| l.parse().unwrap()) {
        *counts.entry(x).or_default() += 1;
    }

    let mut counts: Vec<(i32, usize)> = counts.into_iter().collect();

    if descending {
        counts.select_nth_unstable_by_key(2, |&(k, v)| (Reverse(v), k));
    } else {
        counts.select_nth_unstable_by_key(2, |&(k, v)| (v, k));
    }

    counts.iter().take(3).map(|&(k, _)| k as i64).product()
}

#[allow(dead_code)]
const TEST_INPUT: &str = include_str!("test.txt");

#[cfg(test)]
#[test]
fn test_part_1() {
    assert_eq!(part_1(TEST_INPUT), 186276);
}

#[test]
fn test_part_2() {
    assert_eq!(part_2(TEST_INPUT), 193050);
}
