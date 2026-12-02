use std::collections::HashMap;

fn main() {
    let line = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap())
        .collect::<Vec<String>>()
        .pop()
        .unwrap();

    println!("p1 {}", compute(line.clone()));
    println!("p2 {}", p2(line));
}

fn p2(program_str: String) -> u64 {
    let mut chars = program_str.chars().collect::<Vec<char>>();
    chars.sort_by(|a,b| get_weight(b).cmp(&get_weight(a)));

    let new_str = chars.iter().collect::<String>();
    compute(new_str)
}

fn get_weight(ch: &char) -> usize {
    match ch {
        'r' => 6,
        'v' => 5,
        'b' => 4,
        'g' => 3,
        'y' => 2,
        'o' => 1,
        _ => panic!("invalid character"),
    }
}

fn get_waypoint_map() -> HashMap<char, i32> {
    HashMap::from(
        [
            ('r', 1_i32),
            ('o', 2_i32),
            ('y', 3_i32),
            ('g', 4_i32),
            ('b', 5_i32),
            ('v', 6_i32)
        ]
    )
}

fn compute(program_str: String) -> u64 {
    let mut distance = 0_u64;
    let mut current = 1_i32;
    let waypoint_map = get_waypoint_map();
    program_str.chars().for_each(|ch| {
        let idx = *waypoint_map.get(&ch).expect("invalid character");
        if idx < current {
            distance += ((6 - current) + idx) as u64;
            current = idx;
        } else if idx > current {
            distance += (idx - current) as u64;
            current = idx;
        } else {
            distance += 6_u64;
        }
    });

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        assert_eq!(compute("obbvb".to_string()), 16);
    }

    #[test]
    fn p1_sample2() {
        assert_eq!(compute("roygbv".to_string()), 11);
    }
    #[test]
    fn p1_sample3() {
        assert_eq!(compute("vbgyor".to_string()), 30);
    }

    #[test]
    fn p1_sample4() {
        assert_eq!(compute("vvvvvv".to_string()), 35);
    }

    #[test]
    fn p2_sample1() {
        assert_eq!(p2("rybryb".to_string()), 32);
    }

    #[test]
    fn p2_sample2() {
        assert_eq!(p2("vrvbvg".to_string()), 33);
    }

    #[test]
    fn p2_sample3() {
        assert_eq!(p2("groovyyoyo".to_string()), 55);
    }

    #[test]
    fn p2_sample4() {
        assert_eq!(p2("roygbvroygbvroygbv".to_string()), 103);
    }
}
