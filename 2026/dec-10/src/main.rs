use std::collections::{HashMap, HashSet, VecDeque};

use aoc_utils::coord::{self, Coord};

#[derive(Clone,Default)]
struct RobotMap {
    grid: Vec<Vec<char>>,
    robots: Vec<Coord>
}

fn main() {
    let input = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap() + "\n")
        .collect::<String>();

    println!("p1 {}", p1(input.as_str()));
}

fn print_map(robot_map: &Vec<RobotMap>) {
    for map in robot_map {
        for y in 0..map.grid.len() {
            for x in 0..map.grid[0].len() {
                print!("{}", map.grid[y][x]);
            }
            println!();
        }

        println!();
    }
}

fn build_map(input: &str) -> Vec<RobotMap> {
    let mut out = Vec::new();
    let mut current_robot: RobotMap = Default::default();
    let mut y = 0_usize;

    input.split("\n").for_each(|l| {
        if l.is_empty() {
            out.push(current_robot.clone());
            current_robot = Default::default();
            y = 0_usize;
        } else {
            let mut x = 0_usize;
            let mut row = Vec::new();
            for ch in l.chars() {
                row.push(ch);
                if ch == '@' {
                    current_robot.robots.push(Coord { y: y as i64, x: x as i64});
                }

                x += 1;
            }

            current_robot.grid.push(row);
            y += 1;
        }
    });

    out
}

fn get_moves(y: usize, x: usize, grid: &Vec<Vec<char>>) -> Vec<Coord> {
    let mut out = Vec::new();
    // north
    if y > 1 && grid[y][x] != '#' {
        out.push(Coord { y: (y-1) as i64, x: x as i64 });
    }

    // south
    if y < grid.len()-2 && grid[y][x] != '#' {
        out.push(Coord { y: (y+1) as i64, x: x as i64 });
    }

    // east
    if x > 1 && grid[y][x] != '#' {
        out.push(Coord { y: y as i64, x: (x-1) as i64 });
    }

    // west
    if x < grid[0].len()-2 && grid[y][x] != '#' {
        out.push(Coord { y: y as i64, x: (x+1) as i64 });
    }

    out
}

fn find_shelter(robot: &Coord, grid: &mut Vec<Vec<char>>) -> u64 {
    let mut queue = VecDeque::new();
    queue.push_back(robot.clone());

    let mut from = HashMap::<Coord, Coord>::new();
    let mut cost = HashMap::<Coord, i64>::new();

    while let Some(current) = queue.pop_front() {
        let x = current.x as usize;
        let y = current.y as usize;
        if grid[y][x] == 'S' {
            let mut sum = 1_u64;
            let mut node = from.get(&current).unwrap();
            while node != robot {
                sum += 1;
                grid[node.y as usize][node.x as usize] = 'x';
                node = from.get(node).unwrap();
            }

            return sum;
        }

        for n in get_moves(y, x, &grid) {
            let dist = coord::man_dist(&current, &n) + cost.get(&current).unwrap_or(&0_i64);
            if dist < *cost.get(&n).unwrap_or(&0_i64) || !cost.contains_key(&n) {
                cost.insert(n, dist);
                queue.push_back(n);
                from.insert(n, current);
            }
        }
    }

    0_u64
}

fn p1(input: &str) -> u64 {
    let input_map = build_map(input);
    let mut total = 1_u64;

    for mut map in input_map {
        let mut len = 0_u64;
        for robot in map.robots {
            len += find_shelter(&robot, &mut map.grid);
        }

        total *= len;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

        assert_eq!(p1(input), 48384);
    }
}