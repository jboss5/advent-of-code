use std::collections::{HashMap, HashSet, VecDeque};
use itertools::Itertools;

fn main() {
    let input = aoc_utils::get_lines_str("input.txt").map(|line| line.unwrap()).collect::<Vec<String>>();
    println!("p1: {}", p1(input[0].as_str(), 3));
    println!("p2: {}", p2(input[0].as_str()));
}

fn get_ops(str: &str) -> Vec<String> {
    str.split(" ").map(|s| s.to_string()).collect::<Vec<String>>()
}

fn get_val_p1(ops: Vec<String>) -> u64 {
    let mut val = "0".to_string();
    ops.iter().for_each(|op| {
        if op.contains("oct") {
            let oct = format!("{:o}", val.parse::<u64>().expect("NaN"));
            val = oct;
        } else if op.contains("bksp") {
            if val.len() == 1 { val = "0".to_string(); }
            else { val.pop(); }
        } else if op.contains("*") {
            let mul = &op[1..op.len()];
            let new = val.parse::<u64>().expect("NaN") * mul.parse::<u64>().expect("NaN");
            val = new.to_string();
        } else if op.contains("/") {
            let div = &op[1..op.len()];
            let new = val.parse::<u64>().expect("NaN") / div.parse::<u64>().expect("NaN");
            val = new.to_string();
        } else if op.contains("->") {
            let from = op.chars().nth(0).unwrap();
            let to = op.chars().nth(op.len()-1).unwrap().to_string();
            val = val.replace(from, &to);
        } else {
            if val == "0".to_string() { val = op.clone(); }
            else { val += op; }
        }
    });

    val.parse::<u64>().expect("invalid number")
}

fn p1(str: &str, perms: usize) -> u64 {
    let mut table = HashSet::<u64>::new();
    let mut map = HashMap::<String, u64>::new();
    let operations = get_ops(str);

    (0..perms).map(|_| operations.iter().cloned())
        .multi_cartesian_product()
        .for_each(|v| {
            let mut vec = Vec::new();
            for str in v {
                vec.push(str.replace("[", "").replace("]", ""));
            }

            let str = vec.clone().join(" ");
            let result = map.get(&str);
            match result {
                Some(_) => (),
                None => {
                    let val = get_val_p1(vec);
                    table.insert(val);
                    map.insert(str, val);
                },
            }
        }
    );

    table.iter().map(|v| v).sum()
}

fn p2(str: &str) -> u64 {
    let mut visited = HashSet::<String>::new();
    let operations = get_ops(str).iter().map(|str| str.replace("[", "").replace("]", "")).collect::<Vec<String>>();
    let mut queue = VecDeque::new();
    queue.push_front("0".to_string());

    while !queue.is_empty() {
        let front = queue.pop_front().unwrap();
        operations.iter().for_each(|op| {
            let mut val = front.clone();
            if op.contains("oct") {
                let oct = format!("{:o}", val.parse::<u64>().expect("NaN"));
                if oct.len() <= 4 {
                    val = oct;
                }
            } else if op.contains("bksp") {
                if val.len() == 1 { val = "0".to_string(); }
                else { val.pop(); }
            } else if op.contains("*") {
                let mul = &op[1..op.len()];
                let new = (val.parse::<u64>().expect("NaN") * mul.parse::<u64>().expect("NaN")).to_string();
                if new.len() <= 4 {
                    val = new;
                }
            } else if op.contains("/") {
                let div = &op[1..op.len()];
                let new = val.parse::<u64>().expect("NaN") / div.parse::<u64>().expect("NaN");
                val = new.to_string();
            } else if op.contains("->") {
                let from = op.chars().nth(0).unwrap();
                let to = op.chars().nth(op.len()-1).unwrap().to_string();
                val = val.replace(from, &to);
            } else {
                if val == "0".to_string() { val = op.clone(); }
                else {
                    let new = val.clone() + op;
                    if new.len() <= 4 {
                        val = new;
                    }
                }
            }

            if !visited.contains(&val) {
                visited.insert(val.clone());
                queue.push_front(val.clone());
            }
        });
    }

    visited.iter().map(|k| k.parse::<u64>().expect("NaN")).sum::<u64>()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        assert_eq!(p1("[9] [*9] [/2] [1->9] [oct] [bksp]", 3), 4268);
    }

    #[test]
    fn p2_sample1() {
        assert_eq!(p2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}