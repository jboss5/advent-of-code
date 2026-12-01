use std::collections::HashMap;

fn main() {
    let nums: Vec<i32> = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap().to_string().parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    // input, number of largest to multiply, number of lowest to multiply
    let result = compute(&nums, 3, 3);
    println!("p1: {}, p2: {}", result.0, result.1);
}

fn compute(nums: &Vec<i32>, largest_cnt: usize, smallest_cnt: usize) -> (u64, u64) {
    let mut cnts = build_map(nums);
    let mut highest = 1_u64;
    let mut lowest = 1_u64;

    for _i in 0..largest_cnt {
        highest *= cnts.pop().unwrap().0 as u64;
    }

    for i in 0..smallest_cnt {
        lowest *= cnts[i].0 as u64;
    }

    (highest, lowest)
}

fn build_map(nums: &Vec<i32>) -> Vec<(i32, usize)> {
    let mut map: HashMap<i32, usize> = HashMap::new();
    nums.iter().for_each(|n| *map.entry(n.to_owned()).or_default() += 1);

    let mut cnts: Vec<(i32, usize)> = map.iter().map(|(k, v)| (*k, *v)).collect();
    cnts.sort_by(|a, b| a.1.cmp(&b.1));
    cnts
}
