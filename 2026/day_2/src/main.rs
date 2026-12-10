use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
}


fn part_1(instruction: &str) -> usize{
    let mut cursor: char = 'r';
    let mut traveled: usize = 0;

    for i in instruction.chars() {
        let (a,b) = travel(cursor, i);
        cursor = a;
        traveled += b;
    }

    traveled
}

fn travel(start: char, target: char) -> (char, usize) {
    let seq = match start {
        'r' => ['o','y','g','b','v','r'],
        'o' => ['y','g','b','v','r','o'],
        'y' => ['g','b','v','r','o','y'],
        'g' => ['b','v','r','o','y','g'],
        'b' => ['v','r','o','y','g','b'],
        'v' => ['r','o','y','g','b','v'],
        _ => panic!(),
    };
    
    let pos = seq.into_iter().position(|x| x == target).unwrap();

    (seq[pos], pos + 1)
}

fn part_2(instruction: &str) -> i32{
    // maybe just math?
    0
}

const MAP: &str = "roygbv";

#[cfg(test)]
#[test]
fn test_part_1() {
    assert_eq!(part_1("obbvb"), 16);
    assert_eq!(part_1("roygbv"), 11);
    assert_eq!(part_1("vbgyor"), 30);
    assert_eq!(part_1("vvvvvv"), 35);
}

#[test]
fn test_part_2() {
    assert_eq!(true, false);
}
