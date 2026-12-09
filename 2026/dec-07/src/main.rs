use std::collections::HashMap;

use aoc_utils::coord::Coord;

#[derive(Debug,Default,Clone,Hash,Eq,PartialEq)]
struct Node {
    coord: Coord,
    has_coord: bool,
    between: (String, String),
    from: String,
    from_ops: (i64,i64)
}

fn main() {
    let input = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap().to_string())
        .collect::<Vec<String>>();

    println!("p1: {}", p1(input));
}

fn build_input(input: Vec<String>) -> HashMap<String, Node> {
    let mut map = HashMap::new();
    for operation in input {
        let tokens = operation.split(" ").map(|l| l.to_string()).collect::<Vec<String>>();
        if operation.contains("at") {
            let coords = tokens[tokens.len()-1].split(",").map(|l| l.to_string()).collect::<Vec<String>>();
            map.insert(tokens[0].clone(), Node {
                has_coord: true,
                coord: Coord {
                    y: coords[0].parse::<i64>().expect("y NaN"),
                    x: coords[1].parse::<i64>().expect("y NaN"),
                },
                between: Default::default(),
                from: Default::default(),
                from_ops: Default::default()
            });
        } else if operation.contains("between") {
            map.insert(tokens[0].clone(), Node {
                has_coord: false,
                coord: Default::default(),
                from: Default::default(),
                from_ops: Default::default(),
                between: (tokens[tokens.len()-3].clone(), tokens[tokens.len()-1].clone())
            });
        } else if operation.contains("from") {
            let mut delta_tokens = tokens[2].split(",");
            map.insert(tokens[0].clone(), Node {
                has_coord: false,
                coord: Default::default(),
                between: Default::default(),
                from: tokens[tokens.len()-1].clone(),
                from_ops: (delta_tokens.next().unwrap().parse::<i64>().unwrap(), delta_tokens.next().unwrap().parse::<i64>().unwrap())
            });
        } else {
            panic!("unknown operation: {operation}");
        }
    }

    map
}

fn get_node_coord(id: &str, table: &HashMap<String, Node>) -> Coord {
    let node = match table.get(id) {
        Some(n) => n,
        None => panic!("Node {id} not found")
    };

    if node.has_coord {
        println!("found: {:?}", node.coord);
        return node.coord;
    } else if !node.from.is_empty() {
        let from = match table.get(&node.from) {
            Some(n) => n,
            None => panic!("node not found")
        };

        let coord = match from.has_coord {
            true => from.coord,
            false => get_node_coord(&node.from, table)
        };

        let c = Coord { y: coord.y + node.from_ops.0, x: coord.x + node.from_ops.1 };
        println!("found: {:?}", c);
        return c;
    } else {
        let start = match table.get(&node.between.0) {
            Some(n) => n,
            None => panic!("node not found)")
        };

        let end = match table.get(&node.between.1) {
            Some(n) => n,
            None => panic!("node not found)")
        };

        let start_coord = match start.has_coord {
            true => start.coord,
            false => get_node_coord(&node.between.0, table)
        };

        let end_coord = match end.has_coord {
            true => end.coord,
            false => get_node_coord(&node.between.1, table)
        };

        let y = (i64::abs(start_coord.y - end_coord.y) / 2) + i64::min(start_coord.y, end_coord.y);
        let x = (i64::abs(start_coord.x - end_coord.x) / 2) + i64::min(start_coord.x, end_coord.x);
        let c = Coord { y, x };
        println!("found: {:?}", c);
        return c;
    }
}

fn p1(input: Vec<String>) -> String {
    let mut table = build_input(input);
    println!("map: {:?}", table);
    let shovel = get_node_coord("SHOVEL", &mut table);
    format!("{},{}", shovel.y, shovel.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        assert_eq!(p1(input.split("\n").map(|l| l.to_string()).collect::<Vec<String>>()), "10185,13797");
    }
}