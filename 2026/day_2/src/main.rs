use std::{collections::HashMap, fs, os::unix::raw::off_t};

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
    println!("Part 1: {}", part_2(&input));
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

fn part_2(instruction: &str) -> i32 {
    // maybe just math?
    let mut count: HashMap<char, i32> = HashMap::new();
    
    for c in instruction.chars() {
        *count.entry(c).or_insert(0) += 1;
    }

    let mut max = 0;

    dbg!(&count);

    for c in MAP.chars() {
        if let Some(&x) = count.get(&c) {
            if x > 1 {
                max += count[&c] * 6 -1;
                count.insert(c, 0);
            }
        }
    }
    dbg!(&count);

    max
}

const MAP: &str = "rvbgyo";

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
    assert_eq!(part_2("rrvvbbggyyoo"), 67);
    assert_eq!(part_2("vrvbvg"), 33); // (r) r=6; (r) v= 5; (v) v=6; (v) v=6; (v) b=5; (b) g=5; => 6+5+6+6+5+5 = 33
    assert_eq!(part_2("groovyyoyo"), 55); // r v g y y y o o o o => 6+5+4+5+6+6+5+6+6+6 = 55
    assert_eq!(part_2("roygbvroygbvroygbv"), 103);
}
