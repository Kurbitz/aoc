use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}

fn part_1(instruction: &str) -> usize {
    cost(instruction.chars())
}

fn cost(instruction: impl Iterator<Item = char> + Clone) -> usize {
    std::iter::once('r')
        .chain(instruction.clone())
        .zip(instruction)
        .map(|(from, to)| travel(from, to))
        .sum()
}

fn travel(start: char, target: char) -> usize {
    let n = COLORS.len();
    (color_index(target) + n - color_index(start) - 1) % n + 1
}

fn color_index(c: char) -> usize {
    COLORS.chars().position(|x| x == c).expect("Bad color")
}

fn part_2(instruction: &str) -> usize {
    let mut sorted: Vec<char> = instruction.chars().collect();
    sorted.sort_by_key(|&x| OPTIMAL_ORDER.find(x).unwrap_or(usize::MAX));
    cost(sorted.into_iter())
}

const OPTIMAL_ORDER: &str = "rvbgyo";
const COLORS: &str = "roygbv";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rrvvbbggyyoo"), 67); // 6 6 5 6 5 6 5 6 5 6 5 6
        assert_eq!(part_2("vrvbvg"), 33); // (r) r=6; (r) v= 5; (v) v=6; (v) v=6; (v) b=5; (b) g=5; => 6+5+6+6+5+5 = 33
        assert_eq!(part_2("groovyyoyo"), 55); // r v g y y y o o o o => 6+5+4+5+6+6+5+6+6+6 = 55
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}
